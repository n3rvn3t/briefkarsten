//! Demo-Daten, bis IMAP/POP3 angebunden sind.

use chrono::{Duration, Utc};
use mail_core::{Address, Folder, FolderRole, Message, MessageSummary};

const ACCOUNT: &str = "demo";

pub fn folders() -> Vec<Folder> {
    let f = |path: &str, name: &str, role, unread, total| Folder {
        account_id: ACCOUNT.into(), path: path.into(), name: name.into(), role, unread, total,
    };
    vec![
        f("INBOX", "Posteingang", FolderRole::Inbox, 3, 6),
        f("Drafts", "Entwürfe", FolderRole::Drafts, 0, 1),
        f("Sent", "Gesendete Elemente", FolderRole::Sent, 0, 12),
        f("Archive", "Archiv", FolderRole::Archive, 0, 240),
        f("Junk", "Junk-E-Mail", FolderRole::Junk, 0, 4),
        f("Trash", "Gelöschte Elemente", FolderRole::Trash, 0, 9),
    ]
}

fn raw() -> Vec<(&'static str, Option<&'static str>, &'static str, &'static str, &'static str, i64, bool, bool)> {
    // (id, Name, Adresse, Betreff, Text, Minuten alt, gelesen, Anhang)
    vec![
        ("1", Some("GitHub"), "noreply@github.com", "[mailwerk] Neuer Pull Request #12",
         "Ein neuer Pull Request wurde geöffnet: IMAP IDLE-Unterstützung.\n\nBitte prüfen.", 12, false, false),
        ("2", Some("Anna Müller"), "anna.mueller@gmail.com", "Treffen am Donnerstag",
         "Hallo Tobi,\n\npasst dir Donnerstag um 14 Uhr?\n\nViele Grüße\nAnna", 95, false, false),
        ("3", Some("DHL Paket"), "noreply@dhl.de", "Ihr Paket kommt heute",
         "Ihre Sendung wird heute zwischen 10 und 14 Uhr zugestellt.", 240, false, false),
        ("4", Some("Microsoft-Konto"), "account-security-noreply@accountprotection.microsoft.com",
         "Neue App mit Ihrem Konto verbunden", "Mailwerk hat Zugriff auf IMAP und SMTP erhalten.", 60 * 26, true, false),
        ("5", Some("Rechnungsstelle"), "rechnung@hetzner.com", "Ihre Rechnung November 2026",
         "Im Anhang finden Sie Ihre Rechnung als PDF.", 60 * 50, true, true),
        ("6", None, "max.mustermann@web.de", "Fotos vom Wochenende",
         "Hier die Fotos, wie versprochen!", 60 * 24 * 6, true, true),
    ]
}

pub fn messages(folder: &str) -> Vec<MessageSummary> {
    if folder != "INBOX" {
        return Vec::new();
    }
    raw().into_iter().map(|(id, name, email, subject, body, mins, seen, att)| MessageSummary {
        id: id.into(),
        account_id: ACCOUNT.into(),
        folder: folder.into(),
        from: Address { name: name.map(Into::into), email: email.into() },
        subject: subject.into(),
        preview: body.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(120).collect(),
        date: Utc::now() - Duration::minutes(mins),
        seen,
        flagged: id == "3",
        has_attachments: att,
    }).collect()
}

pub fn message(folder: &str, id: &str) -> Option<Message> {
    let summary = messages(folder).into_iter().find(|m| m.id == id)?;
    let body = raw().into_iter().find(|r| r.0 == id)?.4;
    Some(Message {
        summary,
        to: vec![Address { name: Some("Tobi".into()), email: "tobi@example.org".into() }],
        cc: vec![],
        text_body: Some(body.into()),
        html_body: None,
    })
}
