//! MIME-Auswertung mit `mail-parser`, gemeinsam für IMAP und POP3.

use crate::{Address, Message, MessageSummary};
use chrono::{DateTime, Utc};
use mail_parser::{HeaderValue, MessageParser, MimeHeaders, PartType};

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
}

/// Kopfdaten für die Mailliste (Absender, Betreff, Datum, Anhang-Vermutung).
#[derive(Debug, Clone)]
pub struct ParsedHeader {
    pub from: Address,
    pub subject: String,
    pub date: Option<DateTime<Utc>>,
    pub has_attachments: bool,
}

fn addresses(value: &HeaderValue<'_>) -> Vec<Address> {
    let Some(list) = value.as_address() else { return Vec::new() };
    list.iter()
        .filter_map(|a| {
            Some(Address {
                name: a.name().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()),
                email: a.address()?.trim().to_string(),
            })
        })
        .collect()
}

pub fn parse_header(raw: &[u8]) -> Option<ParsedHeader> {
    let msg = MessageParser::default().parse_headers(raw)?;
    let from = msg
        .header("From")
        .map(addresses)
        .and_then(|mut v| (!v.is_empty()).then(|| v.remove(0)))
        .unwrap_or(Address { name: None, email: String::new() });
    let date = msg.date().and_then(|d| DateTime::<Utc>::from_timestamp(d.to_timestamp(), 0));
    let has_attachments = msg
        .content_type()
        .map(|ct| ct.ctype().eq_ignore_ascii_case("multipart") && ct.subtype().is_some_and(|s| s.eq_ignore_ascii_case("mixed")))
        .unwrap_or(false);
    Some(ParsedHeader {
        from,
        subject: msg.subject().unwrap_or("").trim().to_string(),
        date,
        has_attachments,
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
        .html_part(0)
        .filter(|p| matches!(p.body, PartType::Html(_)))
        .and_then(|p| p.text_contents())
        .map(str::to_string);
    Some(ParsedBody {
        to: msg.header("To").map(addresses).unwrap_or_default(),
        cc: msg.header("Cc").map(addresses).unwrap_or_default(),
        reply_to: msg.header("Reply-To").map(addresses).unwrap_or_default(),
        message_id: msg.message_id().map(str::to_string),
        references: match msg.references() {
            HeaderValue::Text(t) => vec![t.to_string()],
            HeaderValue::TextList(l) => l.iter().map(|t| t.to_string()).collect(),
            _ => Vec::new(),
        },
        preview: text_body.as_deref().map(|t| preview_of(t, 160)).unwrap_or_default(),
        has_attachments: msg.attachment_count() > 0,
        text_body,
        html_body,
    })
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
