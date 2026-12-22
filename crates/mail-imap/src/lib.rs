//! IMAP-Backend auf Basis von `async-imap`.
//!
//! - Verbindungen nur verschlüsselt: implizites TLS (993) oder STARTTLS (143).
//!   Eine Klartext-Anmeldung ist bewusst nicht vorgesehen.
//! - Zertifikate werden gegen den Zertifikatsspeicher des Betriebssystems
//!   geprüft (`rustls-platform-verifier`), damit auch Firmen-CAs funktionieren.
//! - Anmeldung per LOGIN (Passwort) oder SASL XOAUTH2 (Microsoft OAuth2).
//! - Abgleich über UIDVALIDITY/UID: neue Nachrichten, Flags und Löschungen.

use async_imap::types::{Fetch, Flag, NameAttribute};
use async_imap::{Authenticator, Client, Session};
use async_trait::async_trait;
use futures::TryStreamExt;
use mail_core::parse::parse_header;
use mail_core::*;
use rustls_platform_verifier::BuilderVerifierExt;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;

/// So viele der neuesten Entwürfe werden nach eigenen Fassungen durchgesehen.
const DRAFT_SCAN: u32 = 100;

/// Höchstens so lange auf NOOP oder LOGOUT warten.
const PING_TIMEOUT: Duration = Duration::from_secs(8);
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::{self, ClientConfig};
use tokio_rustls::TlsConnector;

type ImapSession = Session<TlsStream<TcpStream>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
/// So viele der neuesten Mails lädt der erste Abgleich eines Ordners sofort.
const FIRST_BATCH: usize = 200;

const SUMMARY_ITEMS: &str = "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER.FIELDS (FROM TO SUBJECT DATE CONTENT-TYPE IMPORTANCE X-PRIORITY PRIORITY AUTHENTICATION-RESULTS)])";

pub struct ImapBackend {
    account: Account,
    credentials: Credentials,
    session: Option<ImapSession>,
    selected: Option<String>,
    /// UIDVALIDITY des geöffneten Ordners.
    validity: Option<u32>,
    /// Gmail: Pfad von „Alle Nachrichten“ (`\All`), einmal je Verbindung ermittelt.
    /// `Some(None)`: kein Gmail oder kein solcher Ordner.
    gmail_all: Option<Option<String>>,
}

/// Gmail zeigt in „Alle Nachrichten“ auch alles aus dem Posteingang. Als Archiv
/// gilt nur, was kein Posteingang-Label (mehr) trägt.
const GMAIL_ARCHIVED: &str = "X-GM-RAW \"-in:inbox\"";

impl ImapBackend {
    pub fn new(account: Account, credentials: Credentials) -> Self {
        Self { account, credentials, session: None, selected: None, validity: None, gmail_all: None }
    }

    fn server(&self) -> Result<&ServerConfig> {
        match &self.account.incoming {
            IncomingConfig::Imap(s) => Ok(s),
            _ => Err(MailError::Protocol("Konto ist kein IMAP-Konto".into())),
        }
    }

    fn session(&mut self) -> Result<&mut ImapSession> {
        self.session.as_mut().ok_or_else(|| MailError::Connection("nicht verbunden".into()))
    }

    /// Ist `folder` Gmails „Alle Nachrichten“? Dann wird es als Archiv ohne
    /// Posteingang behandelt.
    async fn is_gmail_all(&mut self, folder: &str) -> Result<bool> {
        if self.gmail_all.is_none() {
            let session = self.session()?;
            let caps = session.capabilities().await.map_err(proto)?;
            let mut path = None;
            if caps.has_str("X-GM-EXT-1") {
                let names: Vec<_> = session.list(Some(""), Some("*")).await.map_err(proto)?.try_collect().await.map_err(proto)?;
                path = names.iter().find(|n| n.attributes().iter().any(|a| matches!(a, NameAttribute::All))).map(|n| n.name().to_string());
            }
            self.gmail_all = Some(path);
        }
        Ok(self.gmail_all.as_ref().and_then(|p| p.as_deref()) == Some(folder))
    }

    /// Abgleich von Gmails „Alle Nachrichten“ als Archiv: nur Mails ohne
    /// Posteingang-Label. Mails, die anderswo archiviert wurden, behalten ihre
    /// alte UID; sie landen in `fill_ids` und die Engine holt sie nach.
    async fn sync_gmail_archive(&mut self, folder: &str, known: Option<FolderSyncState>) -> Result<FolderSync> {
        let mailbox = self.select(folder).await?;
        let account_id = self.account.id.clone();
        let uid_validity = mailbox.uid_validity.unwrap_or(0);
        let mut out = FolderSync::default();
        let known = known.filter(|k| k.uid_validity == uid_validity);
        out.reset = known.is_none();
        let since = self.account.offline_since(chrono::Utc::now());
        let session = self.session()?;
        let since_q = since.map(|d| format!("SINCE {} ", d.format("%-d-%b-%Y"))).unwrap_or_default();
        let mut recent: Vec<u32> = session.uid_search(format!("{since_q}{GMAIL_ARCHIVED}")).await.map_err(proto)?.into_iter().collect();
        recent.sort_unstable();
        let mut max_uid = known.map(|k| k.last_uid).unwrap_or(0);
        let new: Vec<u32> = match known {
            Some(k) => {
                let mut archived: Vec<u32> =
                    session.uid_search(GMAIL_ARCHIVED).await.map_err(proto)?.into_iter().filter(|u| *u <= k.last_uid).collect();
                archived.sort_unstable();
                if !archived.is_empty() {
                    let flags: Vec<Fetch> = session.uid_fetch(uid_set(&archived), "(UID FLAGS)").await.map_err(proto)?.try_collect().await.map_err(proto)?;
                    for f in &flags {
                        let Some(uid) = f.uid.filter(|u| *u <= k.last_uid) else { continue };
                        let fl: Vec<Flag<'_>> = f.flags().collect();
                        out.present_ids.push(uid.to_string());
                        out.flag_updates.push(FlagUpdate { id: uid.to_string(), seen: fl.contains(&Flag::Seen), flagged: fl.contains(&Flag::Flagged), keywords: keywords(&fl) });
                    }
                }
                out.fill_ids = recent.iter().filter(|u| **u <= k.last_uid).map(u32::to_string).collect();
                recent.into_iter().filter(|u| *u > k.last_uid).collect()
            }
            None => {
                if let Some(next) = mailbox.uid_next {
                    max_uid = max_uid.max(next.saturating_sub(1));
                }
                recent
            }
        };
        if !new.is_empty() {
            let fetched: Vec<Fetch> = session.uid_fetch(uid_set(&new), SUMMARY_ITEMS).await.map_err(proto)?.try_collect().await.map_err(proto)?;
            for f in &fetched {
                if let Some(s) = summary_from_fetch(&account_id, folder, f) {
                    max_uid = max_uid.max(f.uid.unwrap_or(0));
                    out.present_ids.push(s.id.clone());
                    out.new_messages.push(s);
                }
            }
        }
        out.state = Some(FolderSyncState { uid_validity, last_uid: max_uid });
        Ok(out)
    }

