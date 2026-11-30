//! IMAP-Backend (geplant: async-imap + tokio-rustls, IDLE, XOAUTH2).
//!
//! Stand: Grundgerüst. Die Protokollanbindung folgt laut ARCHITECTURE.md.

use async_trait::async_trait;
use mail_core::*;

pub struct ImapBackend {
    pub account: Account,
}

impl ImapBackend {
    pub fn new(account: Account) -> Self {
        Self { account }
    }
}

#[async_trait]
impl MailBackend for ImapBackend {
    async fn connect(&mut self) -> Result<()> {
        Err(MailError::NotImplemented("IMAP connect"))
    }
    async fn list_folders(&mut self) -> Result<Vec<Folder>> {
        Err(MailError::NotImplemented("IMAP LIST"))
    }
    async fn fetch_summaries(&mut self, _folder: &str, _since_uid: Option<u32>) -> Result<Vec<MessageSummary>> {
        Err(MailError::NotImplemented("IMAP FETCH"))
    }
    async fn fetch_raw(&mut self, _folder: &str, _id: &str) -> Result<Vec<u8>> {
        Err(MailError::NotImplemented("IMAP FETCH BODY[]"))
    }
    async fn set_seen(&mut self, _folder: &str, _id: &str, _seen: bool) -> Result<()> {
        Err(MailError::NotImplemented("IMAP STORE"))
    }
}
