//! Gemeinsame Typen und Traits, die alle Protokoll-Crates und die App teilen.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub type AccountId = String;

/// Wie sich ein Konto am Server anmeldet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthMethod {
    /// Benutzername + Passwort (Passwort liegt im OS-Schlüsselbund).
    Password { username: String },
    /// Microsoft OAuth2 (SASL XOAUTH2), Tokens im Schlüsselbund.
    MicrosoftOAuth2 { username: String },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Security {
    /// Implizites TLS (IMAPS 993, POP3S 995, SMTPS 465).
    Tls,
    /// Klartext-Verbindung, danach STARTTLS (143, 110, 587).
    StartTls,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub security: Security,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "protocol", rename_all = "snake_case")]
pub enum IncomingConfig {
    Imap(ServerConfig),
    Pop3 { server: ServerConfig, leave_on_server: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub display_name: String,
    pub email: String,
    pub incoming: IncomingConfig,
    pub outgoing: ServerConfig,
    pub auth: AuthMethod,
}

/// Bekannte Sonderordner, damit die UI passende Symbole und Namen zeigt.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FolderRole {
    Inbox,
    Sent,
    Drafts,
    Trash,
    Junk,
    Archive,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Folder {
    pub account_id: AccountId,
    /// Vollständiger Pfad auf dem Server, z. B. `INBOX/Projekte`.
    pub path: String,
    pub name: String,
    pub role: FolderRole,
    pub unread: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

impl Address {
    /// Name, falls vorhanden, sonst die Adresse.
    pub fn display(&self) -> &str {
        self.name.as_deref().filter(|n| !n.is_empty()).unwrap_or(&self.email)
    }

    /// Domain-Teil der Adresse in Kleinbuchstaben.
    pub fn domain(&self) -> Option<String> {
        self.email.rsplit_once('@').map(|(_, d)| d.trim().to_ascii_lowercase())
    }
}

/// Eine Zeile in der Mailliste.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageSummary {
    pub id: String,
    pub account_id: AccountId,
    pub folder: String,
    pub from: Address,
    pub subject: String,
    pub preview: String,
    pub date: DateTime<Utc>,
    pub seen: bool,
    pub flagged: bool,
    pub has_attachments: bool,
}

/// Komplette Nachricht für den Lesebereich.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub summary: MessageSummary,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("Verbindung fehlgeschlagen: {0}")]
    Connection(String),
    #[error("Anmeldung fehlgeschlagen: {0}")]
    Auth(String),
    #[error("Protokollfehler: {0}")]
    Protocol(String),
    #[error("Noch nicht implementiert: {0}")]
    NotImplemented(&'static str),
}

pub type Result<T> = std::result::Result<T, MailError>;

/// Gemeinsame Schnittstelle für Empfangsprotokolle (IMAP, POP3).
#[async_trait]
pub trait MailBackend: Send + Sync {
    async fn connect(&mut self) -> Result<()>;
    async fn list_folders(&mut self) -> Result<Vec<Folder>>;
    /// Holt Kopfdaten neuer Nachrichten seit `since_uid` (POP3: seit letzter UIDL-Liste).
    async fn fetch_summaries(&mut self, folder: &str, since_uid: Option<u32>) -> Result<Vec<MessageSummary>>;
    async fn fetch_raw(&mut self, folder: &str, id: &str) -> Result<Vec<u8>>;
    async fn set_seen(&mut self, folder: &str, id: &str, seen: bool) -> Result<()>;
}

/// Versandschnittstelle (SMTP).
#[async_trait]
pub trait MailSender: Send + Sync {
    async fn send(&self, from: &Address, to: &[Address], raw_rfc5322: &[u8]) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_domain_and_display() {
        let a = Address { name: None, email: "Info@Example.COM".into() };
        assert_eq!(a.domain().as_deref(), Some("example.com"));
        assert_eq!(a.display(), "Info@Example.COM");
        let b = Address { name: Some("Anna".into()), email: "a@b.de".into() };
        assert_eq!(b.display(), "Anna");
    }
}
