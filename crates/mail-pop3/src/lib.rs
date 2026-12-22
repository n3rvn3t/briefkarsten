//! POP3-Backend (geplant: async-pop, UIDL-Abgleich, lokale Ordner).
//!
//! Stand: Grundgerüst. Die Protokollanbindung folgt laut ARCHITECTURE.md.

use async_trait::async_trait;
use mail_core::*;

pub struct Pop3Backend {
    pub account: Account,
    pub credentials: Credentials,
}

impl Pop3Backend {
    pub fn new(account: Account, credentials: Credentials) -> Self {
        Self { account, credentials }
    }
}
#[async_trait]
impl MailBackend for Pop3Backend {
    fn set_credentials(&mut self, credentials: Credentials) {
        self.credentials = credentials;
    }
    async fn connect(&mut self) -> Result<()> {
        Err(MailError::NotImplemented("POP3 connect"))
    }
    async fn list_folders(&mut self) -> Result<Vec<Folder>> {
        Err(MailError::NotImplemented("POP3 lokale Ordner"))
    }
    async fn sync_folder(&mut self, _folder: &str, _known: Option<FolderSyncState>) -> Result<FolderSync> {
        Err(MailError::NotImplemented("POP3 UIDL/TOP"))
    }
    async fn fetch_raw(&mut self, _folder: &str, _id: &str) -> Result<Vec<u8>> {
        Err(MailError::NotImplemented("POP3 RETR"))
    }
    async fn set_seen(&mut self, _folder: &str, _id: &str, _seen: bool) -> Result<()> {
        Err(MailError::NotImplemented("POP3 lokaler Gelesen-Status"))
    }
    async fn set_flagged(&mut self, _folder: &str, _id: &str, _flagged: bool) -> Result<()> {
        Err(MailError::NotImplemented("POP3 lokale Kennzeichnung"))
    }
    async fn search(&mut self, _folder: &str, _query: &str, _limit: usize) -> Result<Vec<MessageSummary>> {
        Err(MailError::NotImplemented("POP3 Suche auf dem Server"))
    }
    async fn delete(&mut self, _folder: &str, _id: &str, _trash: Option<&str>) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Löschen"))
    }
    async fn move_message(&mut self, _folder: &str, _id: &str, _target: &str) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Verschieben"))
    }
    async fn copy_message(&mut self, _folder: &str, _id: &str, _target: &str) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Kopieren"))
    }
    async fn create_folder(&mut self, _path: &str) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Ordner"))
    }
    async fn rename_folder(&mut self, _from: &str, _to: &str) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Ordner"))
    }
    async fn delete_folder(&mut self, _path: &str) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Ordner"))
    }
    async fn fetch_older(
        &mut self,
        _folder: &str,
        _until: chrono::DateTime<chrono::Utc>,
        _known: &std::collections::HashSet<String>,
        _limit: usize,
    ) -> Result<Vec<MessageSummary>> {
        Ok(Vec::new())
    }
    async fn message_id(&mut self, _folder: &str, _id: &str) -> Result<Option<String>> {
        Ok(None)
    }
    async fn find_by_header(&mut self, _folder: &str, _header: &str, _value: &str) -> Result<Vec<String>> {
        Err(MailError::NotImplemented("POP3 Entwürfe"))
    }
    async fn store_draft(&mut self, _folder: &str, _raw: &[u8], _replace: &[String]) -> Result<Option<String>> {
        Err(MailError::NotImplemented("POP3 Entwürfe"))
    }
    async fn expunge(&mut self, _folder: &str, _ids: &[String]) -> Result<()> {
        Err(MailError::NotImplemented("POP3 Entwürfe"))
    }
    async fn append(&mut self, _folder: &str, _raw: &[u8], _seen: bool) -> Result<()> {
        Err(MailError::NotImplemented("POP3 lokale Ordner"))
    }
    async fn disconnect(&mut self) -> Result<()> {
        Ok(())
    }
}
