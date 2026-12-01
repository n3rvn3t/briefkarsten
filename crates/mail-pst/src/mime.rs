//! Baut aus den Teilen einer Outlook-Nachricht eine RFC-822-Mail.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Addr {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Default)]
pub struct Attachment {
    pub name: String,
    pub mime: String,
    pub data: Vec<u8>,
    /// Für eingebettete Bilder (`cid:` im HTML).
    pub content_id: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MailParts {
    /// Originale Kopfzeilen aus dem Transport (PR_TRANSPORT_MESSAGE_HEADERS), falls vorhanden.
    pub transport_headers: Option<String>,
    pub subject: String,
    pub from: Option<Addr>,
    pub to: Vec<Addr>,
    pub cc: Vec<Addr>,
    pub bcc: Vec<Addr>,
    pub date: Option<DateTime<Utc>>,
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub text: Option<String>,
    pub html: Option<String>,
    pub attachments: Vec<Attachment>,
    /// Angehängte Mails (bereits als RFC 822), mit Dateinamen.
    pub messages: Vec<(String, Vec<u8>)>,
}

/// Kopfzeilen, die wir selbst neu schreiben, weil sich der Aufbau des Inhalts ändert.
fn replaced_header(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("content-") || n == "mime-version"
}

/// Zerlegt Kopfzeilen in (Name, ganze Zeile inklusive Folgezeilen).
fn split_headers(raw: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in raw.lines() {
        if line.is_empty() {
            break;
        }
        if line.starts_with([' ', '\t']) {
            if let Some((_, l)) = out.last_mut() {
                l.push_str("\r\n");
                l.push_str(line);
            }
            continue;
        }
        let Some((name, _)) = line.split_once(':') else { continue };
        if name.is_empty() || name.contains(' ') {
            continue;
        }
        out.push((name.to_string(), line.to_string()));
    }
    out
}

/// RFC 2047: Nicht-ASCII-Text als `=?utf-8?B?…?=`, in Stücken unter 76 Zeichen.
pub fn encode_word(s: &str) -> String {
    if s.is_ascii() && !s.contains("=?") && !s.chars().any(|c| c.is_control()) {
        return s.to_string();
    }
    let mut words = Vec::new();
    let mut chunk = String::new();
    for c in s.chars() {
        let c = if c.is_control() { ' ' } else { c };
        if chunk.len() + c.len_utf8() > 45 {
            words.push(std::mem::take(&mut chunk));
        }
        chunk.push(c);
    }
    if !chunk.is_empty() {
        words.push(chunk);
    }
    words.iter().map(|w| format!("=?utf-8?B?{}?=", STANDARD.encode(w))).collect::<Vec<_>>().join("\r\n ")
}

/// Steuerzeichen raus, damit kein Wert eine neue Kopfzeile beginnen kann.
fn one_line(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}

fn format_addr(a: &Addr) -> String {
    let email = one_line(&a.email).replace(['<', '>', ' ', ',', '"'], "");
    let name = one_line(&a.name);
    let (email, name) = (email.as_str(), name.as_str());
    if name.is_empty() || name == email {
        return format!("<{email}>");
    }
    if name.is_ascii() {
        let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\" <{email}>")
    } else {
        format!("{} <{email}>", encode_word(name))
    }
}

fn addr_list(list: &[Addr]) -> String {
    list.iter().filter(|a| !a.email.trim().is_empty()).map(format_addr).collect::<Vec<_>>().join(",\r\n ")
}

fn base64_lines(data: &[u8]) -> String {
    let enc = STANDARD.encode(data);
    let mut out = String::with_capacity(enc.len() + enc.len() / 38 + 2);
    for chunk in enc.as_bytes().chunks(76) {
        out.push_str(std::str::from_utf8(chunk).unwrap_or(""));
        out.push_str("\r\n");
    }
    out
}

/// Ein Teil: Kopfzeilen (ohne Leerzeile) und Inhalt.
struct Part {
    headers: String,
    body: String,
}

fn text_part(subtype: &str, text: &str) -> Part {
    let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    Part {
        headers: format!("Content-Type: text/{subtype}; charset=utf-8\r\nContent-Transfer-Encoding: base64"),
        body: base64_lines(text.as_bytes()),
    }
}

fn param(name: &str, value: &str) -> String {
    let v: String = value.chars().map(|c| if c.is_control() || c == '"' || c == '\\' { '_' } else { c }).collect();
    if v.is_ascii() {
        format!("{name}=\"{v}\"")
    } else {
        // RFC 2231 für die Programme, die es können; RFC 2047 für die übrigen.
        let pct: String = v
            .bytes()
            .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
            .collect();
        format!("{name}*=utf-8''{pct}")
    }
}

fn clean_mime(m: &str) -> String {
    let m = m.trim();
    let ok = m.split_once('/').is_some_and(|(a, b)| {
        !a.is_empty() && !b.is_empty() && m.chars().all(|c| c.is_ascii_alphanumeric() || "/.+-_".contains(c))
    });
    if ok {
        m.to_ascii_lowercase()
    } else {
        "application/octet-stream".into()
    }
}

