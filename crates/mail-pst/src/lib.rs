//! Liest Outlook-Datendateien (.pst, Unicode und ältere ANSI-Dateien) mit
//! Microsofts `outlook-pst` und wandelt jede Mail in eine RFC-822-Nachricht um,
//! die sich per IMAP APPEND in ein Konto legen lässt.
//!
//! Die Bibliothek arbeitet mit `Rc` und ist nicht `Send`: alles hier läuft
//! synchron in einem eigenen Thread.

pub mod mime;
pub mod rtf;

use chrono::{DateTime, Utc};
use mime::{Addr, Attachment as Att, MailParts};
use outlook_pst::ltp::prop_context::PropertyValue;
use outlook_pst::ltp::table_context::TableContext;
use outlook_pst::messaging::attachment::{AnsiAttachment, Attachment, AttachmentData, UnicodeAttachment};
use outlook_pst::messaging::folder::Folder;
use outlook_pst::messaging::message::{AnsiMessage, Message, UnicodeMessage};
use outlook_pst::messaging::store::{AnsiStore, EntryId, Store, UnicodeStore};
use outlook_pst::ndb::node_id::NodeId;
use outlook_pst::{AnsiPstFile, UnicodePstFile};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

/// Ein Ordner der Datei mit der Zahl der importierbaren Mails.
#[derive(Debug, Clone, PartialEq)]
pub struct FolderInfo {
    /// Namen vom obersten Ordner bis zu diesem, z. B. `["Posteingang", "Rechnungen"]`.
    pub path: Vec<String>,
    pub count: usize,
}

/// Eine umgewandelte Mail.
#[derive(Debug, Clone)]
pub struct Mail {
    pub raw: Vec<u8>,
    pub seen: bool,
}

