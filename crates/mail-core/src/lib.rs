//! Gemeinsame Typen und Traits, die alle Protokoll-Crates und die App teilen.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub mod html;
pub mod parse;
pub mod phishing;
pub mod ical;
pub mod query;
pub mod rules;
pub use ical::CalEvent;

pub type AccountId = String;

/// Wie sich ein Konto am Server anmeldet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthMethod {
    /// Benutzername + Passwort (Passwort liegt im OS-Schlüsselbund).
    Password { username: String },
    /// OAuth2 (SASL XOAUTH2), Tokens im Schlüsselbund.
    OAuth2 { provider: OAuthProvider, username: String },
}

impl AuthMethod {
    pub fn username(&self) -> &str {
        match self {
            Self::Password { username } | Self::OAuth2 { username, .. } => username,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OAuthProvider {
    Google,
    Microsoft,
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
    /// So viele Monate werden offline vorgehalten; 0 = alles. Ältere Mails lädt die Liste bei Bedarf nach.
    #[serde(default = "default_offline_months")]
    pub offline_months: u32,
    /// Weitere Absenderadressen; ohne Namen gilt der Anzeigename des Kontos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<Address>,
    /// Papierkorb nach so vielen Tagen automatisch leeren; 0 = nie.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub trash_days: u32,
    /// Junk nach so vielen Tagen automatisch leeren; 0 = nie.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub junk_days: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// 0 = alles: Beim Update verschwindet nichts aus dem Cache, kürzere Zeiträume wählt man selbst.
pub const DEFAULT_OFFLINE_MONTHS: u32 = 0;
fn default_offline_months() -> u32 {
    DEFAULT_OFFLINE_MONTHS
}

impl Account {
    /// Alle eigenen Adressen, klein geschrieben: die des Kontos und die weiteren Absender.
    pub fn own_addresses(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(&self.email).chain(self.aliases.iter().map(|a| &a.email)).map(|e| e.trim().to_lowercase())
    }

    /// Absender für eine Mail. `None` oder die Kontoadresse ergibt den Hauptabsender; sonst muss
    /// `email` als weitere Absenderadresse eingetragen sein.
    pub fn sender(&self, email: Option<&str>) -> Option<Address> {
        let wanted = email.unwrap_or(&self.email).trim();
        let same = |a: &str| a.trim().eq_ignore_ascii_case(wanted);
        let (own, address) = if same(&self.email) { (None, &self.email) } else {
            self.aliases.iter().find(|a| same(&a.email)).map(|a| (a.name.clone(), &a.email))?
        };
        let name = own.filter(|n| !n.trim().is_empty()).or_else(|| Some(self.display_name.clone()).filter(|n| *n != self.email));
        Some(Address { name, email: address.clone() })
    }

    /// Ältestes Datum, das offline vorgehalten wird; `None` = alles.
    pub fn offline_since(&self, now: DateTime<Utc>) -> Option<chrono::NaiveDate> {
        (self.offline_months > 0)
            .then(|| now.date_naive().checked_sub_months(chrono::Months::new(self.offline_months)))
            .flatten()
    }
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
    /// Trennzeichen der Ordnerhierarchie (`/` oder `.`), für die Baumansicht.
    pub delimiter: Option<String>,
}

/// Eintrag im Adressbuch (lokal, verschlüsselt im Cache-Speicher).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Contact {
    /// 0 = neu, noch nicht gespeichert.
    #[serde(default)]
    pub id: i64,
    #[serde(default)]
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub note: String,
}

/// Häufig verwendete Adresse (aus Absendern und Empfängern im Cache).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrequentAddress {
    pub name: Option<String>,
    pub email: String,
    pub count: u32,
    /// Letzte Mail an diese Adresse (Unix-Sekunden); nur im Empfänger-Verlauf, sonst 0.
    #[serde(default)]
    pub last: i64,
}

/// Interne Kennung von Exchange statt einer echten Adresse („IMCEAEX-_O=…@…“). Outlook.com
/// schreibt sie manchmal in die Kopie unter „Gesendet“; anschreiben lässt sie sich nicht.
pub fn is_exchange_internal(email: &str) -> bool {
    let e = email.trim().to_ascii_lowercase();
    e.starts_with("imceaex-") || e.ends_with(".templatetenant")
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
    /// Die ersten Empfänger aus „An“ (höchstens fünf), für Gesendet und Entwürfe.
    #[serde(default)]
    pub to: Vec<Address>,
    /// IMAP-Schlüsselwörter (Tags), ohne Systemflags.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Wichtigkeit laut Kopfzeilen (`Importance`, `X-Priority`, `Priority`).
    #[serde(default)]
    pub importance: Importance,
    /// Absender per DMARC bestätigt; nur dann zeigt die Liste das Logo der Domain.
    /// `None`: unbekannt (ältere Einträge im Zwischenspeicher, lokale Mails).
    #[serde(default)]
    pub verified: Option<bool>,
}

/// Wichtigkeit einer Mail, wie Outlook sie setzt und anzeigt.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Importance {
    Low,
    #[default]
    Normal,
    High,
}

impl Importance {
    /// Für die Speicherung als Zahl: −1 niedrig, 0 normal, 1 hoch.
    pub fn as_i64(self) -> i64 {
        match self { Self::Low => -1, Self::Normal => 0, Self::High => 1 }
    }
    pub fn from_i64(v: i64) -> Self {
        match v.signum() { -1 => Self::Low, 1 => Self::High, _ => Self::Normal }
    }
}

/// Prüft ein IMAP-Schlüsselwort (RFC 3501 „atom“, nicht mit „\“ beginnend).
pub fn valid_keyword(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= 100
        && !k.starts_with('\\')
        && k.bytes().all(|b| b.is_ascii_graphic() && !b"(){%*\"\\]".contains(&b))
}

/// Komplette Nachricht für den Lesebereich.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Message {
    pub summary: MessageSummary,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub reply_to: Vec<Address>,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
    /// `Message-ID` ohne spitze Klammern, für Antworten.
    pub message_id: Option<String>,
    pub references: Vec<String>,
    pub attachments: Vec<Attachment>,
    /// Termine aus Einladungen (text/calendar, .ics).
    #[serde(default)]
    pub invites: Vec<CalEvent>,
    /// Köpfe „Authentication-Results“, oberster (vom eigenen Server) zuerst.
    #[serde(default)]
    pub auth_results: Vec<String>,
}

