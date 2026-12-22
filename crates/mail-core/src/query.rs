//! Suchanfragen mit Operatoren, wie man sie von Gmail und Outlook kennt:
//! `from:anna subject:"Rechnung März" has:attachment is:unread after:2024-01-01 Angebot`.
//!
//! Deutsche Schreibweisen gehen auch: `von:`, `an:`, `betreff:`, `hat:anhang`,
//! `ist:ungelesen`, `vor:`, `nach:`. Ein `-` vor einem Wort schließt es aus.

use crate::MessageSummary;
use chrono::NaiveDate;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Query {
    /// Freie Wörter (klein geschrieben): müssen irgendwo vorkommen.
    pub words: Vec<String>,
    /// Ausgeschlossene Wörter (`-wort`).
    pub not_words: Vec<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub subject: Vec<String>,
    pub has_attachment: Option<bool>,
    pub unread: Option<bool>,
    pub flagged: Option<bool>,
    /// Nur Mails vor diesem Tag (ausschließlich).
    pub before: Option<NaiveDate>,
    /// Nur Mails ab diesem Tag (einschließlich).
    pub after: Option<NaiveDate>,
}

/// Teilt an Leerzeichen, hält aber `"…"` zusammen (auch nach `from:`).
fn tokens(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in input.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `2024-03-31`, `31.03.2024`, `2024/03/31` oder `31.3.24`.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    // Zweistellige Jahre (chrono: 00–68 → 20xx, 69–99 → 19xx).
    let short_year = s.contains('.') && s.rsplit('.').next().is_some_and(|y| y.len() == 2);
    let formats: &[&str] = if short_year { &["%d.%m.%y"] } else { &["%Y-%m-%d", "%Y/%m/%d", "%d.%m.%Y"] };
    formats.iter().find_map(|f| NaiveDate::parse_from_str(s, f).ok())
}

impl Query {
    pub fn parse(input: &str) -> Self {
        let mut q = Query::default();
        for t in tokens(input) {
            let (key, value) = match t.split_once(':') {
                Some((k, v)) if !k.is_empty() && !v.is_empty() => (k.to_lowercase(), v.to_string()),
                _ => (String::new(), t.clone()),
            };
            let v = value.to_lowercase();
            match key.as_str() {
                "from" | "von" => q.from.push(v),
                "to" | "an" => q.to.push(v),
                "subject" | "betreff" => q.subject.push(v),
                "has" | "hat" if matches!(v.as_str(), "attachment" | "anhang" | "attachments" | "anhänge") => {
                    q.has_attachment = Some(true)
                }
                "is" | "ist" => match v.as_str() {
                    "unread" | "ungelesen" | "neu" => q.unread = Some(true),
                    "read" | "gelesen" => q.unread = Some(false),
                    "flagged" | "starred" | "markiert" | "gekennzeichnet" => q.flagged = Some(true),
                    _ => q.words.push(t.to_lowercase()),
                },
                "before" | "vor" | "bis" => match parse_date(&value) {
                    Some(d) => q.before = Some(d),
                    None => q.words.push(t.to_lowercase()),
                },
                "after" | "nach" | "ab" | "seit" => match parse_date(&value) {
                    Some(d) => q.after = Some(d),
                    None => q.words.push(t.to_lowercase()),
                },
                _ => match t.strip_prefix('-') {
                    Some(w) if !w.is_empty() => q.not_words.push(w.to_lowercase()),
                    _ => q.words.push(t.to_lowercase()),
                },
            }
        }
        q
    }

    pub fn is_empty(&self) -> bool {
        *self == Query::default()
    }

    /// Prüft eine Kopfzeile aus dem lokalen Speicher.
    pub fn matches(&self, m: &MessageSummary) -> bool {
        self.matches_with(m, |_| false)
    }