/// Was beim Lesen gemeldet wird.
pub enum Item<'a> {
    Mail { folder: &'a [String], mail: Mail },
    /// Diese Mail ließ sich nicht lesen; der Import geht weiter.
    Failed { folder: &'a [String], error: String },
}

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

type R<T> = Result<T, Error>;

fn io(e: std::io::Error) -> Error {
    Error(e.to_string())
}

/// Höchste Ordnertiefe; schützt vor Schleifen in beschädigten Dateien.
const MAX_DEPTH: usize = 64;
/// Wie tief angehängte Mails in Mails noch umgewandelt werden.
const MAX_EMBED: usize = 4;

type Opened = (Rc<dyn Message>, Vec<Rc<dyn Attachment>>);

enum Pst {
    Unicode(Rc<UnicodeStore>),
    Ansi(Rc<AnsiStore>),
}

impl Pst {
    fn open(path: &Path) -> R<Self> {
        if let Ok(f) = UnicodePstFile::open(path) {
            return UnicodeStore::read(Rc::new(f)).map(Pst::Unicode).map_err(io);
        }
        let f = AnsiPstFile::open(path).map_err(|e| Error(format!("Keine gültige Outlook-Datendatei: {e}")))?;
        AnsiStore::read(Rc::new(f)).map(Pst::Ansi).map_err(io)
    }

    fn store(&self) -> Rc<dyn Store> {
        match self {
            Pst::Unicode(s) => s.clone(),
            Pst::Ansi(s) => s.clone(),
        }
    }

    /// Öffnet eine Mail samt Anhängen.
    fn message(&self, id: &EntryId) -> R<Opened> {
        fn attachment_ids(m: &dyn Message) -> Vec<NodeId> {
            m.attachment_table().map(|t| t.rows_matrix().map(|r| NodeId::from(u32::from(r.id()))).collect()).unwrap_or_default()
        }
        Ok(match self {
            Pst::Unicode(s) => {
                let m = UnicodeMessage::read(s.clone(), id, None).map_err(io)?;
                let a = attachment_ids(m.as_ref())
                    .into_iter()
                    .filter_map(|n| UnicodeAttachment::read(m.clone(), n, None).ok().map(|a| a as Rc<dyn Attachment>))
                    .collect();
                (m, a)
            }
            Pst::Ansi(s) => {
                let m = AnsiMessage::read(s.clone(), id, None).map_err(io)?;
                let a = attachment_ids(m.as_ref())
                    .into_iter()
                    .filter_map(|n| AnsiAttachment::read(m.clone(), n, None).ok().map(|a| a as Rc<dyn Attachment>))
                    .collect();
                (m, a)
            }
        })
    }
}

/// Mail, Termineinladung, Unzustellbarkeitsbericht: ja. Kontakte, Termine, Aufgaben, Notizen: nein.
fn importable(class: &str) -> bool {
    let c = class.to_ascii_lowercase();
    c.is_empty() || c == "ipm" || c.starts_with("ipm.note") || c.starts_with("ipm.schedule") || c.starts_with("ipm.post") || c.starts_with("report.")
}

/// Eine Tabellenzeile als Eigenschaften-Abbild.
fn row_props(table: &dyn TableContext, row: &outlook_pst::ltp::table_context::TableRowData) -> HashMap<u16, PropertyValue> {
    let ctx = table.context();
    let Ok(cols) = row.columns(ctx) else { return HashMap::new() };
    ctx.columns()
        .iter()
        .zip(cols)
        .filter_map(|(c, v)| Some((c.prop_id(), table.read_column(v.as_ref()?, c.prop_type()).ok()?)))
        .collect()
}

struct Walker {
    pst: Pst,
    seen: HashSet<u32>,
}

struct FolderEntry {
    path: Vec<String>,
    folder: Rc<dyn Folder>,
}

impl Walker {
    fn new(path: &Path) -> R<Self> {
        Ok(Self { pst: Pst::open(path)?, seen: HashSet::new() })
    }

    /// Alle Ordner unterhalb der sichtbaren Wurzel, Eltern vor Kindern.
    fn folders(&mut self) -> R<Vec<FolderEntry>> {
        let store = self.pst.store();
        let root_id = store.properties().ipm_sub_tree_entry_id().map_err(io)?;
        let root = store.open_folder(&root_id).map_err(io)?;
        self.seen.insert(u32::from(NodeId::from(&root_id)));
        let mut out = Vec::new();
        self.children(&store, &root, &[], &mut out);
        Ok(out)
    }

    fn children(&mut self, store: &Rc<dyn Store>, folder: &Rc<dyn Folder>, path: &[String], out: &mut Vec<FolderEntry>) {
        if path.len() >= MAX_DEPTH {
            return;
        }
        let Some(table) = folder.hierarchy_table() else { return };
        let nodes: Vec<NodeId> = table.rows_matrix().map(|r| NodeId::from(u32::from(r.id()))).collect();
        for node in nodes {
            if !self.seen.insert(u32::from(node)) {
                continue;
            }
            let Ok(id) = store.properties().make_entry_id(node) else { continue };
            let Ok(sub) = store.open_folder(&id) else { continue };
            let name = sub.properties().display_name().unwrap_or_default();
            let name = if name.trim().is_empty() { "Ordner".to_string() } else { name.trim().to_string() };
            let mut p = path.to_vec();
            p.push(name);
            out.push(FolderEntry { path: p.clone(), folder: sub.clone() });
            self.children(store, &sub, &p, out);
        }
    }

    /// Einträge eines Ordners, die nach Mail aussehen.
    fn mail_ids(&self, folder: &Rc<dyn Folder>) -> Vec<EntryId> {
        let store = self.pst.store();
        let Some(table) = folder.contents_table() else { return Vec::new() };
        table
            .rows_matrix()
            .filter(|row| match row_props(table.as_ref(), row).get(&0x001A) {
                Some(v) => importable(&string(v, None).unwrap_or_default()),
                None => true,
            })
            .filter_map(|row| store.properties().make_entry_id(NodeId::from(u32::from(row.id()))).ok())
            .collect()
    }
}

/// Ordner mit der Zahl ihrer Mails, für die Vorschau vor dem Import.
pub fn scan(path: &Path) -> R<Vec<FolderInfo>> {
    let mut w = Walker::new(path)?;
    let folders = w.folders()?;
    Ok(folders.iter().map(|f| FolderInfo { path: f.path.clone(), count: w.mail_ids(&f.folder).len() }).collect())
}

/// Liest alle Mails und meldet sie einzeln an `f`. Gibt `f` `false` zurück, endet das Lesen.
pub fn read(path: &Path, f: &mut dyn FnMut(Item) -> bool) -> R<()> {
    let mut w = Walker::new(path)?;
    for entry in w.folders()? {
        for id in w.mail_ids(&entry.folder) {
            let item = match w.pst.message(&id) {
                Ok((m, atts)) => {
                    let class = m.properties().message_class().unwrap_or_default();
                    if !importable(&class) {
                        continue;
                    }
                    let flags = m.properties().message_flags().unwrap_or(0);
                    let raw = mime::build(&parts(m.as_ref(), &atts, 0));
                    Item::Mail { folder: &entry.path, mail: Mail { raw, seen: flags & 0x1 != 0 } }
                }
                Err(e) => Item::Failed { folder: &entry.path, error: e.0 },
            };
            if !f(item) {
                return Ok(());
            }
        }
    }
    Ok(())
}

// ---- Eigenschaften lesen ----

fn trim_nul(s: String) -> String {
    s.trim_end_matches('\0').to_string()
}

/// Text einer Eigenschaft; 8-Bit-Text in der Codepage der Mail.
fn string(v: &PropertyValue, cp: Option<u16>) -> Option<String> {
    match v {
        PropertyValue::Unicode(u) => Some(trim_nul(String::from_utf16_lossy(u.buffer()))),
        PropertyValue::String8(s) => Some(trim_nul(decode_bytes(s.buffer(), cp))),
        PropertyValue::Binary(b) => Some(trim_nul(decode_bytes(b.buffer(), cp))),
        _ => None,
    }
}

fn decode_bytes(bytes: &[u8], cp: Option<u16>) -> String {
    let enc = cp.and_then(codepage::to_encoding).unwrap_or(encoding_rs::WINDOWS_1252);
    enc.decode(bytes).0.into_owned()
}

fn int(v: Option<&PropertyValue>) -> Option<i32> {
    match v? {
        PropertyValue::Integer32(i) => Some(*i),
        PropertyValue::Integer16(i) => Some(*i as i32),
        _ => None,
    }
}

/// FILETIME (100 ns seit 1601) als UTC-Zeit.
fn time(v: Option<&PropertyValue>) -> Option<DateTime<Utc>> {
    let PropertyValue::Time(t) = v? else { return None };
    let secs = t.div_euclid(10_000_000) - 11_644_473_600;
    let nanos = (t.rem_euclid(10_000_000) * 100) as u32;
    DateTime::from_timestamp(secs, nanos).filter(|d| d.timestamp() > 0)
}

/// Betreffzeilen können mit einem Präfix-Marker beginnen (0x01, Länge).
fn subject(v: &PropertyValue, cp: Option<u16>) -> Option<String> {
    let s = string(v, cp)?;
    let mut chars = s.chars();
    Some(match chars.next() {
        Some('\u{1}') => {
            chars.next();
            chars.as_str().to_string()
        }
        _ => s,
    })
}

struct Props<'a> {
    get: &'a dyn Fn(u16) -> Option<&'a PropertyValue>,
    cp: Option<u16>,
}