/// Anhang einer empfangenen Nachricht (ohne Inhalt).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Attachment {
    /// Teil-Nummer in der Nachricht, zum späteren Laden.
    pub part: u32,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// Im HTML eingebettet (cid:), wird nicht in der Anhangsleiste gezeigt.
    pub inline: bool,
}

/// Eine zu sendende Nachricht.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Draft {
    /// Absenderadresse, wenn es nicht die des Kontos ist (siehe [`Account::sender`]).
    #[serde(default)]
    pub from: Option<String>,
    pub to: Vec<Address>,
    #[serde(default)]
    pub cc: Vec<Address>,
    #[serde(default)]
    pub bcc: Vec<Address>,
    pub subject: String,
    /// Klartext-Fassung (immer vorhanden).
    pub text: String,
    /// Optionale HTML-Fassung aus dem Editor.
    pub html: Option<String>,
    /// Bei Antworten: `Message-ID` der Ursprungsnachricht.
    pub in_reply_to: Option<String>,
    #[serde(default)]
    pub references: Vec<String>,
    #[serde(default)]
    pub attachments: Vec<OutgoingAttachment>,
    /// Wichtigkeit (hoch/niedrig setzt `Importance`, `X-Priority` und `Priority`).
    #[serde(default)]
    pub importance: Importance,
}

/// Anhang einer zu sendenden Nachricht, Inhalt Base64-kodiert aus der Oberfläche.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OutgoingAttachment {
    pub name: String,
    pub mime: String,
    pub data: String,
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
    /// Die Verbindung riss ab, nachdem die Mail schon übertragen wurde: Sie ist vielleicht
    /// angekommen und darf nicht automatisch erneut gesendet werden.
    #[error("Möglicherweise gesendet, die Verbindung riss beim Senden ab: {0}")]
    MaybeSent(String),
}