fn attachment_part(a: &Attachment, inline: bool) -> Part {
    let mime = clean_mime(&a.mime);
    let name = if a.name.trim().is_empty() { "Anhang".to_string() } else { a.name.trim().to_string() };
    let mut headers = format!(
        "Content-Type: {mime}; {}\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: {}; {}",
        param("name", &name),
        if inline { "inline" } else { "attachment" },
        param("filename", &name)
    );
    if let Some(cid) = a.content_id.as_deref().filter(|_| inline) {
        let cid = one_line(cid);
        let cid = cid.trim_start_matches('<').trim_end_matches('>');
        headers.push_str(&format!("\r\nContent-ID: <{cid}>"));
    }
    Part { headers, body: base64_lines(&a.data) }
}

fn message_part(name: &str, raw: &[u8]) -> Part {
    // Als Anhang mit base64, damit lange Zeilen und 8-Bit-Inhalt sicher durchkommen.
    Part {
        headers: format!(
            "Content-Type: message/rfc822\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; {}",
            param("filename", name)
        ),
        body: base64_lines(raw),
    }
}

struct Boundaries(u32, u64);

impl Boundaries {
    fn next(&mut self) -> String {
        self.0 += 1;
        // „=_“ kommt in base64 nie vor, daher kann die Grenze nicht im Inhalt stehen.
        format!("=_bk{:x}_{}", self.1, self.0)
    }
}

fn multipart(subtype: &str, parts: Vec<Part>, b: &mut Boundaries) -> Part {
    if parts.len() == 1 && subtype != "mixed" {
        return parts.into_iter().next().unwrap();
    }
    let boundary = b.next();
    let mut body = String::new();
    for p in parts {
        body.push_str(&format!("--{boundary}\r\n{}\r\n\r\n{}", p.headers, p.body));
        if !body.ends_with("\r\n") {
            body.push_str("\r\n");
        }
    }
    body.push_str(&format!("--{boundary}--\r\n"));
    Part { headers: format!("Content-Type: multipart/{subtype}; boundary=\"{boundary}\""), body }
}