impl Props<'_> {
    fn s(&self, id: u16) -> Option<String> {
        (self.get)(id).and_then(|v| string(v, self.cp)).filter(|s| !s.trim().is_empty())
    }
    fn email(&self, ids: &[u16]) -> Option<String> {
        ids.iter().filter_map(|&i| self.s(i)).find(|e| e.contains('@'))
    }
}

fn recipients(m: &dyn Message, cp: Option<u16>) -> [Vec<Addr>; 3] {
    let mut out: [Vec<Addr>; 3] = Default::default();
    let Some(table) = m.recipient_table() else { return out };
    for row in table.rows_matrix() {
        let props = row_props(table.as_ref(), row);
        let get = |id: u16| props.get(&id);
        let p = Props { get: &get, cp };
        let kind = int(props.get(&0x0C15)).unwrap_or(1);
        let Some(email) = p.email(&[0x39FE, 0x3003]) else { continue };
        let name = p.s(0x3001).unwrap_or_default();
        let slot = match kind {
            2 => 1,
            3 => 2,
            _ => 0,
        };
        out[slot].push(Addr { name, email });
    }
    out
}

fn parts(m: &dyn Message, atts: &[Rc<dyn Attachment>], depth: usize) -> MailParts {
    let props = m.properties();
    // Codepage der Mail (PR_MESSAGE_CODEPAGE), sonst die Internet-Codepage.
    let cp = int(props.get(0x3FFD)).or(int(props.get(0x3FDE))).and_then(|c| u16::try_from(c).ok());
    let get = |id: u16| props.get(id);
    let p = Props { get: &get, cp };

    let from_email = p.email(&[0x5D02, 0x0065, 0x5D01, 0x0C1F]);
    let from = from_email.map(|email| Addr { name: p.s(0x0042).or(p.s(0x0C1A)).unwrap_or_default(), email });
    let [to, cc, bcc] = recipients(m, cp);

    let text = p.s(0x1000);
    let html_cp = int(props.get(0x3FDE)).and_then(|c| u16::try_from(c).ok()).or(cp);
    let mut html = props.get(0x1013).and_then(|v| string(v, html_cp)).filter(|s| !s.trim().is_empty());
    let mut text = text;
    if html.is_none() {
        if let Some(PropertyValue::Binary(b)) = props.get(0x1009) {
            if let Ok(r) = compressed_rtf::decompress_rtf(b.buffer()) {
                match rtf::decode(&r) {
                    rtf::RtfBody::Html(h) if !h.trim().is_empty() => html = Some(h),
                    rtf::RtfBody::Text(t) if text.is_none() && !t.trim().is_empty() => text = Some(t),
                    _ => {}
                }
            }
        }
    }

    let mut out = MailParts {
        transport_headers: p.s(0x007D),
        subject: props.get(0x0037).and_then(|v| subject(v, cp)).unwrap_or_default(),
        from,
        to,
        cc,
        bcc,
        date: time(props.get(0x0039)).or(time(props.get(0x0E06))).or(time(props.get(0x3007))),
        message_id: p.s(0x1035),
        in_reply_to: p.s(0x1042),
        references: p.s(0x1039),
        text,
        html,
        ..Default::default()
    };

    for a in atts {
        let ap = a.properties();
        let get = |id: u16| ap.get(id);
        let p = Props { get: &get, cp };
        let name = p.s(0x3707).or(p.s(0x3704)).or(p.s(0x3001)).unwrap_or_default();
        match a.data() {
            Some(AttachmentData::Binary(b)) => out.attachments.push(Att {
                name,
                mime: p.s(0x370E).unwrap_or_default(),
                data: b.buffer().to_vec(),
                content_id: p.s(0x3712),
            }),
            Some(AttachmentData::Message(inner)) if depth < MAX_EMBED => {
                let inner_parts = parts(inner.as_ref(), &[], depth + 1);
                let base = if name.trim().is_empty() { inner_parts.subject.clone() } else { name };
                let base = if base.trim().is_empty() { "Nachricht".to_string() } else { base };
                let file = if base.to_ascii_lowercase().ends_with(".eml") { base } else { format!("{base}.eml") };
                out.messages.push((file, mime::build(&inner_parts)));
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes() {
        for c in ["IPM.Note", "IPM.Note.SMIME", "IPM.Schedule.Meeting.Request", "REPORT.IPM.Note.NDR", ""] {
            assert!(importable(c), "{c}");
        }
        for c in ["IPM.Contact", "IPM.Appointment", "IPM.Task", "IPM.StickyNote", "IPM.DistList"] {
            assert!(!importable(c), "{c}");
        }
    }

    #[test]
    fn filetime() {
        // 2023-11-14 22:13:20 UTC
        let ft = (1_700_000_000i64 + 11_644_473_600) * 10_000_000;
        assert_eq!(time(Some(&PropertyValue::Time(ft))).unwrap().timestamp(), 1_700_000_000);
        assert!(time(Some(&PropertyValue::Time(0))).is_none());
        assert!(time(Some(&PropertyValue::Time(i64::MIN))).is_none());
    }

    #[test]
    fn not_a_pst() {
        let dir = std::env::temp_dir().join(format!("bk-pst-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("kaputt.pst");
        std::fs::write(&f, b"!BDN das ist keine echte Datei").unwrap();
        assert!(scan(&f).is_err());
        std::fs::write(&f, b"").unwrap();
        assert!(read(&f, &mut |_| true).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn empty_pst_from_microsoft() {
        // Leere Beispieldatei aus outlook-pst (MIT), siehe tests/data/README.md.
        let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/Empty.pst");
        let folders = scan(&f).unwrap();
        assert!(folders.iter().all(|f| f.count == 0), "{folders:?}");
        let mut n = 0;
        read(&f, &mut |_| {
            n += 1;
            true
        })
        .unwrap();
        assert_eq!(n, 0);
    }
}

#[cfg(test)]
mod sample_tests {
    use super::*;
    use mail_parser::{MessageParser, MimeHeaders};

    fn collect(name: &str) -> Vec<(Vec<String>, Mail)> {
        let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name);
        let mut out = Vec::new();
        read(&f, &mut |item| {
            match item {
                Item::Mail { folder, mail } => out.push((folder.to_vec(), mail)),
                Item::Failed { error, .. } => panic!("{error}"),
            }
            true
        })
        .unwrap();
        out
    }

    #[test]
    fn samples_convert() {
        for name in ["sample-unicode.pst", "sample-ansi.pst"] {
            let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name);
            let folders = scan(&f).unwrap();
            let count = |p: &[&str]| folders.iter().find(|f| f.path == p).map(|f| f.count);
            assert_eq!(count(&["Inbox"]), Some(2), "{name}: {folders:?}");
            assert_eq!(count(&["Inbox", "Rechnungen"]), Some(1), "{name}");
            assert_eq!(count(&["Contacts"]), Some(0), "{name}: Kontakte sind keine Mails");

            let mails = collect(name);
            assert_eq!(mails.len(), 3, "{name}");
            let (folder, first) = &mails[0];
            assert_eq!(folder, &["Inbox"]);
            assert!(first.seen);
            let m = MessageParser::default().parse(&first.raw).unwrap();
            assert_eq!(m.subject(), Some("Bericht Grüße"), "{name}");
            let from = m.from().unwrap().first().unwrap();
            assert_eq!(from.address(), Some("joerg@example.de"));
            assert_eq!(from.name(), Some("Jörg Müller"), "{name}");
            assert_eq!(m.to().unwrap().first().unwrap().address(), Some("anna@example.de"));
            assert_eq!(m.cc().unwrap().first().unwrap().address(), Some("cc@example.de"));
            assert_eq!(m.date().unwrap().to_timestamp(), 1_700_000_000);
            assert!(m.body_html(0).unwrap().contains("cid:logo@bk"), "{name}");
            assert!(m.body_text(0).unwrap().contains("anbei der Bericht"));
            let names: Vec<_> = m.attachments().filter_map(|a| a.attachment_name()).collect();
            assert!(names.contains(&"Übersicht.pdf"), "{name}: {names:?}");
            // Die angehängte Mail aus der Testdatei kann Microsofts Leser (1.2) nicht öffnen;
            // sie fehlt dann, ohne den Rest der Mail zu stören. Die Umwandlung selbst prüft mime.rs.

            assert!(!mails[1].1.seen, "{name}: zweite Mail ist ungelesen");
            assert_eq!(mails[2].0, ["Inbox", "Rechnungen"]);
        }
    }

    /// Zufällig beschädigte Dateien dürfen Fehler liefern, aber nie abstürzen.
    #[test]
    fn corrupted_files_do_not_panic() {
        let src = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/sample-unicode.pst")).unwrap();
        let dir = std::env::temp_dir().join(format!("bk-pst-fuzz-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x.pst");
        let mut seed: u64 = 0x9E3779B97F4A7C15;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut panics = 0;
        let rounds = std::env::var("PST_FUZZ_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
        for _ in 0..rounds {
            let mut data = src.clone();
            for _ in 0..(1 + rnd() % 16) {
                let i = (rnd() as usize) % data.len();
                data[i] = rnd() as u8;
            }
            std::fs::write(&f, &data).unwrap();
            let r = std::panic::catch_unwind(|| {
                let _ = scan(&f);
                let _ = read(&f, &mut |_| true);
            });
            if r.is_err() {
                panics += 1;
            }
        }
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(panics, 0);
    }
}