    async fn select(&mut self, folder: &str) -> Result<async_imap::types::Mailbox> {
        let mailbox = self.session()?.select(folder).await.map_err(proto)?;
        self.selected = Some(folder.to_string());
        self.validity = mailbox.uid_validity;
        Ok(mailbox)
    }

    /// Wartet per IMAP IDLE (RFC 2177) auf Änderungen in `folder`.
    /// `Ok(true)`: der Server hat etwas gemeldet; `Ok(false)`: Zeit abgelaufen.
    /// Ohne IDLE-Unterstützung `NotImplemented`, dann bleibt es beim Abfragen.
    pub async fn idle(&mut self, folder: &str, timeout: Duration) -> Result<bool> {
        if self.session.is_none() {
            self.connect().await?;
        }
        let caps = self.session()?.capabilities().await.map_err(proto)?;
        if !caps.has_str("IDLE") {
            return Err(MailError::NotImplemented("IMAP IDLE"));
        }
        self.select(folder).await?;
        let session = self.session.take().ok_or_else(|| MailError::Connection("nicht verbunden".into()))?;
        let mut handle = session.idle();
        if let Err(e) = handle.init().await {
            self.selected = None;
            return Err(proto(e));
        }
        let (wait, _stop) = handle.wait_with_timeout(timeout);
        let res = wait.await;
        // Nach einem Fehler ist die Verbindung unbrauchbar; dann neu verbinden.
        let session = handle.done().await.map_err(proto)?;
        self.session = Some(session);
        match res.map_err(proto)? {
            async_imap::extensions::idle::IdleResponse::NewData(_) => Ok(true),
            _ => Ok(false),
        }
    }

    /// Markiert eine Nachricht als gelöscht und entfernt sie endgültig.
    async fn expunge_uid(&mut self, folder: &str, id: &str) -> Result<()> {
        self.ensure_selected(folder).await?;
        let session = self.session()?;
        let caps = session.capabilities().await.map_err(proto)?;
        let _: Vec<Fetch> =
            session.uid_store(id, "+FLAGS.SILENT (\\Deleted)").await.map_err(proto)?.try_collect().await.map_err(proto)?;
        // Mit UIDPLUS nur diese Nachricht, sonst alle als gelöscht markierten.
        if caps.has_str("UIDPLUS") {
            let _: Vec<_> = session.uid_expunge(id).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        } else {
            let _: Vec<_> = session.expunge().await.map_err(proto)?.try_collect().await.map_err(proto)?;
        }
        Ok(())
    }

    /// UID einer gerade abgelegten Nachricht: die einzige neue ab `next` mit demselben Betreff.
    /// Bei mehreren (ein anderes Programm legt gleichzeitig ab) lieber keine als die falsche.
    async fn appended_uid(&mut self, folder: &str, next: u32, raw: &[u8]) -> Result<Option<String>> {
        self.select(folder).await?;
        let fetched: Vec<Fetch> = self
            .session()?
            .uid_fetch(format!("{next}:*"), "(UID BODY.PEEK[HEADER.FIELDS (SUBJECT)])")
            .await
            .map_err(proto)?
            .try_collect()
            .await
            .map_err(proto)?;
        // „n:*“ liefert auch dann die letzte Nachricht, wenn es keine neue gibt.
        let fresh: Vec<&Fetch> = fetched.iter().filter(|f| f.uid.is_some_and(|u| u >= next)).collect();
        let [one] = fresh[..] else { return Ok(None) };
        let same = mail_core::parse::subject(one.header().unwrap_or_default()) == mail_core::parse::subject(raw);
        Ok(one.uid.filter(|_| same).map(|u| u.to_string()))
    }

    async fn ensure_selected(&mut self, folder: &str) -> Result<()> {
        if self.selected.as_deref() != Some(folder) {
            self.select(folder).await?;
        }
        Ok(())
    }
}

/// Abgerissene Verbindungen gelten als Verbindungsfehler (offline), Antworten des
/// Servers (NO, BAD, nicht lesbar) als Protokollfehler.
fn proto(e: async_imap::error::Error) -> MailError {
    use async_imap::error::Error;
    match e {
        Error::Io(_) | Error::ConnectionLost => MailError::Connection(e.to_string()),
        _ => MailError::Protocol(e.to_string()),
    }
}

fn io(e: std::io::Error) -> MailError {
    MailError::Connection(e.to_string())
}

pub fn tls_connector() -> Result<TlsConnector> {
    // ring bleibt der TLS-Anbieter (ohne C-Toolchain unter Windows). rustls 0.23.48 markiert
    // ihn als veraltet, weil er keine Post-Quanten-Verfahren kann; TLS selbst ist unverändert.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .and_then(|b| b.with_platform_verifier())
        .map_err(|e| MailError::Connection(format!("TLS-Konfiguration: {e}")))?
        .with_no_client_auth();
    Ok(TlsConnector::from(Arc::new(config)))
}