    /// Wie [`Query::matches`]; `in_text` sagt, ob ein freies Wort im Mailtext vorkommt.
    pub fn matches_with(&self, m: &MessageSummary, in_text: impl Fn(&str) -> bool) -> bool {
        let from = format!("{} {}", m.from.name.as_deref().unwrap_or(""), m.from.email).to_lowercase();
        let to = m.to.iter().map(|a| format!("{} {}", a.name.as_deref().unwrap_or(""), a.email)).collect::<Vec<_>>().join(" ").to_lowercase();
        let subject = m.subject.to_lowercase();
        let all = format!("{subject} {from} {to} {}", m.preview.to_lowercase());
        let date = m.date.date_naive();
        self.words.iter().all(|w| all.contains(w.as_str()) || in_text(w))
            && !self.not_words.iter().any(|w| all.contains(w.as_str()) || in_text(w))
            && self.from.iter().all(|w| from.contains(w.as_str()))
            && self.to.iter().all(|w| to.contains(w.as_str()))
            && self.subject.iter().all(|w| subject.contains(w.as_str()))
            && self.has_attachment.is_none_or(|h| m.has_attachments == h)
            && self.unread.is_none_or(|u| m.seen != u)
            && self.flagged.is_none_or(|f| m.flagged == f)
            && self.before.is_none_or(|d| date < d)
            && self.after.is_none_or(|d| date >= d)
    }

    /// IMAP-Suchbefehl (RFC 3501). `has:attachment` kennt IMAP nicht; das prüft
    /// der Aufrufer danach an den Kopfdaten.
    pub fn to_imap(&self) -> String {
        let mut parts = Vec::new();
        let mut utf8 = false;
        let mut q = |s: &str| {
            utf8 |= !s.is_ascii();
            quote(s)
        };
        for w in &self.from {
            parts.push(format!("FROM {}", q(w)));
        }
        for w in &self.to {
            parts.push(format!("TO {}", q(w)));
        }
        for w in &self.subject {
            parts.push(format!("SUBJECT {}", q(w)));
        }
        for w in &self.words {
            parts.push(format!("TEXT {}", q(w)));
        }
        for w in &self.not_words {
            parts.push(format!("NOT TEXT {}", q(w)));
        }
        match self.unread {
            Some(true) => parts.push("UNSEEN".into()),
            Some(false) => parts.push("SEEN".into()),
            None => {}
        }
        match self.flagged {
            Some(true) => parts.push("FLAGGED".into()),
            Some(false) => parts.push("UNFLAGGED".into()),
            None => {}
        }
        if let Some(d) = self.before {
            parts.push(format!("BEFORE {}", d.format("%-d-%b-%Y")));
        }
        if let Some(d) = self.after {
            parts.push(format!("SINCE {}", d.format("%-d-%b-%Y")));
        }
        if parts.is_empty() {
            parts.push("ALL".into());
        }
        let cmd = parts.join(" ");
        if utf8 { format!("CHARSET UTF-8 {cmd}") } else { cmd }
    }

    /// Dieselbe Anfrage in Gmails Suchsprache (für `X-GM-RAW`).
    pub fn to_gmail(&self) -> String {
        let g = |s: &str| if s.contains(char::is_whitespace) { format!("\"{s}\"") } else { s.to_string() };
        let mut parts: Vec<String> = Vec::new();
        parts.extend(self.from.iter().map(|w| format!("from:{}", g(w))));
        parts.extend(self.to.iter().map(|w| format!("to:{}", g(w))));
        parts.extend(self.subject.iter().map(|w| format!("subject:{}", g(w))));
        parts.extend(self.words.iter().map(|w| g(w)));
        parts.extend(self.not_words.iter().map(|w| format!("-{}", g(w))));
        if self.has_attachment == Some(true) {
            parts.push("has:attachment".into());
        }
        match self.unread {
            Some(true) => parts.push("is:unread".into()),
            Some(false) => parts.push("is:read".into()),
            None => {}
        }
        if self.flagged == Some(true) {
            parts.push("is:starred".into());
        }
        if let Some(d) = self.before {
            parts.push(format!("before:{}", d.format("%Y/%m/%d")));
        }
        if let Some(d) = self.after {
            parts.push(format!("after:{}", d.format("%Y/%m/%d")));
        }
        parts.join(" ").chars().filter(|c| !c.is_control()).collect()
    }
}