fn seed(p: &MailParts) -> u64 {
    // Ein fester Wert je Mail genügt; die Grenze muss nur im eigenen Inhalt eindeutig sein.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in p.subject.bytes().chain(p.message_id.as_deref().unwrap_or("").bytes()) {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

pub fn build(p: &MailParts) -> Vec<u8> {
    let mut b = Boundaries(0, seed(p));

    // Inhalt: Text und/oder HTML, eingebettete Bilder zum HTML, Rest als Anhang.
    let html_refs = |a: &Attachment| {
        let html = p.html.as_deref().unwrap_or("");
        a.content_id.as_deref().is_some_and(|c| {
            let c = c.trim().trim_start_matches('<').trim_end_matches('>');
            !c.is_empty() && html.contains(&format!("cid:{c}"))
        })
    };
    let (inline, files): (Vec<&Attachment>, Vec<&Attachment>) = p.attachments.iter().partition(|a| html_refs(a));

    let mut alternatives = Vec::new();
    let text = p.text.as_deref().filter(|t| !t.trim().is_empty());
    let html = p.html.as_deref().filter(|t| !t.trim().is_empty());
    if let Some(t) = text {
        alternatives.push(text_part("plain", t));
    }
    if let Some(h) = html {
        let mut related = vec![text_part("html", h)];
        related.extend(inline.iter().map(|a| attachment_part(a, true)));
        alternatives.push(multipart("related", related, &mut b));
    }
    if alternatives.is_empty() {
        alternatives.push(text_part("plain", ""));
    }
    let body = multipart("alternative", alternatives, &mut b);

    let mut extra: Vec<Part> = files.iter().map(|a| attachment_part(a, false)).collect();
    if html.is_none() {
        // Ohne HTML werden auch „eingebettete“ Bilder normale Anhänge.
        extra.extend(inline.iter().map(|a| attachment_part(a, false)));
    }
    extra.extend(p.messages.iter().map(|(n, raw)| message_part(n, raw)));
    let content = if extra.is_empty() {
        body
    } else {
        let mut parts = vec![body];
        parts.extend(extra);
        multipart("mixed", parts, &mut b)
    };

    // Kopf: originale Transportzeilen, fehlende aus den Eigenschaften ergänzt.
    let original = p.transport_headers.as_deref().map(split_headers).unwrap_or_default();
    let has = |n: &str| original.iter().any(|(h, _)| h.eq_ignore_ascii_case(n));
    let mut head = String::new();
    for (name, line) in &original {
        if !replaced_header(name) {
            head.push_str(line);
            head.push_str("\r\n");
        }
    }
    let mut add = |name: &str, value: String| {
        if !has(name) && !value.trim().is_empty() {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
    };
    add("From", p.from.as_ref().map(format_addr).unwrap_or_default());
    add("To", addr_list(&p.to));
    add("Cc", addr_list(&p.cc));
    // Bcc nur, wenn es keine Transportkopfzeilen gibt (dann ist es eine eigene, gesendete Mail).
    if p.transport_headers.is_none() {
        add("Bcc", addr_list(&p.bcc));
    }
    add("Subject", encode_word(&p.subject));
    add("Date", p.date.map(|d| d.to_rfc2822()).unwrap_or_default());
    add("Message-ID", one_line(p.message_id.as_deref().unwrap_or("")));
    add("In-Reply-To", one_line(p.in_reply_to.as_deref().unwrap_or("")));
    add("References", one_line(p.references.as_deref().unwrap_or("")));
    head.push_str("MIME-Version: 1.0\r\n");
    head.push_str(&content.headers);
    head.push_str("\r\n\r\n");
    head.push_str(&content.body);
    head.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: &[u8]) -> mail_parser::Message<'_> {
        mail_parser::MessageParser::default().parse(raw).expect("lesbar")
    }

    fn addr(name: &str, email: &str) -> Addr {
        Addr { name: name.into(), email: email.into() }
    }

    #[test]
    fn simple_text_mail() {
        let p = MailParts {
            subject: "Grüße aus Köln".into(),
            from: Some(addr("Jörg Müller", "joerg@example.de")),
            to: vec![addr("Anna", "anna@example.de"), addr("", "bob@example.de")],
            date: DateTime::from_timestamp(1_700_000_000, 0),
            message_id: Some("<abc@example.de>".into()),
            text: Some("Hallo\nWelt ✓".into()),
            ..Default::default()
        };
        let raw = build(&p);
        let m = parse(&raw);
        assert_eq!(m.subject(), Some("Grüße aus Köln"));
        assert_eq!(m.from().unwrap().first().unwrap().name(), Some("Jörg Müller"));
        assert_eq!(m.to().unwrap().iter().count(), 2);
        assert_eq!(m.body_text(0).unwrap().trim_end(), "Hallo\r\nWelt ✓");
        assert_eq!(m.message_id(), Some("abc@example.de"));
        assert_eq!(m.date().unwrap().to_timestamp(), 1_700_000_000);
    }

    #[test]
    fn html_inline_image_and_attachments() {
        let p = MailParts {
            subject: "Bericht".into(),
            text: Some("Text".into()),
            html: Some("<p>Hi <img src=\"cid:bild1@x\"></p>".into()),
            attachments: vec![
                Attachment { name: "bild.png".into(), mime: "image/png".into(), data: vec![1, 2, 3], content_id: Some("bild1@x".into()) },
                Attachment { name: "Übersicht.pdf".into(), mime: "application/pdf".into(), data: b"%PDF".to_vec(), content_id: None },
            ],
            messages: vec![("weitergeleitet.eml".into(), b"Subject: alt\r\n\r\nInhalt\r\n".to_vec())],
            ..Default::default()
        };
        let raw = build(&p);
        let m = parse(&raw);
        assert!(m.body_html(0).unwrap().contains("cid:bild1@x"));
        assert_eq!(m.body_text(0).unwrap().trim_end(), "Text");
        let names: Vec<_> = m.attachments().filter_map(|a| mail_parser::MimeHeaders::attachment_name(a)).collect();
        assert!(names.contains(&"Übersicht.pdf"), "{names:?}");
        assert!(m.attachments().any(|a| a.message().is_some_and(|e| e.subject() == Some("alt"))));
        let s = String::from_utf8_lossy(&raw);
        assert!(s.contains("multipart/related") && s.contains("Content-ID: <bild1@x>"));
    }

    #[test]
    fn transport_headers_win_but_content_type_is_rewritten() {
        let p = MailParts {
            transport_headers: Some(
                "Received: from a by b\r\nSubject: Original\r\nFrom: x@y.de\r\nContent-Type: text/plain;\r\n\tcharset=iso-8859-1\r\nMIME-Version: 1.0\r\n\r\n"
                    .into(),
            ),
            subject: "Anders".into(),
            from: Some(addr("", "anders@y.de")),
            bcc: vec![addr("", "geheim@y.de")],
            html: Some("<b>x</b>".into()),
            ..Default::default()
        };
        let raw = build(&p);
        let s = String::from_utf8_lossy(&raw);
        assert!(s.starts_with("Received: from a by b\r\n"));
        assert!(!s.contains("Anders") && !s.contains("anders@") && !s.contains("geheim@"));
        assert!(!s.contains("iso-8859-1"));
        assert_eq!(s.matches("MIME-Version").count(), 1);
        assert_eq!(parse(&raw).body_html(0).unwrap(), "<b>x</b>");
    }

    #[test]
    fn hostile_values_stay_in_their_header() {
        let p = MailParts {
            subject: "a\r\nBcc: boese@x.de".into(),
            from: Some(addr("n\r\nX: y", "a@b.de\r\nX: y")),
            message_id: Some("<m@x>\r\nX: y".into()),
            attachments: vec![Attachment { name: "a\"\r\nX: y".into(), mime: "text/html\r\nX: y".into(), data: vec![], content_id: None }],
            ..Default::default()
        };
        let s = String::from_utf8_lossy(&build(&p)).to_string();
        assert!(!s.contains("\r\nBcc:") && !s.contains("\r\nX: y"), "{s}");
        assert!(s.contains("application/octet-stream"));
    }
}