pub type Result<T> = std::result::Result<T, MailError>;

/// Zugangsdaten zur Laufzeit (aus dem Schlüsselbund geladen, nie gespeichert).
#[derive(Clone)]
pub enum Credentials {
    Password { username: String, password: String },
    OAuth2 { username: String, access_token: String },
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Password { username, .. } => write!(f, "Password({username}, ***)"),
            Self::OAuth2 { username, .. } => write!(f, "OAuth2({username}, ***)"),
        }
    }
}

/// Was der Client zuletzt von einem Ordner kennt.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FolderSyncState {
    pub uid_validity: u32,
    pub last_uid: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlagUpdate {
    pub id: String,
    pub seen: bool,
    pub flagged: bool,
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Ergebnis eines Abgleichs für einen Ordner.
#[derive(Debug, Clone, Default)]
pub struct FolderSync {
    pub state: Option<FolderSyncState>,
    /// `true`: Der bisherige Cache des Ordners ist ungültig (UIDVALIDITY geändert).
    pub reset: bool,
    pub new_messages: Vec<MessageSummary>,
    pub flag_updates: Vec<FlagUpdate>,
    /// Alle IDs, die im abgeglichenen Bereich noch auf dem Server liegen.
    /// Lokale Nachrichten dieses Bereichs, die fehlen, wurden gelöscht.
    pub present_ids: Vec<String>,
    /// IDs auf dem Server, die lokal vorhanden sein sollten, aber auch fehlen
    /// können (etwa im Gmail-Archiv, wenn eine Mail anderswo archiviert wurde).
    /// Fehlende holt die Engine mit `fetch_summaries` nach.
    pub fill_ids: Vec<String>,
}

/// Gemeinsame Schnittstelle für Empfangsprotokolle (IMAP, POP3).
#[async_trait]
pub trait MailBackend: Send {
    /// Neue Zugangsdaten für die nächste Anmeldung (z. B. erneuertes OAuth-Token).
    fn set_credentials(&mut self, credentials: Credentials);
    async fn connect(&mut self) -> Result<()>;
    /// Prüft eine länger unbenutzte Verbindung. Ist sie tot (z. B. vom Router still
    /// gekappt), wird sie verworfen, damit `connect` neu aufbaut. Ohne Prüfung: nichts tun.
    async fn ping(&mut self) {}
    async fn list_folders(&mut self) -> Result<Vec<Folder>>;
    /// Gleicht einen Ordner ab: neue Nachrichten, geänderte Flags, Löschungen.
    async fn sync_folder(&mut self, folder: &str, known: Option<FolderSyncState>) -> Result<FolderSync>;
    async fn fetch_raw(&mut self, folder: &str, id: &str) -> Result<Vec<u8>>;
    async fn set_seen(&mut self, folder: &str, id: &str, seen: bool) -> Result<()>;
    async fn set_flagged(&mut self, folder: &str, id: &str, flagged: bool) -> Result<()>;
    /// Setzt oder entfernt ein Schlüsselwort (Tag).
    async fn set_keyword(&mut self, _folder: &str, _id: &str, _keyword: &str, _on: bool) -> Result<()> {
        Err(MailError::NotImplemented("Tags"))
    }
    /// Volltextsuche auf dem Server, neueste `limit` Treffer.
    async fn search(&mut self, folder: &str, query: &str, limit: usize) -> Result<Vec<MessageSummary>>;
    /// Verschiebt in den Papierkorb; ohne Papierkorb oder darin: endgültig löschen.
    async fn delete(&mut self, folder: &str, id: &str, trash: Option<&str>) -> Result<()>;
    /// Verschiebt eine Nachricht in einen anderen Ordner.
    async fn move_message(&mut self, folder: &str, id: &str, target: &str) -> Result<()>;
    /// Kopiert eine Nachricht in einen anderen Ordner.
    async fn copy_message(&mut self, folder: &str, id: &str, target: &str) -> Result<()>;
    /// Legt einen Ordner an (vollständiger Pfad mit Trennzeichen des Servers).
    async fn create_folder(&mut self, path: &str) -> Result<()>;
    /// Benennt einen Ordner um oder verschiebt ihn (neuer vollständiger Pfad).
    async fn rename_folder(&mut self, from: &str, to: &str) -> Result<()>;
    /// Löscht einen Ordner samt Inhalt.
    async fn delete_folder(&mut self, path: &str) -> Result<()>;
    /// `Message-ID` einer Nachricht ohne spitze Klammern (nur der Kopf wird geladen).
    async fn message_id(&mut self, folder: &str, id: &str) -> Result<Option<String>>;
    /// Bis zu `limit` Nachrichten, die nicht neuer als `until` sind und nicht in `known` stehen,
    /// die neuesten zuerst (für „ältere Nachrichten laden“).
    async fn fetch_older(
        &mut self,
        folder: &str,
        until: DateTime<Utc>,
        known: &std::collections::HashSet<String>,
        limit: usize,
    ) -> Result<Vec<MessageSummary>>;
    /// Aktuelle UIDVALIDITY des Ordners. Ändert sie sich, stehen die alten IDs für andere
    /// Nachrichten. `None`: Das Protokoll kennt so etwas nicht.
    async fn uid_validity(&mut self, _folder: &str) -> Result<Option<u32>> {
        Ok(None)
    }
    /// Kopfdaten zu den Nachrichten `ids` (für `FolderSync::fill_ids`).
    async fn fetch_summaries(&mut self, _folder: &str, _ids: &[String]) -> Result<Vec<MessageSummary>> {
        Ok(Vec::new())
    }
    /// IDs der Nachrichten in `folder`, deren Kopfzeile `header` den Wert `value` hat.
    async fn find_by_header(&mut self, folder: &str, header: &str, value: &str) -> Result<Vec<String>>;
    /// IDs aller Fassungen eines eigenen Entwurfs: erkannt an der Kopfzeile `header` mit dem Wert
    /// `id` oder an einer Message-ID, die mit `id` beginnt.
    async fn find_draft(&mut self, folder: &str, header: &str, id: &str) -> Result<Vec<String>> {
        self.find_by_header(folder, header, id).await
    }
    /// Legt einen Entwurf ab (Markierung \Draft) und entfernt danach die Nachrichten `replace` endgültig.
    /// Gibt die ID der neuen Nachricht zurück, sofern sie sich sicher bestimmen lässt.
    async fn store_draft(&mut self, folder: &str, raw: &[u8], replace: &[String]) -> Result<Option<String>>;
    /// Entfernt Nachrichten endgültig, ohne Umweg über den Papierkorb.
    async fn expunge(&mut self, folder: &str, ids: &[String]) -> Result<()>;
    /// Alle Nachrichten im Ordner als gelesen markieren (auch die lokal nicht geladenen).
    async fn mark_folder_seen(&mut self, _folder: &str) -> Result<()> {
        Ok(())
    }
    /// Alle Nachrichten im Ordner endgültig entfernen.
    async fn empty_folder(&mut self, _folder: &str) -> Result<()> {
        Err(MailError::Protocol("Ordner leeren wird für dieses Konto nicht unterstützt".into()))
    }
    /// Legt eine fertige Nachricht in einem Ordner ab (z. B. „Gesendet“).
    async fn append(&mut self, folder: &str, raw: &[u8], seen: bool) -> Result<()>;
    async fn disconnect(&mut self) -> Result<()>;
}

/// Versandschnittstelle (SMTP).
#[async_trait]
pub trait MailSender: Send + Sync {
    /// Sendet eine fertige RFC-5322-Nachricht an alle `recipients` (To, Cc und Bcc).
    async fn send(&self, from: &str, recipients: &[String], raw_rfc5322: &[u8]) -> Result<()>;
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