fn quote(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control()).collect();
    format!("\"{}\"", clean.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Address;
    use chrono::{TimeZone, Utc};

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn parses_operators_and_quotes() {
        let q = Query::parse(r#"from:anna subject:"Rechnung März" has:attachment is:unread after:2024-01-01 vor:31.03.2024 Angebot -spam"#);
        assert_eq!(q.from, ["anna"]);
        assert_eq!(q.subject, ["rechnung märz"]);
        assert_eq!(q.has_attachment, Some(true));
        assert_eq!(q.unread, Some(true));
        assert_eq!(q.after, Some(d("2024-01-01")));
        assert_eq!(q.before, Some(d("2024-03-31")));
        assert_eq!(q.words, ["angebot"]);
        assert_eq!(q.not_words, ["spam"]);
    }

    #[test]
    fn german_aliases_and_fallbacks() {
        let q = Query::parse("von:Tom an:anna betreff:urlaub hat:anhang ist:markiert ist:gelesen");
        assert_eq!((q.from[0].as_str(), q.to[0].as_str(), q.subject[0].as_str()), ("tom", "anna", "urlaub"));
        assert_eq!((q.has_attachment, q.flagged, q.unread), (Some(true), Some(true), Some(false)));
        // Unbekannte Operatoren und ungültige Daten bleiben einfache Wörter.
        let q = Query::parse("http://x.de foo:bar nach:gestern is:komisch -");
        assert_eq!(q.words, ["http://x.de", "foo:bar", "nach:gestern", "is:komisch", "-"]);
        assert_eq!(parse_date("1.2.24"), Some(d("2024-02-01")));
        assert_eq!(parse_date("1.2.99"), Some(d("1999-02-01")));
    }

    #[test]
    fn matches_summaries() {
        let m = MessageSummary {
            id: "1".into(),
            account_id: "a".into(),
            folder: "INBOX".into(),
            from: Address { name: Some("Anna Müller".into()), email: "anna@firma.de".into() },
            subject: "Rechnung März".into(),
            preview: "Im Anhang die Rechnung".into(),
            date: Utc.with_ymd_and_hms(2024, 3, 15, 10, 0, 0).unwrap(),
            seen: false,
            flagged: false,
            has_attachments: true,
            to: vec![Address { name: None, email: "tobi@example.de".into() }],
            keywords: vec![],
            importance: Default::default(),
            verified: None,
        };
        for yes in ["rechnung", "from:müller", "from:firma.de to:tobi", "has:attachment is:unread", "after:2024-03-15 before:2024-03-16", "-werbung"] {
            assert!(Query::parse(yes).matches(&m), "{yes}");
        }
        for no in ["from:tobi", "is:read", "is:flagged", "before:2024-03-15", "after:2024-03-16", "-anhang", "subject:anhang"] {
            assert!(!Query::parse(no).matches(&m), "{no}");
        }
    }

    #[test]
    fn imap_and_gmail_commands() {
        let q = Query::parse(r#"from:anna subject:"ä ö" is:unread after:2024-03-05 x -y"#);
        assert_eq!(q.to_imap(), r#"CHARSET UTF-8 FROM "anna" SUBJECT "ä ö" TEXT "x" NOT TEXT "y" UNSEEN SINCE 5-Mar-2024"#);
        assert_eq!(q.to_gmail(), r#"from:anna subject:"ä ö" x -y is:unread after:2024/03/05"#);
        assert_eq!(Query::parse("has:attachment").to_imap(), "ALL");
        assert_eq!(Query::parse("a\"\r\nb").to_imap(), r#"TEXT "ab""#);
    }
}
