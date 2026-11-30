//! Lokaler Cache in SQLite. Hält Ordner und Nachrichten-Kopfdaten, damit die
//! Oberfläche sofort und offline startet; Volltextsuche per FTS5.

use chrono::{DateTime, Utc};
use mail_core::{Address, MessageSummary};
use rusqlite::{params, Connection};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Datenbankfehler: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, StoreError>;

const SCHEMA: &str = r#"
PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS messages (
    account_id   TEXT NOT NULL,
    folder       TEXT NOT NULL,
    id           TEXT NOT NULL,
    from_name    TEXT,
    from_email   TEXT NOT NULL,
    subject      TEXT NOT NULL,
    preview      TEXT NOT NULL,
    date         INTEGER NOT NULL,
    seen         INTEGER NOT NULL DEFAULT 0,
    flagged      INTEGER NOT NULL DEFAULT 0,
    attachments  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, folder, id)
);
CREATE INDEX IF NOT EXISTS messages_by_date ON messages(account_id, folder, date DESC);
CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(subject, preview, from_name, from_email);
"#;

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    pub fn upsert(&mut self, items: &[MessageSummary]) -> Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO messages VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
                 ON CONFLICT(account_id, folder, id) DO UPDATE SET seen=excluded.seen, flagged=excluded.flagged",
            )?;
            for m in items {
                stmt.execute(params![
                    m.account_id, m.folder, m.id, m.from.name, m.from.email, m.subject, m.preview,
                    m.date.timestamp(), m.seen, m.flagged, m.has_attachments
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list(&self, account_id: &str, folder: &str, limit: u32, offset: u32) -> Result<Vec<MessageSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT account_id, folder, id, from_name, from_email, subject, preview, date, seen, flagged, attachments
             FROM messages WHERE account_id=?1 AND folder=?2 ORDER BY date DESC LIMIT ?3 OFFSET ?4",
        )?;
        let rows = stmt.query_map(params![account_id, folder, limit, offset], |r| {
            Ok(MessageSummary {
                account_id: r.get(0)?,
                folder: r.get(1)?,
                id: r.get(2)?,
                from: Address { name: r.get(3)?, email: r.get(4)? },
                subject: r.get(5)?,
                preview: r.get(6)?,
                date: DateTime::<Utc>::from_timestamp(r.get(7)?, 0).unwrap_or_default(),
                seen: r.get(8)?,
                flagged: r.get(9)?,
                has_attachments: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(id: &str, ts: i64, seen: bool) -> MessageSummary {
        MessageSummary {
            id: id.into(),
            account_id: "a".into(),
            folder: "INBOX".into(),
            from: Address { name: Some("X".into()), email: "x@y.de".into() },
            subject: format!("Betreff {id}"),
            preview: String::new(),
            date: DateTime::<Utc>::from_timestamp(ts, 0).unwrap(),
            seen,
            flagged: false,
            has_attachments: false,
        }
    }

    #[test]
    fn upsert_and_list_sorted() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 100, false), msg("2", 200, false)]).unwrap();
        s.upsert(&[msg("1", 100, true)]).unwrap();
        let l = s.list("a", "INBOX", 50, 0).unwrap();
        assert_eq!(l.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["2", "1"]);
        assert!(l[1].seen);
    }
}
