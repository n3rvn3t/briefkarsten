//! POP3-Backend (geplant: async-pop, UIDL-Abgleich, lokale Ordner).
//!
//! Stand: Grundgerüst. Die Protokollanbindung folgt laut ARCHITECTURE.md.

use async_trait::async_trait;
use mail_core::*;

pub struct Pop3Backend {
    pub account: Account,
}

impl Pop3Backend {
    pub fn new(account: Account) -> Self {
        Self { account }
    }
}
#[async_trait]
impl MailBackend for Pop3Backend {
    async fn connect(&mut self) -> Result<()> {
        Err(MailError::NotImplemented("POP3 connect"))
    }
    async fn list_folders(&mut self) -> Result<Vec<Folder>> {
        Err(MailError::NotImplemented("POP3 lokale Ordner"))
    }
    async fn fetch_summaries(&mut self, _folder: &str, _since_uid: Option<u32>) -> Result<Vec<MessageSummary>> {
        Err(MailError::NotImplemented("POP3 TOP"))
    }
    async fn fetch_raw(&mut self, _folder: &str, _id: &str) -> Result<Vec<u8>> {
        Err(MailError::NotImplemented("POP3 RETR"))
    }
    async fn set_seen(&mut self, _folder: &str, _id: &str, _seen: bool) -> Result<()> {
        Err(MailError::NotImplemented("POP3 lokaler Gelesen-Status"))
    }
}