async fn open_tls(server: &ServerConfig) -> Result<Client<TlsStream<TcpStream>>> {
    let tcp = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect((server.host.as_str(), server.port)))
        .await
        .map_err(|_| MailError::Connection(format!("Zeitüberschreitung bei {}:{}", server.host, server.port)))?
        .map_err(io)?;
    let name = rustls::pki_types::ServerName::try_from(server.host.clone())
        .map_err(|e| MailError::Connection(format!("Ungültiger Servername: {e}")))?;
    let tls = tls_connector()?;

    let tcp = match server.security {
        Security::Tls => tcp,
        Security::StartTls => {
            let mut plain = Client::new(tcp);
            plain
                .read_response()
                .await
                .map_err(io)?
                .ok_or_else(|| MailError::Connection("Server hat keine Begrüßung gesendet".into()))?;
            plain.run_command_and_check_ok("STARTTLS", None).await.map_err(|e| {
                MailError::Connection(format!("Server unterstützt kein STARTTLS ({e}); Verbindung abgebrochen"))
            })?;
            plain.into_inner()
        }
    };

    let stream = tls.connect(name, tcp).await.map_err(|e| MailError::Connection(format!("TLS: {e}")))?;
    let mut client = Client::new(stream);
    if server.security == Security::Tls {
        client
            .read_response()
            .await
            .map_err(io)?
            .ok_or_else(|| MailError::Connection("Server hat keine Begrüßung gesendet".into()))?;
    }
    Ok(client)
}

struct XOAuth2(String);

impl Authenticator for XOAuth2 {
    type Response = String;
    fn process(&mut self, _challenge: &[u8]) -> String {
        // Bei einem Fehler sendet der Server JSON als Challenge; eine leere
        // Antwort beendet den Austausch sauber mit NO.
        std::mem::take(&mut self.0)
    }
}

fn folder_role(path: &str, attrs: &[NameAttribute<'_>]) -> FolderRole {
    for a in attrs {
        match a {
            NameAttribute::Sent => return FolderRole::Sent,
            NameAttribute::Drafts => return FolderRole::Drafts,
            NameAttribute::Trash => return FolderRole::Trash,
            NameAttribute::Junk => return FolderRole::Junk,
            // Gmail kennt kein \Archive; dort heißt Archivieren „aus dem
            // Posteingang nehmen“, also nach „Alle Nachrichten“ (\All).
            NameAttribute::Archive | NameAttribute::All => return FolderRole::Archive,
            _ => {}
        }
    }
    // Server ohne SPECIAL-USE: übliche Namen erkennen.
    let leaf = path.rsplit(['/', '.']).next().unwrap_or(path).to_lowercase();
    match leaf.as_str() {
        "inbox" => FolderRole::Inbox,
        "sent" | "sent items" | "sent messages" | "gesendet" | "gesendete elemente" | "gesendete objekte" => FolderRole::Sent,
        "drafts" | "entwürfe" | "entwurf" => FolderRole::Drafts,
        "trash" | "deleted items" | "deleted messages" | "papierkorb" | "gelöschte elemente" => FolderRole::Trash,
        "junk" | "spam" | "junk-e-mail" | "junk e-mail" => FolderRole::Junk,
        "archive" | "archiv" => FolderRole::Archive,
        _ => FolderRole::Other,
    }
}

fn has_special_use(attrs: &[NameAttribute<'_>]) -> bool {
    attrs.iter().any(|a| {
        matches!(a, NameAttribute::Sent | NameAttribute::Drafts | NameAttribute::Trash | NameAttribute::Junk | NameAttribute::Archive | NameAttribute::All)
    })
}

/// Doppelte Sonderrollen auflösen. `flagged[i]`: Rolle von Ordner i kommt vom Server (SPECIAL-USE).
fn unique_roles(folders: &mut [Folder], flagged: &[bool]) {
    let mut winner: Vec<(FolderRole, usize)> = Vec::new();
    for (i, f) in folders.iter().enumerate() {
        if f.role == FolderRole::Other {
            continue;
        }
        match winner.iter_mut().find(|(r, _)| *r == f.role) {
            Some(w) => {
                if !flagged.get(w.1).copied().unwrap_or(false) && flagged.get(i).copied().unwrap_or(false) {
                    w.1 = i;
                }
            }
            None => winner.push((f.role, i)),
        }
    }
    for (i, f) in folders.iter_mut().enumerate() {
        if f.role != FolderRole::Other && !winner.iter().any(|(r, w)| *r == f.role && *w == i) {
            f.role = FolderRole::Other;
        }
    }
}

/// IMAP verwendet modifiziertes UTF-7 für Ordnernamen (RFC 3501, 5.1.3).
pub fn decode_utf7_imap(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('-') else {
            out.push_str(&rest[start..]);
            return out;
        };
        let chunk = &after[..end];
        if chunk.is_empty() {
            out.push('&');
        } else {
            let bytes = decode_b64(&chunk.replace(',', "/"));
            let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            out.push_str(&String::from_utf16_lossy(&units));
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Gegenstück zu [`decode_utf7_imap`]: Ordnernamen für den Server kodieren.
pub fn encode_utf7_imap(s: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";
    fn flush(out: &mut String, units: &mut Vec<u16>) {
        if units.is_empty() {
            return;
        }
        let bytes: Vec<u8> = units.drain(..).flat_map(u16::to_be_bytes).collect();
        out.push('&');
        let (mut buf, mut bits) = (0u32, 0);
        for b in bytes {
            buf = (buf << 8) | b as u32;
            bits += 8;
            while bits >= 6 {
                bits -= 6;
                out.push(T[((buf >> bits) & 63) as usize] as char);
            }
        }
        if bits > 0 {
            out.push(T[((buf << (6 - bits)) & 63) as usize] as char);
        }
        out.push('-');
    }
    let mut out = String::new();
    let mut units = Vec::new();
    for c in s.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut out, &mut units);
            if c == '&' { out.push_str("&-") } else { out.push(c) }
        } else {
            let mut b = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut b));
        }
    }
    flush(&mut out, &mut units);
    out
}

