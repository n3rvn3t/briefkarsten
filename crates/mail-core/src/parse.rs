//! MIME-Auswertung mit `mail-parser`, gemeinsam für IMAP und POP3.

use crate::{Address, Attachment, Importance, Message, MessageSummary};
use chrono::{DateTime, Utc};
use mail_parser::{AddressList, MessageParser, PartKind};

/// Inhalt einer vollständig geladenen Nachricht.
#[derive(Debug, Clone, Default)]
pub struct ParsedBody {
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub reply_to: Vec<Address>,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
    pub preview: String,
    pub has_attachments: bool,
    pub message_id: Option<String>,
    pub references: Vec<String>,
    pub attachments: Vec<Attachment>,
    pub invites: Vec<crate::CalEvent>,
    /// Köpfe „Authentication-Results“ in Reihenfolge der Mail (oberster zuerst).
    pub auth_results: Vec<String>,
    /// Abbestellen laut `List-Unsubscribe` (RFC 2369, Ein-Klick nach RFC 8058).
    pub unsubscribe: Option<Unsubscribe>,
}

/// Rohwert einer Kopfzeile, auf eine Zeile gebracht.
fn raw_header(msg: &mail_parser::Message<'_>, name: &str) -> Option<String> {
    msg.headers()
        .iter()
        .find(|h| h.raw_name().eq_ignore_ascii_case(name))
        .map(|h| String::from_utf8_lossy(h.raw_value()).split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Wege zum Abbestellen eines Newsletters.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Unsubscribe {
    /// HTTPS-Adresse zum Abbestellen.
    pub https: Option<String>,
    /// Adresse für eine Abbestell-Mail (ohne „mailto:“), mit Betreff aus der Angabe.
    pub mailto: Option<String>,
    pub mailto_subject: Option<String>,
    /// `List-Unsubscribe-Post: List-Unsubscribe=One-Click`: Abbestellen ohne Webseite möglich.
    pub one_click: bool,
}

/// `List-Unsubscribe` auswerten: Adressen in spitzen Klammern, durch Kommas getrennt.
pub fn unsubscribe_of(list: Option<&str>, post: Option<&str>) -> Option<Unsubscribe> {
    let list = list?;
    let mut u = Unsubscribe::default();
    for part in list.split(',') {
        let v = part.trim().trim_start_matches('<').trim_end_matches('>').trim();
        let lower = v.to_ascii_lowercase();
        if lower.starts_with("https://") && u.https.is_none() {
            u.https = Some(v.to_string());
        } else if lower.starts_with("mailto:") && u.mailto.is_none() {
            let rest = &v[7..];
            let (addr, query) = rest.split_once('?').unwrap_or((rest, ""));
            if addr.contains('@') && !addr.contains(char::is_whitespace) {
                u.mailto = Some(addr.to_string());
                u.mailto_subject = query
                    .split('&')
                    .find_map(|kv| kv.split_once('=').filter(|(k, _)| k.eq_ignore_ascii_case("subject")).map(|(_, v)| v.replace("%20", " ").replace('+', " ")));
            }
        }
    }
    u.one_click = u.https.is_some() && post.is_some_and(|p| p.replace(' ', "").eq_ignore_ascii_case("List-Unsubscribe=One-Click"));
    (u.https.is_some() || u.mailto.is_some()).then_some(u)
}

/// Kopfdaten für die Mailliste (Absender, Betreff, Datum, Anhang-Vermutung).
#[derive(Debug, Clone)]
pub struct ParsedHeader {
    pub from: Address,
    pub to: Vec<Address>,
    pub subject: String,
    pub date: Option<DateTime<Utc>>,
    pub has_attachments: bool,
    pub importance: Importance,
    /// Absender per DMARC bestätigt (oberster „Authentication-Results“, siehe `phishing::sender_verified`).
    pub verified: bool,
}

/// Wichtigkeit aus den Kopfzeilen: `Importance: high|low`, sonst `X-Priority: 1–5`
/// (1 und 2 hoch, 4 und 5 niedrig), sonst `Priority: urgent|non-urgent`.
pub fn importance_of(msg: &mail_parser::Message<'_>) -> Importance {
    let get = |name: &str| {
        msg.headers()
            .iter()
            .find(|h| h.raw_name().eq_ignore_ascii_case(name))
            .map(|h| String::from_utf8_lossy(h.raw_value()).trim().to_ascii_lowercase())
    };
    if let Some(v) = get("Importance") {
        if v.starts_with("high") { return Importance::High; }
        if v.starts_with("low") { return Importance::Low; }
    }
    if let Some(v) = get("X-Priority") {
        match v.chars().find(|c| !c.is_whitespace()) {
            Some('1' | '2') => return Importance::High,
            Some('4' | '5') => return Importance::Low,
            _ => {}
        }
    }
    match get("Priority").as_deref() {
        Some(v) if v.starts_with("urgent") => Importance::High,
        Some(v) if v.starts_with("non-urgent") => Importance::Low,
        _ => Importance::Normal,
    }
}

fn addresses(list: Option<AddressList<'_>>) -> Vec<Address> {
    let Some(list) = list else { return Vec::new() };
    list.mailboxes()
        .filter_map(|a| {
            Some(Address {
                name: a.name().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
                email: a.address()?.trim().to_string(),
            })
        })
        .collect()
}

/// Angaben eines gespeicherten Entwurfs, die beim Weiterbearbeiten gebraucht werden.
#[derive(Debug, Clone, Default)]
pub struct DraftInfo {
    /// Wert der Kopfzeile `X-Briefkarsten-Draft`, falls von Briefkarsten gespeichert.
    pub id: Option<String>,
    pub bcc: Vec<Address>,
}

pub fn draft_info(raw: &[u8]) -> DraftInfo {
    let Some(msg) = MessageParser::default().parse_headers(raw) else { return DraftInfo::default() };
    let id = msg
        .headers()
        .get("X-Briefkarsten-Draft")
        .and_then(|h| std::str::from_utf8(h.raw_value()).ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
    DraftInfo { id, bcc: addresses(msg.bcc()) }
}

/// `Message-ID` aus Kopfzeilen, ohne spitze Klammern.
pub fn message_id(raw: &[u8]) -> Option<String> {
    let msg = MessageParser::default().parse_headers(raw)?;
    msg.message_id().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Betreff aus rohen Kopfzeilen, ohne Betreff leer.
pub fn subject(raw: &[u8]) -> String {
    MessageParser::default().parse_headers(raw).and_then(|m| m.subject().map(|s| s.trim().to_string())).unwrap_or_default()
}

/// Gehören diese Kopfzeilen zu dem eigenen Entwurf `id`? Er steht in der Kopfzeile `header`
/// und am Anfang der Message-ID; nicht jeder Server behält eigene Kopfzeilen.
pub fn is_draft(raw: &[u8], header: &str, id: &str) -> bool {
    let Some(msg) = MessageParser::default().parse_headers(raw) else { return false };
    let by_header = msg
        .headers()
        .iter()
        .any(|h| h.raw_name().eq_ignore_ascii_case(header) && String::from_utf8_lossy(h.raw_value()).trim() == id);
    by_header || msg.message_id().is_some_and(|m| m.strip_prefix(id).is_some_and(|rest| rest.starts_with('.')))
}

/// Köpfe „Authentication-Results“ in Reihenfolge der Mail (oberster zuerst), auf eine Zeile gebracht.
fn auth_results(msg: &mail_parser::Message<'_>) -> Vec<String> {
    msg.headers()
        .iter()
        .filter(|h| h.raw_name().eq_ignore_ascii_case("Authentication-Results"))
        .map(|h| String::from_utf8_lossy(h.raw_value()).split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

/// So viele Empfänger merkt sich die Übersicht.
pub const MAX_SUMMARY_TO: usize = 5;

pub fn parse_header(raw: &[u8]) -> Option<ParsedHeader> {
    let msg = MessageParser::default().parse_headers(raw)?;
    let from = Some(addresses(msg.from()))
        .and_then(|mut v| (!v.is_empty()).then(|| v.remove(0)))
        .unwrap_or(Address { name: None, email: String::new() });
    let date = msg.date().and_then(|d| DateTime::<Utc>::from_timestamp(d.to_timestamp(), 0));
    let has_attachments = msg
        .content_type()
        .map(|ct| ct.ctype().eq_ignore_ascii_case("multipart") && ct.subtype().is_some_and(|s| s.eq_ignore_ascii_case("mixed")))
        .unwrap_or(false);
    let mut to = addresses(msg.to());
    to.truncate(MAX_SUMMARY_TO);
    let from_email = from.email.clone();
    Some(ParsedHeader {
        from,
        to,
        subject: msg.subject().unwrap_or("").trim().to_string(),
        date,
        has_attachments,
        importance: importance_of(&msg),
        verified: crate::phishing::sender_verified(&auth_results(&msg), &from_email),
    })
}

/// Erste sinnvolle Textzeilen, auf `max` Zeichen gekürzt, ohne Zitate.
pub fn preview_of(text: &str, max: usize) -> String {
    let joined = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('>'))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out: String = joined.chars().take(max).collect();
    if joined.chars().count() > max {
        out.push('…');
    }
    out
}

pub fn parse_body(raw: &[u8]) -> Option<ParsedBody> {
    let msg = MessageParser::default().parse(raw)?;
    let text_body = msg.body_text(0).map(|t| t.into_owned());
    // `html_part` liefert notfalls auch Textteile; nur echtes HTML übernehmen.
    let html_body = msg
        .html_body()
        .next()
        .filter(|p| matches!(p.kind(), PartKind::Html))
        .and_then(|p| p.text())
        .map(|t| t.into_owned());
    let has_attachments = msg.attachments().len() > 0;
    Some(ParsedBody {
        to: addresses(msg.to()),
        cc: addresses(msg.cc()),
        reply_to: addresses(msg.reply_to()),
        message_id: msg.message_id().map(str::to_string),
        references: msg.references().map(|l| l.iter().map(str::to_string).collect()).unwrap_or_default(),
        preview: text_body.as_deref().map(|t| preview_of(t, 160)).unwrap_or_default(),
        has_attachments,
        attachments: list_attachments(&msg),
        invites: invites(&msg),
        auth_results: auth_results(&msg),
        unsubscribe: unsubscribe_of(raw_header(&msg, "List-Unsubscribe").as_deref(), raw_header(&msg, "List-Unsubscribe-Post").as_deref()),
        text_body,
        html_body,
    })
}

/// Abbestell-Wege einer Rohnachricht (nur die Kopfzeilen werden gelesen).
pub fn unsubscribe(raw: &[u8]) -> Option<Unsubscribe> {
    let msg = MessageParser::default().parse_headers(raw)?;
    unsubscribe_of(raw_header(&msg, "List-Unsubscribe").as_deref(), raw_header(&msg, "List-Unsubscribe-Post").as_deref())
}

/// Vollständige Nachricht aus Kopfdaten und Rohinhalt zusammensetzen.
pub fn to_message(summary: MessageSummary, raw: &[u8]) -> Message {
    let body = parse_body(raw).unwrap_or_default();
    Message {
        summary,
        to: body.to,
        cc: body.cc,
        reply_to: body.reply_to,
        text_body: body.text_body,
        html_body: body.html_body,
        message_id: body.message_id,
        references: body.references,
        attachments: body.attachments,
        invites: body.invites,
        auth_results: body.auth_results,
    }
}

/// Termine aus allen Kalender-Teilen (text/calendar oder *.ics), ohne Doppelte.
fn invites(msg: &mail_parser::Message<'_>) -> Vec<crate::CalEvent> {
    let mut out: Vec<crate::CalEvent> = Vec::new();
    for p in msg.root().parts() {
        let is_cal = part_mime(&p) == "text/calendar"
            || p.attachment_name().is_some_and(|n| n.to_ascii_lowercase().ends_with(".ics"));
        if !is_cal {
            continue;
        }
        let text = String::from_utf8_lossy(&p.decoded()).into_owned();
        for ev in crate::ical::parse_events(&text) {
            if !out.iter().any(|o| (!o.uid.is_empty() && o.uid == ev.uid) || (o.start == ev.start && o.title == ev.title)) {
                out.push(ev);
            }
        }
    }
    out
}

fn part_name(p: &mail_parser::MessagePart<'_>, n: usize) -> String {
    p.attachment_name()
        .map(|s| s.trim().replace(|c: char| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'), "_"))
        .filter(|s| !s.is_empty() && s != "." && s != "..")
        .unwrap_or_else(|| format!("Anhang {}", n + 1))
}

fn part_mime(p: &mail_parser::MessagePart<'_>) -> String {
    p.content_type()
        .map(|ct| match ct.subtype() {
            Some(sub) => format!("{}/{}", ct.ctype(), sub),
            None => ct.ctype().to_string(),
        })
        .unwrap_or_else(|| "application/octet-stream".into())
        .to_ascii_lowercase()
}

fn list_attachments(msg: &mail_parser::Message<'_>) -> Vec<Attachment> {
    msg.attachments()
        .enumerate()
        .map(|(n, p)| {
            let inline = p.content_id().is_some()
                && !p.content_disposition().is_some_and(|d| d.ctype().eq_ignore_ascii_case("attachment"));
            Attachment { part: p.id(), name: part_name(&p, n), mime: part_mime(&p), size: p.decoded_len() as u64, inline }
        })
        .collect()
}

/// Inhalt eines Anhangs: Name, MIME-Typ, Bytes.
pub fn attachment_data(raw: &[u8], part: u32) -> Option<(String, String, Vec<u8>)> {
    let msg = MessageParser::default().parse(raw)?;
    let (n, p) = msg.attachments().enumerate().find(|(_, p)| p.id() == part)?;
    Some((part_name(&p, n), part_mime(&p), p.decoded().into_owned()))
}

/// Base64 aus der Oberfläche (Anhänge im Editor) dekodieren.
pub fn decode_base64(data: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.decode(data.trim()).ok()
}

/// Alle echten Anhänge (ohne eingebettete Bilder) zum erneuten Versenden, etwa wenn ein
/// Entwurf oder eine Mail aus dem Postausgang im Editor weiterbearbeitet wird.
pub fn attachment_files(raw: &[u8]) -> Vec<crate::OutgoingAttachment> {
    use base64::Engine as _;
    let Some(msg) = MessageParser::default().parse(raw) else { return Vec::new() };
    list_attachments(&msg)
        .into_iter()
        .filter(|a| !a.inline)
        .filter_map(|a| {
            let p = msg.part(a.part)?;
            let data = base64::engine::general_purpose::STANDARD.encode(p.decoded());
            Some(crate::OutgoingAttachment { name: a.name, mime: a.mime, data })
        })
        .collect()
}

/// Text einer Mail für die Volltextsuche: der Mailtext (aus HTML, wenn es keinen Klartext gibt)
/// und die Namen der Anhänge. Sehr lange Mails zählen bis zu einer Million Zeichen.
pub fn search_text(raw: &[u8]) -> String {
    let Some(msg) = MessageParser::default().parse(raw) else { return String::new() };
    let mut out: String = msg.body_text(0).map(|t| t.chars().take(1_000_000).collect()).unwrap_or_default();
    for a in list_attachments(&msg) {
        out.push('\n');
        out.push_str(&a.name);
    }
    out
}

/// Eingebettete Bilder (Content-ID ohne spitze Klammern → MIME-Typ, Bytes).
pub fn inline_images(raw: &[u8]) -> Vec<(String, String, Vec<u8>)> {
    let Some(msg) = MessageParser::default().parse(raw) else { return Vec::new() };
    msg.root()
        .parts()
        .filter_map(|p| {
            let cid = p.content_id()?.trim().trim_start_matches('<').trim_end_matches('>').to_string();
            let mime = part_mime(&p);
            mime.starts_with("image/").then(|| (cid, mime, p.decoded().into_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn eigener_entwurf_an_kopfzeile_oder_message_id() {
        let h = "X-Briefkarsten-Draft";
        assert!(is_draft(b"X-Briefkarsten-Draft: ab-1\r\n\r\n", h, "ab-1"));
        assert!(is_draft(b"Message-ID: <ab-1.99.ff@x.de>\r\n\r\n", h, "ab-1"));
        assert!(!is_draft(b"Message-ID: <ab-12.99.ff@x.de>\r\n\r\n", h, "ab-1"));
        assert!(!is_draft(b"X-Briefkarsten-Draft: ab-12\r\nMessage-ID: <1.2@x.de>\r\n\r\n", h, "ab-1"));
        assert_eq!(subject("Subject: =?utf-8?Q?Gr=C3=BC=C3=9Fe?=\r\n\r\n".as_bytes()), "Grüße");
        assert_eq!(subject(b"From: a@b.de\r\n\r\n"), "");
    }

    #[test]
    fn invite_from_calendar_part() {
        let raw = b"From: a@x.de\r\nTo: b@y.de\r\nSubject: Einladung\r\nMIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=\"B\"\r\n\r\n--B\r\nContent-Type: text/plain\r\n\r\nHallo\r\n--B\r\nContent-Type: text/calendar; method=REQUEST\r\n\r\nBEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nSUMMARY:Treffen\r\nDTSTART:20261204T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n--B--\r\n";
        let b = parse_body(raw).unwrap();
        assert_eq!(b.invites.len(), 1);
        assert_eq!(b.invites[0].title, "Treffen");
        assert_eq!(b.invites[0].end - b.invites[0].start, 3600);
    }

    use super::*;

    #[test]
    fn wichtigkeit_aus_kopfzeilen() {
        let imp = |h: &str| parse_header(format!("From: a@b.de\r\nSubject: x\r\n{h}\r\n\r\nText").as_bytes()).unwrap().importance;
        assert_eq!(imp("Importance: High"), Importance::High);
        assert_eq!(imp("Importance: low"), Importance::Low);
        assert_eq!(imp("X-Priority: 1 (Highest)"), Importance::High);
        assert_eq!(imp("X-Priority: 2"), Importance::High);
        assert_eq!(imp("X-Priority: 3 (Normal)"), Importance::Normal);
        assert_eq!(imp("X-Priority: 5"), Importance::Low);
        assert_eq!(imp("Priority: urgent"), Importance::High);
        assert_eq!(imp("Priority: non-urgent"), Importance::Low);
        assert_eq!(imp("X-Mailer: x"), Importance::Normal);
    }

    const MAIL: &[u8] = b"From: =?UTF-8?Q?Anna_M=C3=BCller?= <anna@firma.de>\r\n\
To: Tobi <tobi@example.org>, b@example.org\r\n\
Subject: Treffen\r\n\
Message-ID: <abc@firma.de>\r\n\
References: <r1@x> <r2@x>\r\n\
Date: Mon, 30 Nov 2026 10:00:00 +0100\r\n\
Content-Type: multipart/mixed; boundary=\"x\"\r\n\
\r\n\
--x\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
> altes Zitat\r\n\
Hallo Tobi,\r\n\
\r\n\
passt dir Donnerstag?\r\n\
--x\r\n\
Content-Type: application/pdf; name=\"a.pdf\"\r\n\
Content-Disposition: attachment; filename=\"a.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0=\r\n\
--x--\r\n";

    #[test]
    fn attachments_listed_and_loaded() {
        let b = parse_body(MAIL).unwrap();
        assert_eq!(b.attachments.len(), 1);
        let a = &b.attachments[0];
        assert_eq!((a.name.as_str(), a.mime.as_str(), a.inline), ("a.pdf", "application/pdf", false));
        let (name, _, data) = attachment_data(MAIL, a.part).unwrap();
        assert_eq!(name, "a.pdf");
        assert_eq!(data, b"%PDF-");
        assert!(attachment_data(MAIL, 0).is_none(), "Textteil ist kein Anhang");
    }

    #[test]
    fn attachment_files_for_editing() {
        let f = attachment_files(MAIL);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].name.as_str(), f[0].mime.as_str(), f[0].data.as_str()), ("a.pdf", "application/pdf", "JVBERi0="));
    }

    #[test]
    fn header_fields() {
        let h = parse_header(MAIL).unwrap();
        assert_eq!(h.from.name.as_deref(), Some("Anna Müller"));
        assert_eq!(h.from.email, "anna@firma.de");
        assert_eq!(h.subject, "Treffen");
        assert_eq!(h.date.unwrap().to_rfc3339(), "2026-11-30T09:00:00+00:00");
        assert!(h.has_attachments);
    }

    #[test]
    fn body_fields() {
        let b = parse_body(MAIL).unwrap();
        assert_eq!(b.to.len(), 2);
        assert_eq!(b.to[0].name.as_deref(), Some("Tobi"));
        assert_eq!(b.preview, "Hallo Tobi, passt dir Donnerstag?");
        assert!(b.has_attachments);
        assert!(b.html_body.is_none());
        assert_eq!(b.message_id.as_deref(), Some("abc@firma.de"));
        assert_eq!(b.references, ["r1@x", "r2@x"]);
    }
}

#[cfg(test)]
mod unsubscribe_tests {
    use super::*;

    #[test]
    fn list_unsubscribe() {
        let u = unsubscribe_of(Some("<mailto:abmelden@news.de?subject=Abmelden%20bitte>, <https://news.de/u?x=1>"), Some("List-Unsubscribe=One-Click")).unwrap();
        assert_eq!(u.https.as_deref(), Some("https://news.de/u?x=1"));
        assert_eq!(u.mailto.as_deref(), Some("abmelden@news.de"));
        assert_eq!(u.mailto_subject.as_deref(), Some("Abmelden bitte"));
        assert!(u.one_click);
        let u = unsubscribe_of(Some("<http://unsicher.de/u>, <mailto:a@b.de>"), None).unwrap();
        assert_eq!(u.https, None);
        assert!(!u.one_click);
        assert_eq!(unsubscribe_of(Some("<http://nur-http.de/>"), None), None);
        assert_eq!(unsubscribe_of(None, None), None);
    }

    #[test]
    fn unsubscribe_from_raw() {
        let raw = b"From: News <n@news.de>\r\nList-Unsubscribe: <https://news.de/u>,\r\n <mailto:u@news.de>\r\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\r\nSubject: Hallo\r\n\r\nText\r\n";
        let u = unsubscribe(raw).unwrap();
        assert_eq!(u.https.as_deref(), Some("https://news.de/u"));
        assert_eq!(u.mailto.as_deref(), Some("u@news.de"));
        assert!(u.one_click);
        assert_eq!(unsubscribe(b"From: a@b.de\r\n\r\nx"), None);
    }
}
