//! Regeln für neue Mails im Posteingang: „Wenn Absender enthält … dann in Ordner …“.
//! Sie laufen im Rust-Teil beim Abgleich, also auch bei geschlossenem Fenster.

use crate::query::Query;
use crate::MessageSummary;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// Absender enthält (Name oder Adresse), leer = egal.
    pub from: String,
    /// Empfänger enthält.
    pub to: String,
    /// Betreff enthält.
    pub subject: String,
    pub has_attachment: bool,
    /// Zielordner (Serverpfad); leer = nicht verschieben.
    pub move_to: String,
    pub mark_read: bool,
    pub flag: bool,
    /// Tag (IMAP-Schlüsselwort), leer = keiner.
    pub category: String,
    /// Danach keine weiteren Regeln prüfen.
    pub stop: bool,
}

/// Was mit einer Mail geschehen soll, zusammengefasst über alle passenden Regeln.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    pub move_to: Option<String>,
    pub mark_read: bool,
    pub flag: bool,
    pub categories: Vec<String>,
    /// Namen der Regeln, die gegriffen haben.
    pub rules: Vec<String>,
}

impl Outcome {
    pub fn is_empty(&self) -> bool {
        self.move_to.is_none() && !self.mark_read && !self.flag && self.categories.is_empty()
    }
}

impl Rule {
    /// Eine Regel ohne Bedingung greift nie (sonst würde alles verschoben).
    pub fn has_condition(&self) -> bool {
        !self.from.trim().is_empty() || !self.to.trim().is_empty() || !self.subject.trim().is_empty() || self.has_attachment
    }

    fn query(&self) -> Query {
        let field = |s: &str| if s.trim().is_empty() { vec![] } else { vec![s.trim().to_lowercase()] };
        Query {
            from: field(&self.from),
            to: field(&self.to),
            subject: field(&self.subject),
            has_attachment: self.has_attachment.then_some(true),
            ..Default::default()
        }
    }

    pub fn matches(&self, m: &MessageSummary) -> bool {
        self.enabled && self.has_condition() && self.query().matches(m)
    }
}

/// Wendet die Regeln der Reihe nach an. Die erste passende Regel mit Zielordner
/// bestimmt den Ordner; Markierungen sammeln sich.
pub fn evaluate(rules: &[Rule], m: &MessageSummary) -> Outcome {
    let mut out = Outcome::default();
    for r in rules.iter().filter(|r| r.matches(m)) {
        out.rules.push(if r.name.trim().is_empty() { "Regel".into() } else { r.name.clone() });
        if out.move_to.is_none() && !r.move_to.trim().is_empty() {
            out.move_to = Some(r.move_to.clone());
        }
        out.mark_read |= r.mark_read;
        out.flag |= r.flag;
        let c = r.category.trim();
        if !c.is_empty() && !out.categories.iter().any(|x| x == c) {
            out.categories.push(c.to_string());
        }
        if r.stop {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Address;
    use chrono::Utc;

    fn mail(from: &str, subject: &str, att: bool) -> MessageSummary {
        MessageSummary {
            id: "1".into(),
            account_id: "a".into(),
            folder: "INBOX".into(),
            from: Address { name: None, email: from.into() },
            subject: subject.into(),
            preview: String::new(),
            date: Utc::now(),
            seen: false,
            flagged: false,
            has_attachments: att,
            to: vec![],
            keywords: vec![],
            importance: Default::default(),
            verified: None,
        }
    }

    fn rule(name: &str) -> Rule {
        Rule { name: name.into(), enabled: true, ..Default::default() }
    }

    #[test]
    fn first_move_wins_flags_add_up() {
        let rules = [
            Rule { from: "Amazon".into(), move_to: "Shopping".into(), ..rule("Amazon") },
            Rule { subject: "rechnung".into(), move_to: "Rechnungen".into(), flag: true, ..rule("Rechnungen") },
            Rule { has_attachment: true, mark_read: true, ..rule("Anhänge") },
        ];
        let o = evaluate(&rules, &mail("versand@amazon.de", "Ihre Rechnung", true));
        assert_eq!(o.move_to.as_deref(), Some("Shopping"));
        assert!(o.flag && o.mark_read);
        assert_eq!(o.rules, ["Amazon", "Rechnungen", "Anhänge"]);
        assert!(evaluate(&rules, &mail("x@y.de", "Hallo", false)).is_empty());
    }

    #[test]
    fn stop_disabled_and_empty_rules() {
        let rules = [
            Rule { from: "x@y.de".into(), stop: true, mark_read: true, ..rule("Stopp") },
            Rule { from: "x@y.de".into(), move_to: "Nie".into(), ..rule("Danach") },
        ];
        let o = evaluate(&rules, &mail("x@y.de", "", false));
        assert_eq!((o.move_to, o.mark_read), (None, true));
        let off = Rule { from: "x".into(), move_to: "A".into(), enabled: false, ..Default::default() };
        let empty = Rule { move_to: "Alles".into(), ..rule("ohne Bedingung") };
        assert!(evaluate(&[off, empty], &mail("x@y.de", "", false)).is_empty());
    }

    #[test]
    fn json_with_missing_fields() {
        let r: Rule = serde_json::from_str(r#"{"id":"1","from":"a","enabled":true}"#).unwrap();
        assert_eq!((r.from.as_str(), r.enabled, r.move_to.as_str()), ("a", true, ""));
    }

    #[test]
    fn collects_categories() {
        let a = Rule { enabled: true, from: "firma".into(), category: "$label2".into(), ..Default::default() };
        let b = Rule { enabled: true, subject: "rechnung".into(), category: "rechnung".into(), ..Default::default() };
        let o = evaluate(&[a.clone(), b, a], &mail("x@firma.de", "Rechnung", false));
        assert_eq!(o.categories, ["$label2", "rechnung"]);
        assert!(!o.is_empty());
        assert!(o.move_to.is_none());
    }

}