fn decode_b64(s: &str) -> Vec<u8> {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let (mut buf, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let Some(v) = T.iter().position(|&t| t == c) else { continue };
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

/// UID-Menge in kurzer Form: 1,2,3,7,8 wird zu 1:3,7:8. Erwartet aufsteigend sortierte UIDs.
fn uid_set(uids: &[u32]) -> String {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < uids.len() {
        let start = uids[i];
        let mut end = start;
        while i + 1 < uids.len() && uids[i + 1] == end + 1 {
            i += 1;
            end = uids[i];
        }
        parts.push(if start == end { start.to_string() } else { format!("{start}:{end}") });
        i += 1;
    }
    parts.join(",")
}

/// IMAP-Zeichenkette in Anführungszeichen; Steuerzeichen fliegen raus.
fn quote(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control()).collect();
    format!("\"{}\"", clean.replace('\\', "\\\\").replace('"', "\\\""))
}

fn summary_from_fetch(account: &str, folder: &str, f: &Fetch) -> Option<MessageSummary> {
    let uid = f.uid?;
    let header = f.header().and_then(parse_header);
    let flags: Vec<Flag<'_>> = f.flags().collect();
    let date = header
        .as_ref()
        .and_then(|h| h.date)
        .or_else(|| f.internal_date().map(|d| d.with_timezone(&chrono::Utc)))
        .unwrap_or_default();
    let (from, to, subject, has_attachments, importance, verified) = match header {
        Some(h) => (h.from, h.to, h.subject, h.has_attachments, h.importance, h.verified),
        None => (Address { name: None, email: String::new() }, Vec::new(), String::new(), false, Default::default(), false),
    };
    Some(MessageSummary {
        id: uid.to_string(),
        account_id: account.to_string(),
        folder: folder.to_string(),
        from,
        subject,
        preview: String::new(),
        date,
        seen: flags.contains(&Flag::Seen),
        flagged: flags.contains(&Flag::Flagged),
        has_attachments,
        to,
        keywords: keywords(&flags),
        importance,
        verified: Some(verified),
    })
}

/// Schlüsselwörter aus den Flags; Systemflags („\\…“) fallen weg.
/// Suche nach Mails im Offline-Zeitraum, die lokal vorhanden sein sollten. `SINCE` meint den
/// Eingang beim Server, aufgeräumt wird lokal aber nach dem Datum im Kopf der Mail. Darum muss
/// auch das passen (mit einem Tag Abstand für Zeitzonen), sonst würde eine alte, erst kürzlich
/// importierte Mail bei jedem Start gelöscht und wieder geladen.
fn offline_query(since: chrono::NaiveDate) -> String {
    let sent = since.succ_opt().unwrap_or(since);
    format!("SINCE {} SENTSINCE {}", since.format("%-d-%b-%Y"), sent.format("%-d-%b-%Y"))
}

fn keywords(flags: &[Flag<'_>]) -> Vec<String> {
    let mut out: Vec<String> = flags
        .iter()
        .filter_map(|f| match f {
            Flag::Custom(k) if mail_core::valid_keyword(k) => Some(k.to_string()),
            _ => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[async_trait]
impl MailBackend for ImapBackend {
    fn set_credentials(&mut self, credentials: Credentials) {
        self.credentials = credentials;
    }

    async fn connect(&mut self) -> Result<()> {
        if self.session.is_some() {
            return Ok(());
        }
        let client = open_tls(self.server()?).await?;
        let session = match &self.credentials {
            Credentials::Password { username, password } => client.login(username, password).await,
            Credentials::OAuth2 { username, access_token } => {
                let token = format!("user={username}\x01auth=Bearer {access_token}\x01\x01");
                client.authenticate("XOAUTH2", XOAuth2(token)).await
            }
        }
        .map_err(|(e, _)| match e {
            // Abbruch während der Anmeldung ist kein abgelehntes Passwort.
            async_imap::error::Error::Io(_) | async_imap::error::Error::ConnectionLost => MailError::Connection(e.to_string()),
            // Vorübergehend nicht verfügbar (RFC 5530): später erneut versuchen.
            async_imap::error::Error::No(ref t) if t.contains("[UNAVAILABLE]") => MailError::Connection(e.to_string()),
            _ => MailError::Auth(e.to_string()),
        })?;
        self.session = Some(session);
        self.selected = None;
        Ok(())
    }

    async fn list_folders(&mut self) -> Result<Vec<Folder>> {
        let account_id = self.account.id.clone();
        let session = self.session()?;
        let names: Vec<_> = session.list(Some(""), Some("*")).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        let mut folders = Vec::new();
        for n in &names {
            if n.attributes().iter().any(|a| matches!(a, NameAttribute::NoSelect)) {
                continue;
            }
            let path = n.name().to_string();
            let display = decode_utf7_imap(path.rsplit(n.delimiter().unwrap_or("/")).next().unwrap_or(&path));
            let role = if path.eq_ignore_ascii_case("INBOX") { FolderRole::Inbox } else { folder_role(&display, n.attributes()) };
            folders.push(Folder { account_id: account_id.clone(), path, name: display, role, unread: 0, total: 0, delimiter: n.delimiter().map(str::to_string) });
        }
        // Jede Sonderrolle nur einmal: per SPECIAL-USE markierte Ordner gehen vor,
        // ein nur am Namen erkannter zweiter („Archiv“ neben „Archive“) bleibt ein normaler Ordner.
        let flagged: Vec<bool> = names
            .iter()
            .filter(|n| !n.attributes().iter().any(|a| matches!(a, NameAttribute::NoSelect)))
            .map(|n| n.name().eq_ignore_ascii_case("INBOX") || has_special_use(n.attributes()))
            .collect();
        unique_roles(&mut folders, &flagged);
        for f in &mut folders {
            if let Ok(st) = session.status(&f.path, "(MESSAGES UNSEEN)").await {
                f.total = st.exists;
                f.unread = st.unseen.unwrap_or(0);
            }
        }
        // Gmail: „Alle Nachrichten“ zählt als Archiv nur ohne Posteingang.
        self.gmail_all = None;
        let all = folders.iter().position(|f| f.role == FolderRole::Archive);
        if let Some(i) = all {
            let path = folders[i].path.clone();
            if self.is_gmail_all(&path).await? {
                self.select(&path).await?;
                let session = self.session()?;
                folders[i].total = session.uid_search(GMAIL_ARCHIVED).await.map_err(proto)?.len() as u32;
                folders[i].unread = session.uid_search(format!("UNSEEN {GMAIL_ARCHIVED}")).await.map_err(proto)?.len() as u32;
            }
        }
        Ok(folders)
    }

    async fn sync_folder(&mut self, folder: &str, known: Option<FolderSyncState>) -> Result<FolderSync> {
        if self.is_gmail_all(folder).await? {
            return self.sync_gmail_archive(folder, known).await;
        }
        let mailbox = self.select(folder).await?;
        let account_id = self.account.id.clone();
        let uid_validity = mailbox.uid_validity.unwrap_or(0);
        let mut out = FolderSync::default();
        let known = known.filter(|k| k.uid_validity == uid_validity);
        out.reset = known.is_none();
        let since = self.account.offline_since(chrono::Utc::now());
        let session = self.session()?;

        let mut fetched: Vec<Fetch> = Vec::new();
        let mut max_uid = known.map(|k| k.last_uid).unwrap_or(0);

        if mailbox.exists > 0 {
            match known {
                Some(k) => {
                    // Neue Nachrichten. `n:*` liefert immer mindestens die letzte
                    // Nachricht, daher anschließend nach UID filtern.
                    let stream = session.uid_fetch(format!("{}:*", k.last_uid + 1), SUMMARY_ITEMS).await.map_err(proto)?;
                    fetched = stream.try_collect().await.map_err(proto)?;
                    fetched.retain(|f| f.uid.is_some_and(|u| u > k.last_uid));

                    // Flags und Löschungen im bekannten Bereich.
                    if k.last_uid > 0 {
                        let stream = session.uid_fetch(format!("1:{}", k.last_uid), "(UID FLAGS)").await.map_err(proto)?;
                        let flags: Vec<Fetch> = stream.try_collect().await.map_err(proto)?;
                        for f in &flags {
                            let Some(uid) = f.uid.filter(|u| *u <= k.last_uid) else { continue };
                            let fl: Vec<Flag<'_>> = f.flags().collect();
                            out.present_ids.push(uid.to_string());
                            out.flag_updates.push(FlagUpdate { id: uid.to_string(), seen: fl.contains(&Flag::Seen), flagged: fl.contains(&Flag::Flagged), keywords: keywords(&fl) });
                        }
                        // Was lokal da sein sollte, etwa weil ein erster Abgleich unterbrochen
                        // wurde: Fehlendes holt die Engine über `fill_ids` nach.
                        out.fill_ids = match since {
                            None => out.present_ids.clone(),
                            // Lehnt der Server diese Suche ab, klappt der Abgleich trotzdem.
                            Some(d) => match session.uid_search(offline_query(d)).await {
                                Ok(uids) => uids.into_iter().filter(|u| *u <= k.last_uid).map(|u| u.to_string()).collect(),
                                Err(async_imap::error::Error::No(_) | async_imap::error::Error::Bad(_)) => Vec::new(),
                                Err(e) => return Err(proto(e)),
                            },
                        };
                    }
                }
                None => {
                    // Erster Abgleich: nur die neuesten Mails sofort laden, damit die Liste
                    // schnell gefüllt ist. Den Rest holt die Engine in Paketen über `fill_ids`
                    // nach (mit Fortschrittsanzeige). Ältere Mails außerhalb des
                    // Offline-Zeitraums holt bei Bedarf `fetch_older`.
                    let query = match since {
                        Some(since) => format!("SINCE {}", since.format("%-d-%b-%Y")),
                        None => "ALL".to_string(),
                    };
                    let mut uids: Vec<u32> = session.uid_search(query).await.map_err(proto)?.into_iter().collect();
                    uids.sort_unstable();
                    // Alles bis jetzt gilt als abgeglichen, auch ältere Mails mit hoher UID.
                    if let Some(next) = mailbox.uid_next {
                        max_uid = max_uid.max(next.saturating_sub(1));
                    }
                    max_uid = max_uid.max(uids.last().copied().unwrap_or(0));
                    let first = uids.len().saturating_sub(FIRST_BATCH);
                    if !uids.is_empty() {
                        let stream = session.uid_fetch(uid_set(&uids[first..]), SUMMARY_ITEMS).await.map_err(proto)?;
                        fetched = stream.try_collect().await.map_err(proto)?;
                    }
                    out.fill_ids = uids[..first].iter().map(u32::to_string).collect();
                    out.present_ids.extend(out.fill_ids.iter().cloned());
                }
            }
        }

        for f in &fetched {
            if let Some(s) = summary_from_fetch(&account_id, folder, f) {
                max_uid = max_uid.max(f.uid.unwrap_or(0));
                out.present_ids.push(s.id.clone());
                out.new_messages.push(s);
            }
        }
        out.state = Some(FolderSyncState { uid_validity, last_uid: max_uid });
        Ok(out)
    }

    async fn fetch_raw(&mut self, folder: &str, id: &str) -> Result<Vec<u8>> {
        self.ensure_selected(folder).await?;
        let uid: u32 = id.parse().map_err(|_| MailError::Protocol(format!("Ungültige UID {id}")))?;
        let session = self.session()?;
        let fetched: Vec<Fetch> = session.uid_fetch(uid.to_string(), "(UID BODY.PEEK[])").await.map_err(proto)?.try_collect().await.map_err(proto)?;
        fetched
            .iter()
            .find(|f| f.uid == Some(uid))
            .and_then(|f| f.body())
            .map(<[u8]>::to_vec)
            .ok_or_else(|| MailError::Protocol("Nachricht nicht mehr auf dem Server".into()))
    }

    async fn set_seen(&mut self, folder: &str, id: &str, seen: bool) -> Result<()> {
        self.ensure_selected(folder).await?;
        let op = if seen { "+FLAGS.SILENT (\\Seen)" } else { "-FLAGS.SILENT (\\Seen)" };
        let session = self.session()?;
        let _: Vec<Fetch> = session.uid_store(id, op).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(())
    }

    async fn mark_folder_seen(&mut self, folder: &str) -> Result<()> {
        let mailbox = self.select(folder).await?;
        if mailbox.exists == 0 {
            return Ok(());
        }
        let session = self.session()?;
        let _: Vec<Fetch> = session.store("1:*", "+FLAGS.SILENT (\\Seen)").await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(())
    }

    async fn empty_folder(&mut self, folder: &str) -> Result<()> {
        let mailbox = self.select(folder).await?;
        if mailbox.exists == 0 {
            return Ok(());
        }
        let session = self.session()?;
        let _: Vec<Fetch> = session.store("1:*", "+FLAGS.SILENT (\\Deleted)").await.map_err(proto)?.try_collect().await.map_err(proto)?;
        let _: Vec<_> = session.expunge().await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(())
    }

    async fn set_flagged(&mut self, folder: &str, id: &str, flagged: bool) -> Result<()> {
        self.ensure_selected(folder).await?;
        let op = if flagged { "+FLAGS.SILENT (\\Flagged)" } else { "-FLAGS.SILENT (\\Flagged)" };
        let session = self.session()?;
        let _: Vec<Fetch> = session.uid_store(id, op).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(())
    }

    async fn set_keyword(&mut self, folder: &str, id: &str, keyword: &str, on: bool) -> Result<()> {
        if !mail_core::valid_keyword(keyword) {
            return Err(MailError::Protocol(format!("Ungültiger Tag: {keyword}")));
        }
        let mailbox = self.select(folder).await?;
        let known = mailbox.permanent_flags.iter().any(|f| matches!(f, Flag::Custom(k) if k.eq_ignore_ascii_case(keyword)));
        // Ohne „\\*“ in PERMANENTFLAGS kann der Server keine neuen Schlüsselwörter speichern.
        if !mailbox.permanent_flags.is_empty() && !known && !mailbox.permanent_flags.contains(&Flag::MayCreate) {
            // Setzen: Die Engine speichert den Tag dann lokal. Entfernen: Auf dem Server
            // kann er nicht stehen, also nichts zu tun.
            return if on { Err(MailError::NotImplemented("Tags")) } else { Ok(()) };
        }
        let op = format!("{}FLAGS.SILENT ({keyword})", if on { "+" } else { "-" });
        let session = self.session()?;
        let _: Vec<Fetch> = session.uid_store(id, op).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(())
    }

    async fn search(&mut self, folder: &str, query: &str, limit: usize) -> Result<Vec<MessageSummary>> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        self.ensure_selected(folder).await?;
        let account_id = self.account.id.clone();
        let session = self.session()?;
        let caps = session.capabilities().await.map_err(proto)?;
        // Operatoren (from:, has:attachment …) auf IMAP SEARCH abbilden; Gmail
        // bekommt dieselbe Anfrage in seiner eigenen Suchsprache.
        let parsed = mail_core::query::Query::parse(q);
        let cmd = if caps.has_str("X-GM-EXT-1") {
            format!("X-GM-RAW {}", quote(&parsed.to_gmail()))
        } else {
            parsed.to_imap()
        };
        let gmail = caps.has_str("X-GM-EXT-1");
        let mut uids: Vec<u32> = session.uid_search(cmd).await.map_err(proto)?.into_iter().collect();
        uids.sort_unstable_by(|a, b| b.cmp(a));
        uids.truncate(limit);
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        let set = uids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let fetched: Vec<Fetch> = session.uid_fetch(set, SUMMARY_ITEMS).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        let mut out: Vec<MessageSummary> = fetched.iter().filter_map(|f| summary_from_fetch(&account_id, folder, f)).collect();
        // „has:attachment“ kennt IMAP SEARCH nicht: an den Kopfdaten nachprüfen.
        if !gmail {
            if let Some(h) = parsed.has_attachment {
                out.retain(|m| m.has_attachments == h);
            }
        }
        out.sort_by(|a, b| b.date.cmp(&a.date));
        Ok(out)
    }

    async fn delete(&mut self, folder: &str, id: &str, trash: Option<&str>) -> Result<()> {
        match trash.filter(|t| *t != folder) {
            Some(t) => self.move_message(folder, id, t).await,
            None => self.expunge_uid(folder, id).await,
        }
    }

    async fn move_message(&mut self, folder: &str, id: &str, target: &str) -> Result<()> {
        if target == folder {
            return Ok(());
        }
        self.ensure_selected(folder).await?;
        let session = self.session()?;
        let caps = session.capabilities().await.map_err(proto)?;
        if caps.has_str("MOVE") {
            return session.uid_mv(id, target).await.map_err(proto);
        }
        session.uid_copy(id, target).await.map_err(proto)?;
        self.expunge_uid(folder, id).await
    }

    async fn copy_message(&mut self, folder: &str, id: &str, target: &str) -> Result<()> {
        self.ensure_selected(folder).await?;
        self.session()?.uid_copy(id, target).await.map_err(proto)
    }

    async fn create_folder(&mut self, path: &str) -> Result<()> {
        self.session()?.create(path).await.map_err(proto)?;
        // Abonnieren, damit andere Programme den Ordner auch zeigen; Fehler egal.
        let _ = self.session()?.subscribe(path).await;
        Ok(())
    }

    async fn rename_folder(&mut self, from: &str, to: &str) -> Result<()> {
        // Ein ausgewählter Ordner darf nicht umbenannt werden.
        if self.selected.is_some() {
            let _ = self.session()?.close().await;
            self.selected = None;
        }
        self.session()?.rename(from, to).await.map_err(proto)?;
        let _ = self.session()?.unsubscribe(from).await;
        let _ = self.session()?.subscribe(to).await;
        Ok(())
    }

    async fn delete_folder(&mut self, path: &str) -> Result<()> {
        if self.selected.is_some() {
            let _ = self.session()?.close().await;
            self.selected = None;
        }
        let _ = self.session()?.unsubscribe(path).await;
        self.session()?.delete(path).await.map_err(proto)
    }

    async fn uid_validity(&mut self, folder: &str) -> Result<Option<u32>> {
        self.ensure_selected(folder).await?;
        Ok(self.validity)
    }

    async fn fetch_summaries(&mut self, folder: &str, ids: &[String]) -> Result<Vec<MessageSummary>> {
        let mut uids: Vec<u32> = ids.iter().filter_map(|i| i.parse().ok()).collect();
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        uids.sort_unstable();
        self.ensure_selected(folder).await?;
        let account_id = self.account.id.clone();
        let session = self.session()?;
        let fetched: Vec<Fetch> = session.uid_fetch(uid_set(&uids), SUMMARY_ITEMS).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        Ok(fetched.iter().filter_map(|f| summary_from_fetch(&account_id, folder, f)).collect())
    }

    async fn fetch_older(
        &mut self,
        folder: &str,
        until: chrono::DateTime<chrono::Utc>,
        known: &std::collections::HashSet<String>,
        limit: usize,
    ) -> Result<Vec<MessageSummary>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let gmail_all = self.is_gmail_all(folder).await?;
        self.ensure_selected(folder).await?;
        let account_id = self.account.id.clone();
        let session = self.session()?;
        // BEFORE zählt nur ganze Tage; ein Tag Zugabe, Bekanntes wird ohnehin ausgelassen.
        let day = (until + chrono::Duration::days(1)).date_naive();
        let extra = if gmail_all { format!(" {GMAIL_ARCHIVED}") } else { String::new() };
        let mut uids: Vec<u32> = session
            .uid_search(format!("BEFORE {}{extra}", day.format("%-d-%b-%Y")))
            .await
            .map_err(proto)?
            .into_iter()
            .filter(|u| !known.contains(&u.to_string()))
            .collect();
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        uids.sort_unstable();
        // Erst nur die Eingangsdaten, damit wirklich die jüngsten der älteren Mails kommen
        // (UIDs sind nicht zwingend nach Datum sortiert).
        let dates: Vec<Fetch> = session.uid_fetch(uid_set(&uids), "(UID INTERNALDATE)").await.map_err(proto)?.try_collect().await.map_err(proto)?;
        let mut dated: Vec<(chrono::DateTime<chrono::FixedOffset>, u32)> =
            dates.iter().filter_map(|f| Some((f.internal_date()?, f.uid?))).collect();
        dated.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
        let mut take: Vec<u32> = dated.into_iter().take(limit).map(|(_, u)| u).collect();
        if take.is_empty() {
            return Ok(Vec::new());
        }
        take.sort_unstable();
        let fetched: Vec<Fetch> = session.uid_fetch(uid_set(&take), SUMMARY_ITEMS).await.map_err(proto)?.try_collect().await.map_err(proto)?;
        let mut out: Vec<MessageSummary> = fetched.iter().filter_map(|f| summary_from_fetch(&account_id, folder, f)).collect();
        out.sort_by(|a, b| b.date.cmp(&a.date));
        Ok(out)
    }

    async fn message_id(&mut self, folder: &str, id: &str) -> Result<Option<String>> {
        let uid: u32 = id.parse().map_err(|_| MailError::Protocol("Ungültige Nachrichten-ID".into()))?;
        self.ensure_selected(folder).await?;
        let fetched: Vec<Fetch> = self
            .session()?
            .uid_fetch(uid.to_string(), "(UID BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)])")
            .await
            .map_err(proto)?
            .try_collect()
            .await
            .map_err(proto)?;
        Ok(fetched.iter().find_map(|f| f.header().and_then(mail_core::parse::message_id)))
    }

    async fn find_by_header(&mut self, folder: &str, header: &str, value: &str) -> Result<Vec<String>> {
        if !header.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(MailError::Protocol("Ungültiger Kopfzeilenname".into()));
        }
        self.ensure_selected(folder).await?;
        // Gerade per APPEND abgelegte Entwürfe kennt eine Sitzung, die den Ordner schon
        // ausgewählt hat, bei manchen Servern erst nach einem NOOP; sonst bliebe die
        // neueste Fassung beim Verwerfen liegen.
        self.session()?.noop().await.map_err(proto)?;
        let uids = self.session()?.uid_search(format!("HEADER {header} {}", quote(value))).await.map_err(proto)?;
        let mut ids: Vec<u32> = uids.into_iter().collect();
        ids.sort_unstable();
        Ok(ids.into_iter().map(|u| u.to_string()).collect())
    }

    async fn find_draft(&mut self, folder: &str, header: &str, id: &str) -> Result<Vec<String>> {
        // Outlook.com findet eigene Kopfzeilen bei der Suche nicht (leeres Ergebnis oder NO). Darauf
        // allein darf sich das Ersetzen und Verwerfen nicht stützen, sonst sammeln sich Fassungen an.
        let mut ids = match self.find_by_header(folder, header, id).await {
            Ok(ids) => ids,
            Err(MailError::Protocol(_)) => Vec::new(),
            Err(e) => return Err(e),
        };
        // Deshalb zusätzlich die Kopfzeilen der neuesten Entwürfe selbst lesen.
        let exists = self.select(folder).await?.exists;
        if exists > 0 {
            let query = format!("(UID BODY.PEEK[HEADER.FIELDS (MESSAGE-ID {header})])");
            let fetched: Vec<Fetch> = self
                .session()?
                .fetch(format!("{}:{exists}", exists.saturating_sub(DRAFT_SCAN - 1).max(1)), query)
                .await
                .map_err(proto)?
                .try_collect()
                .await
                .map_err(proto)?;
            for f in &fetched {
                if let (Some(uid), Some(head)) = (f.uid, f.header()) {
                    if mail_core::parse::is_draft(head, header, id) {
                        ids.push(uid.to_string());
                    }
                }
            }
        }
        ids.sort();
        ids.dedup();
        Ok(ids)
    }

    async fn store_draft(&mut self, folder: &str, raw: &[u8], replace: &[String]) -> Result<Option<String>> {
        let next = self.select(folder).await?.uid_next;
        self.session()?.append(folder, Some("(\\Seen \\Draft)"), None, raw).await.map_err(proto)?;
        // Die alten Fassungen zuerst: Scheitert danach das Nachsehen, bleibt trotzdem nur eine liegen.
        self.expunge(folder, replace).await?;
        let Some(next) = next else { return Ok(None) };
        // Welche UID hat die neue Fassung bekommen? Fehler hier sind harmlos, der Entwurf liegt schon.
        Ok(self.appended_uid(folder, next, raw).await.unwrap_or(None))
    }

    async fn expunge(&mut self, folder: &str, ids: &[String]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        if ids.iter().any(|i| !i.chars().all(|c| c.is_ascii_digit())) {
            return Err(MailError::Protocol("Ungültige Nachrichten-ID".into()));
        }
        // Nach APPEND kennt die Sitzung den Ordner evtl. schon ausgewählt, aber nicht die neue Nachricht;
        // die UIDs der alten Entwürfe sind davon unberührt.
        self.expunge_uid(folder, &ids.join(",")).await
    }

    async fn append(&mut self, folder: &str, raw: &[u8], seen: bool) -> Result<()> {
        let flags = if seen { Some("(\\Seen)") } else { None };
        self.session()?.append(folder, flags, None, raw).await.map_err(proto)
    }

    async fn ping(&mut self) {
        let Some(s) = self.session.as_mut() else { return };
        // Eine still gekappte Verbindung würde sonst erst nach dem TCP-Timeout des Systems
        // auffallen (unter Linux bis zu 15 Minuten).
        if !matches!(tokio::time::timeout(PING_TIMEOUT, s.noop()).await, Ok(Ok(()))) {
            self.session = None;
            self.selected = None;
        }
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut s) = self.session.take() {
            // Auf einer toten Verbindung käme nie eine Antwort: nicht ewig warten.
            let _ = tokio::time::timeout(PING_TIMEOUT, s.logout()).await;
        }
        self.selected = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_skip_system_flags() {
        use std::borrow::Cow;
        let fl = [Flag::Seen, Flag::Custom(Cow::Borrowed("projekt")), Flag::Custom(Cow::Borrowed("\\Unknown")), Flag::Custom(Cow::Borrowed("$label1")), Flag::Custom(Cow::Borrowed("projekt"))];
        assert_eq!(keywords(&fl), ["$label1", "projekt"]);
    }

    #[test]
    fn offline_suche_prueft_eingang_und_maildatum() {
        let d = chrono::NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        assert_eq!(offline_query(d), "SINCE 31-Jan-2026 SENTSINCE 1-Feb-2026");
    }

    #[test]
    fn uid_sets_are_compressed() {
        assert_eq!(uid_set(&[1, 2, 3, 7, 8, 10]), "1:3,7:8,10");
        assert_eq!(uid_set(&[5]), "5");
        assert_eq!(uid_set(&[]), "");
    }

    #[test]
    fn quoting_search_terms() {
        assert_eq!(quote("Rechnung"), "\"Rechnung\"");
        assert_eq!(quote(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(quote("x\r\nA1 LOGOUT"), "\"xA1 LOGOUT\"");
    }

    #[test]
    fn eine_sonderrolle_pro_konto() {
        let f = |path: &str, role| Folder { account_id: "a".into(), path: path.into(), name: path.into(), role, unread: 0, total: 0, delimiter: Some("/".into()) };
        let mut v = vec![f("Archiv", FolderRole::Archive), f("Archive", FolderRole::Archive), f("Sent", FolderRole::Sent), f("Gesendet", FolderRole::Sent)];
        unique_roles(&mut v, &[false, true, false, false]);
        let roles: Vec<_> = v.iter().map(|x| x.role).collect();
        assert_eq!(roles, [FolderRole::Other, FolderRole::Archive, FolderRole::Sent, FolderRole::Other]);
    }

    #[test]
    fn utf7_folder_names() {
        assert_eq!(decode_utf7_imap("Entw&APw-rfe"), "Entwürfe");
        assert_eq!(decode_utf7_imap("Gel&APY-schte Elemente"), "Gelöschte Elemente");
        assert_eq!(decode_utf7_imap("A&-B"), "A&B");
        assert_eq!(decode_utf7_imap("INBOX"), "INBOX");
        for name in ["Entwürfe", "Gelöschte Elemente", "A&B", "Kunde Ä/Ü", "日本語", "Emoji 📬", "INBOX"] {
            assert_eq!(decode_utf7_imap(&encode_utf7_imap(name)), name);
        }
        assert_eq!(encode_utf7_imap("Entwürfe"), "Entw&APw-rfe");
        assert_eq!(encode_utf7_imap("A&B"), "A&-B");
    }

    #[test]
    fn roles_from_names() {
        assert_eq!(folder_role("INBOX.Sent", &[]), FolderRole::Sent);
        assert_eq!(folder_role("Gelöschte Elemente", &[]), FolderRole::Trash);
        assert_eq!(folder_role("Projekte", &[]), FolderRole::Other);
        assert_eq!(folder_role("X", &[NameAttribute::Junk]), FolderRole::Junk);
    }
}
