//! Konten, Verbindungen und Abgleich. Läuft komplett im Rust-Teil, damit der
//! Abgleich nicht an der WebView hängt.

use crate::accounts::AccountFile;
use mail_auth::oauth::{self, OAuthConfig};
use mail_auth::secrets::{self, SecretStore};
use mail_auth::TokenSet;
use mail_core::parse::{parse_body, to_message};
use mail_core::{Account, AccountId, Address, AuthMethod, OAuthProvider, Security, ServerConfig, Credentials, Draft, Folder, FolderRole, IncomingConfig, MailBackend, MailError, MailSender, Message, MessageSummary, Result};
use mail_smtp::SmtpSender;
use mail_imap::ImapBackend;
use mail_store::Store;
use crate::cache::Stores;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex as StdMutex, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// So viele neueste Nachrichten je Ordner werden für die Vorschau vorgeladen.
const PREFETCH_BODIES: u32 = 30;

pub mod pst_import;
mod blocked;
mod offline;
pub use offline::Pending;
mod rules;
pub mod snooze;
pub mod status;
pub mod takeover;

pub type Shared<T> = Arc<Mutex<T>>;

pub struct Engine {
    stores: Stores,
    accounts: RwLock<Vec<Account>>,
    account_file: AccountFile,
    secrets: Arc<dyn SecretStore>,
    /// Je Konto zwei Verbindungen: eine für Bedienung (Mail öffnen, verschieben …) und eine
    /// für den Abgleich im Hintergrund. So muss ein Klick nie auf einen langen Download warten.
    connections: StdMutex<HashMap<(AccountId, Lane), Shared<Box<dyn MailBackend>>>>,
    /// OAuth-Zugriffstokens, nur im Speicher. Je Konto ein eigenes Schloss: Erneuert eines gerade
    /// sein Token über ein langsames Netz, warten die anderen nicht mit.
    tokens: StdMutex<HashMap<AccountId, Shared<Option<TokenSet>>>>,
    /// Postausgang-Einträge, die gerade im Editor bearbeitet werden: nicht automatisch senden.
    held: StdMutex<HashSet<(AccountId, i64)>>,
    /// Schützt die Offline-Warteschlange beim Lesen und Zurückschreiben.
    pending_lock: StdMutex<()>,
    /// Postausgang-Einträge, die gerade gesendet werden: nicht doppelt anfassen.
    sending: StdMutex<HashSet<(AccountId, i64)>>,
    /// Je Ordner ein Schloss, damit derselbe Ordner nie gleichzeitig auf zwei Verbindungen
    /// abgeglichen wird (sonst kämen Regeln und Benachrichtigungen doppelt).
    folder_locks: StdMutex<HashMap<(AccountId, String), Arc<Mutex<()>>>>,
    /// Wann jede Verbindung zuletzt benutzt wurde. Nach längerer Pause wird sie vor dem
    /// nächsten Befehl geprüft, weil Router ruhende Verbindungen oft still kappen.
    last_used: StdMutex<HashMap<(AccountId, Lane), Instant>>,
    /// Konten, deren Anmeldung der Server abgelehnt hat. Für sie wird nicht automatisch neu
    /// angemeldet, weil manche Anbieter Konten nach mehreren Fehlversuchen sperren. Erst ein
    /// neues Passwort, eine neue Anmeldung oder „Jetzt erneut versuchen“ gibt sie frei.
    signed_out: StdMutex<HashSet<AccountId>>,
    /// Konten, bei denen fehlende Sonderordner schon einmal angelegt wurden (je Programmstart).
    folders_ensured: StdMutex<HashSet<AccountId>>,
    /// Gerade verschobene oder gelöschte Mails (Konto, Ordner, ID). Bis der Server sie auch
    /// aus dem Ordner genommen hat, holt der Abgleich sie nicht als „fehlend“ zurück.
    gone: StdMutex<HashSet<(AccountId, String, String)>>,
    /// Zuletzt abgelegte Fassung jedes Entwurfs (Konto, Entwurfs-ID): UID und UIDVALIDITY. So findet
    /// die App sie zum Ersetzen und Verwerfen auch auf Servern, deren Suche sie nicht kennt.
    drafts: StdMutex<HashMap<(AccountId, String), DraftUid>>,
    /// Je Konto ein Schloss, damit gemerkte Offline-Aktionen nur einmal nachgeholt werden.
    replay_locks: StdMutex<HashMap<AccountId, Arc<Mutex<()>>>>,
    sender: SenderFor,
}

/// Ab dieser Pause wird eine Verbindung vor dem nächsten Befehl geprüft.
const STALE_AFTER: Duration = Duration::from_secs(60);
/// Höchstdauer für das Ablegen in „Gesendete Elemente“ je Versuch.
const APPEND_TIMEOUT: Duration = Duration::from_secs(45);
/// Höchstdauer für kurze Befehle, auf die jemand wartet (Gelesen, Markieren, Verschieben,
/// Löschen). Antwortet der Server nicht, wird die Aktion gemerkt und später nachgeholt.
/// Downloads haben keine Frist, weil große Anhänge über langsame Netze dauern dürfen.
const QUICK_TIMEOUT: Duration = Duration::from_secs(45);
/// Höchstdauer für jeden Schritt eines Abgleichs (Ordnerliste, ein Ordner, ein Paket).
/// Nichts, was als „läuft“ angezeigt wird, darf ewig warten.
const SYNC_TIMEOUT: Duration = Duration::from_secs(120);
/// Höchstdauer für Verbindungsaufbau, TLS und Anmeldung.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(45);

/// Genug Angaben, um ein Verschieben rückgängig zu machen: Die Nachricht wird im
/// Zielordner über ihre `Message-ID` wiedergefunden, weil sie dort eine neue UID hat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoMove {
    pub account_id: String,
    pub folder: String,
    pub target: String,
    pub message_id: String,
}

/// Eine lokal herausgenommene Mail samt Inhalt (siehe `Engine::take_local`).
struct Taken {
    summary: MessageSummary,
    body: Option<Vec<u8>>,
}

/// Ergebnis von Verschieben, Archivieren, Junk und Löschen.
#[derive(Debug, Clone, Serialize)]
pub struct Moved {
    /// Zielordner; `None` beim endgültigen Löschen.
    pub target: Option<String>,
    pub undo: Option<UndoMove>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CacheInfo {
    /// Größe der Datei auf der Platte.
    pub file_bytes: u64,
    #[serde(flatten)]
    pub stats: mail_store::CacheStats,
}

#[derive(Debug, Clone, Serialize)]
pub struct Changed {
    pub account_id: String,
    pub folder: Option<String>,
}

/// Rückmeldungen an die Oberfläche während des Abgleichs.
pub trait Notify: Send + Sync {
    fn changed(&self, c: Changed);
    fn error(&self, account_id: &str, message: &str);
    /// Neue, ungelesene Nachrichten im Posteingang (nicht beim ersten Abgleich).
    fn new_mail(&self, _account_id: &str, _messages: &[MessageSummary]) {}
    /// Fortschritt beim Nachladen vieler Mails (erster Abgleich); `done == total` heißt fertig.
    fn progress(&self, _p: Progress) {}
    /// Der Postausgang eines Kontos hat sich geändert.
    fn outbox(&self, _account_id: &str) {}
    /// Abgleich eines Kontos beginnt (`running`) oder ist fertig (für die Statusanzeige).
    fn sync(&self, _account_id: &str, _running: bool) {}
    /// Fehler eines einzelnen Ordners (etwa ohne Rechte): Hinweis beim Ordner, das Konto bleibt grün.
    fn folder_error(&self, account_id: &str, folder: &str, message: &str) {
        self.error(account_id, &format!("{folder}: {message}"));
    }
    /// Der Server hat geantwortet: ein früherer Fehler oder „offline“ ist erledigt.
    fn online(&self, _account_id: &str) {}
}

/// Reservierung eines Postausgang-Eintrags (siehe `Engine::claim`); endet mit dem Verwerfen.
struct Claim<'a> {
    engine: &'a Engine,
    key: (AccountId, i64),
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.engine.sending.lock().unwrap().remove(&self.key);
    }
}

/// Baut den Versand für einen Postausgangsserver (in Tests austauschbar).
type SenderFor = fn(ServerConfig, Credentials) -> Box<dyn MailSender>;

/// Ausgang eines Versandversuchs, der nicht geklappt hat.
#[derive(Debug)]
enum Delivery {
    /// Server nicht erreichbar: später erneut versuchen.
    Offline(String),
    Failed(String),
    /// Verbindung riss beim Übertragen ab: nicht automatisch erneut senden.
    MaybeSent(String),
}

/// Ladestand eines Ordners für die Statusleiste.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Progress {
    pub account_id: String,
    pub folder: String,
    pub done: usize,
    pub total: usize,
}

/// Welche Verbindung eines Kontos: Bedienung hat Vorrang vor dem Abgleich im Hintergrund.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lane {
    User,
    Background,
}

/// Ordnername, unter dem die Oberfläche den lokalen Postausgang wie einen Mailordner zeigt.
pub const OUTBOX_FOLDER: &str = "\u{1}outbox";

type R<T> = std::result::Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Engine {
    /// Verschlüsselter Speicher des Kontos (eigene Datei, eigener Schlüssel).
    fn db(&self, account_id: &str) -> R<Arc<StdMutex<Store>>> {
        self.stores.account(account_id)
    }

    /// Schlüsselbund bzw. Tresor, etwa für den API-Schlüssel von Safe Browsing.
    pub fn secrets(&self) -> Arc<dyn SecretStore> {
        self.secrets.clone()
    }

    pub fn new(stores: Stores, account_file: AccountFile, secrets: Arc<dyn SecretStore>) -> R<Self> {
        let accounts = account_file.load()?;
        stores.remove_orphans(&accounts.iter().map(|a| a.id.clone()).collect::<Vec<_>>());
        // Mails außerhalb des Offline-Zeitraums (z. B. nachgeladene ältere) beim Start wieder freigeben.
        for a in &accounts {
            if let Some(cutoff) = offline_cutoff(a) {
                stores.account(&a.id)?.lock().unwrap().prune_before(&a.id, cutoff).map_err(err)?;
            }
        }
        Ok(Self {
            stores,
            accounts: RwLock::new(accounts),
            account_file,
            secrets,
            connections: StdMutex::new(HashMap::new()),
            tokens: StdMutex::new(HashMap::new()),
            held: StdMutex::new(HashSet::new()),
            pending_lock: StdMutex::new(()),
            sending: StdMutex::new(HashSet::new()),
            folder_locks: StdMutex::new(HashMap::new()),
            last_used: StdMutex::new(HashMap::new()),
            signed_out: StdMutex::new(HashSet::new()),
            folders_ensured: StdMutex::new(HashSet::new()),
            gone: StdMutex::new(HashSet::new()),
            drafts: StdMutex::new(HashMap::new()),
            replay_locks: StdMutex::new(HashMap::new()),
            sender: |server, credentials| Box::new(SmtpSender { server, credentials }),
        })
    }

    pub fn accounts(&self) -> Vec<Account> {
        self.accounts.read().unwrap().clone()
    }

    fn account(&self, id: &str) -> R<Account> {
        self.accounts().into_iter().find(|a| a.id == id).ok_or_else(|| format!("Konto {id} unbekannt"))
    }

    fn token(&self, account_id: &str) -> Shared<Option<TokenSet>> {
        self.tokens.lock().unwrap().entry(account_id.to_string()).or_default().clone()
    }

    /// Zugangsdaten für die nächste Anmeldung. Bei OAuth wird das Zugriffstoken
    /// bei Bedarf mit dem Refresh-Token aus dem Schlüsselbund erneuert.
    async fn credentials(&self, account: &Account) -> R<Credentials> {
        match &account.auth {
            AuthMethod::Password { username } => {
                let password = secrets::load_password(self.secrets.as_ref(), &account.id)
                    .map_err(err)?
                    .ok_or("Kein Passwort im Schlüsselbund gespeichert")?;
                Ok(Credentials::Password { username: username.clone(), password })
            }
            AuthMethod::OAuth2 { provider, username } => {
                let slot = self.token(&account.id);
                let mut token = slot.lock().await;
                if let Some(t) = token.as_ref().filter(|t| !t.is_expired(oauth::now())) {
                    return Ok(Credentials::OAuth2 { username: username.clone(), access_token: t.access_token.clone() });
                }
                let refresh = secrets::load_refresh_token(self.secrets.as_ref(), &account.id)
                    .map_err(err)?
                    .ok_or("Keine Anmeldung gespeichert, bitte das Konto neu anmelden")?;
                let cfg = OAuthConfig::for_provider(*provider).map_err(err)?;
                let fresh = oauth::refresh(&cfg, &refresh).await.map_err(err)?;
                if let Some(new) = fresh.refresh_token.as_deref().filter(|n| *n != refresh) {
                    secrets::store_refresh_token(self.secrets.as_ref(), &account.id, new).map_err(err)?;
                }
                let creds = Credentials::OAuth2 { username: username.clone(), access_token: fresh.access_token.clone() };
                *token = Some(fresh);
                Ok(creds)
            }
        }
    }

    fn backend_for(account: Account, creds: Credentials) -> R<Box<dyn MailBackend>> {
        match account.incoming {
            IncomingConfig::Imap(_) => Ok(Box::new(ImapBackend::new(account, creds))),
            IncomingConfig::Pop3 { .. } => Ok(Box::new(mail_pop3::Pop3Backend::new(account, creds))),
        }
    }

    async fn connection(&self, account_id: &str, lane: Lane) -> R<Shared<Box<dyn MailBackend>>> {
        let account = self.account(account_id)?;
        // POP3 erlaubt meist nur eine Sitzung je Postfach: dort teilen sich beide Spuren eine Verbindung.
        let lane = if matches!(account.incoming, IncomingConfig::Imap(_)) { lane } else { Lane::User };
        let key = (account_id.to_string(), lane);
        if let Some(c) = self.connections.lock().unwrap().get(&key) {
            return Ok(c.clone());
        }
        let creds = self.credentials(&account).await?;
        let c = Arc::new(Mutex::new(Self::backend_for(account, creds)?));
        Ok(self.connections.lock().unwrap().entry(key).or_insert(c).clone())
    }

    /// Beide Verbindungen eines Kontos aus der Liste nehmen (zum Trennen).
    fn take_connections(&self, account_id: &str) -> Vec<Shared<Box<dyn MailBackend>>> {
        let mut map = self.connections.lock().unwrap();
        [Lane::User, Lane::Background].into_iter().filter_map(|l| map.remove(&(account_id.to_string(), l))).collect()
    }

    /// Prüft Posteingang und Postausgang mit den angegebenen Zugangsdaten.
    async fn verify(account: &Account, creds: Credentials) -> R<Vec<Folder>> {
        let mut backend = Self::backend_for(account.clone(), creds.clone())?;
        backend.connect().await.map_err(|e| format!("Posteingang (IMAP): {e}"))?;
        let folders = backend.list_folders().await.map_err(err)?;
        let _ = backend.disconnect().await;
        if !account.outgoing.host.trim().is_empty() {
            SmtpSender { server: account.outgoing.clone(), credentials: creds }
                .test()
                .await
                .map_err(|e| format!("Postausgang (SMTP): {e}"))?;
        }
        Ok(folders)
    }

    /// Prüft die Zugangsdaten, legt das Konto an und speichert das Passwort im Schlüsselbund.
    pub async fn add_account(&self, mut account: Account, password: String) -> R<Account> {
        if account.id.is_empty() {
            account.id = new_id();
        }
        let creds = Credentials::Password { username: account.auth.username().to_string(), password: password.clone() };
        let folders = Self::verify(&account, creds).await?;
        secrets::store_password(self.secrets.as_ref(), &account.id, &password).map_err(err)?;
        self.save_new_account(account, folders)
    }

    /// Meldet ein Konto per OAuth2 an: Browser öffnen (`open`), auf den Redirect
    /// warten, Zugang prüfen und das Refresh-Token im Schlüsselbund ablegen.
    pub async fn add_oauth_account(
        &self,
        provider: OAuthProvider,
        login_hint: Option<String>,
        open: impl FnOnce(&str) -> R<()>,
        cancel: &tokio::sync::Notify,
    ) -> R<Account> {
        let cfg = OAuthConfig::for_provider(provider).map_err(err)?;
        let pending = oauth::start_login(&cfg, login_hint.as_deref()).await.map_err(err)?;
        open(&pending.authorize_url)?;
        let login = tokio::select! {
            r = pending.finish(&cfg, std::time::Duration::from_secs(300)) => r.map_err(err)?,
            _ = cancel.notified() => return Err("Anmeldung abgebrochen".into()),
        };
        let email = login.email.clone().or(login_hint).ok_or("Der Anbieter hat keine E-Mail-Adresse geliefert")?;
        let refresh = login.tokens.refresh_token.clone().ok_or("Der Anbieter hat kein Refresh-Token geliefert")?;
        let account = oauth_account(provider, &email, login.name.as_deref());
        let creds = Credentials::OAuth2 { username: email.clone(), access_token: login.tokens.access_token.clone() };
        let folders = Self::verify(&account, creds).await?;
        secrets::store_refresh_token(self.secrets.as_ref(), &account.id, &refresh).map_err(err)?;
        *self.token(&account.id).lock().await = Some(login.tokens);
        self.clear_signed_out(Some(&account.id));
        self.save_new_account(account, folders)
    }

    fn save_new_account(&self, account: Account, folders: Vec<Folder>) -> R<Account> {
        {
            let mut list = self.accounts.write().unwrap();
            list.retain(|a| a.id != account.id);
            list.push(account.clone());
            if let Err(e) = self.account_file.save(&list) {
                list.retain(|a| a.id != account.id);
                let _ = secrets::forget_account(self.secrets.as_ref(), &account.id);
                return Err(e);
            }
        }
        self.db(&account.id)?.lock().unwrap().replace_folders(&account.id, &folders).map_err(err)?;
        Ok(account)
    }

    /// Ändert ein bestehendes Konto (Name, Server, Benutzername, optional Passwort).
    /// Server-Daten werden vorher geprüft; bei OAuth-Konten nur der Name.
    pub async fn update_account(&self, mut changed: Account, password: Option<String>) -> R<Account> {
        let old = self.account(&changed.id)?;
        if let AuthMethod::OAuth2 { .. } = old.auth {
            let mut a = old.clone();
            a.display_name = changed.display_name;
            changed = a;
        } else {
            let password = match password.filter(|p| !p.is_empty()) {
                Some(p) => p,
                None => secrets::load_password(self.secrets.as_ref(), &old.id).map_err(err)?.ok_or("Bitte das Passwort eingeben")?,
            };
            let creds = Credentials::Password { username: changed.auth.username().to_string(), password: password.clone() };
            Self::verify(&changed, creds).await?;
            secrets::store_password(self.secrets.as_ref(), &changed.id, &password).map_err(err)?;
        }
        // Geprüfte Zugangsdaten: wieder automatisch anmelden.
        self.clear_signed_out(Some(&changed.id));
        {
            let mut list = self.accounts.write().unwrap();
            let before = list.clone();
            if let Some(slot) = list.iter_mut().find(|a| a.id == changed.id) {
                *slot = changed.clone();
            }
            if let Err(e) = self.account_file.save(&list) {
                *list = before;
                return Err(e);
            }
        }
        // Neue Zugangsdaten beim nächsten Zugriff verwenden.
        for c in self.take_connections(&changed.id) {
            let _ = c.lock().await.disconnect().await;
        }
        Ok(changed)
    }

    /// Reihenfolge der Konten in der Ordnerleiste.
    /// Offline-Zeitraum eines Kontos ändern (Monate, 0 = alles). Der lokale Zwischenspeicher
    /// des Kontos wird beim nächsten Abgleich im neuen Zeitraum neu aufgebaut.
    /// Ändert nur den Anzeigenamen (ohne Server-Prüfung). Leer heißt: die Mailadresse.
    pub fn set_display_name(&self, account_id: &str, name: &str) -> R<Account> {
        let name = name.trim().to_string();
        self.edit_account(account_id, |a| a.display_name = if name.is_empty() { a.email.clone() } else { name })
    }

    /// Weitere Absenderadressen setzen. Leere Zeilen, Doppelte und die Kontoadresse fallen weg.
    pub fn set_aliases(&self, account_id: &str, aliases: &[Address]) -> R<Account> {
        let mut known: Vec<String> = vec![self.account(account_id)?.email.trim().to_lowercase()];
        let mut list = Vec::new();
        for a in aliases {
            let email = a.email.trim();
            if email.is_empty() || known.contains(&email.to_lowercase()) {
                continue;
            }
            let ok = email.split_once('@').is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.') && !domain.contains('@'));
            if !ok || email.chars().any(|c| c.is_whitespace() || c.is_control() || "<>,;\"".contains(c)) {
                return Err(format!("„{email}“ ist keine gültige Mailadresse"));
            }
            known.push(email.to_lowercase());
            let name = a.name.as_deref().map(|n| n.trim().replace(|c: char| c.is_control(), " ")).filter(|n| !n.is_empty());
            list.push(Address { name, email: email.to_string() });
        }
        self.edit_account(account_id, |a| a.aliases = list)
    }

    /// Papierkorb und Junk nach so vielen Tagen automatisch leeren (0 = nie).
    pub fn set_auto_empty(&self, account_id: &str, trash_days: u32, junk_days: u32) -> R<Account> {
        if [trash_days, junk_days].iter().any(|d| ![0, 7, 14, 30, 90].contains(d)) {
            return Err("Ungültiger Zeitraum".into());
        }
        self.edit_account(account_id, |a| {
            a.trash_days = trash_days;
            a.junk_days = junk_days;
        })
    }

    /// Angaben eines Kontos ändern und speichern; scheitert das Speichern, bleibt alles beim Alten.
    fn edit_account(&self, account_id: &str, change: impl FnOnce(&mut Account)) -> R<Account> {
        let mut list = self.accounts.write().unwrap();
        let before = list.clone();
        let slot = list.iter_mut().find(|a| a.id == account_id).ok_or("Konto unbekannt")?;
        change(slot);
        let account = slot.clone();
        if let Err(e) = self.account_file.save(&list) {
            *list = before;
            return Err(e);
        }
        Ok(account)
    }

    pub fn set_offline_months(&self, account_id: &str, months: u32) -> R<()> {
        if ![0, 1, 3, 6, 12].contains(&months) {
            return Err("Ungültiger Zeitraum".into());
        }
        let account = {
            let mut list = self.accounts.write().unwrap();
            let before = list.clone();
            let slot = list.iter_mut().find(|a| a.id == account_id).ok_or("Konto unbekannt")?;
            if slot.offline_months == months {
                return Ok(());
            }
            slot.offline_months = months;
            let account = slot.clone();
            if let Err(e) = self.account_file.save(&list) {
                *list = before;
                return Err(e);
            }
            account
        };
        // Alte Verbindung verwerfen, damit der Abgleich den neuen Zeitraum kennt.
        self.take_connections(account_id);
        let db = self.db(account_id)?;
        let mut store = db.lock().unwrap();
        if let Some(cutoff) = offline_cutoff(&account) {
            store.prune_before(account_id, cutoff).map_err(err)?;
        }
        store.reset_sync(account_id).map_err(err)
    }

    /// Ältere Nachrichten als die lokal ältesten vom Server holen und ablegen.
    pub async fn load_older(&self, account_id: &str, folder: &str, limit: usize) -> R<Vec<MessageSummary>> {
        let (oldest, known) = self.db(account_id)?.lock().unwrap().oldest_and_ids(account_id, folder).map_err(err)?;
        let until = oldest.unwrap_or_else(chrono::Utc::now);
        let f = folder.to_string();
        let known = Arc::new(known);
        let older = self
            .with_backend(account_id, |b| {
                let (f, known) = (f.clone(), known.clone());
                Box::pin(async move { b.fetch_older(&f, until, &known, limit).await })
            })
            .await?;
        self.db(account_id)?.lock().unwrap().upsert(&older).map_err(err)?;
        Ok(older)
    }

    // ----- Adressbuch -----

    pub fn contacts(&self) -> R<Vec<mail_core::Contact>> {
        self.stores.local.lock().unwrap().contacts().map_err(err)
    }

    pub fn save_contact(&self, c: &mail_core::Contact) -> R<i64> {
        let mut c = c.clone();
        c.name = c.name.trim().to_string();
        c.email = c.email.trim().to_string();
        c.phone = c.phone.trim().to_string();
        if !c.email.contains('@') || c.email.contains(char::is_whitespace) {
            return Err("Bitte eine gültige E-Mail-Adresse eingeben".into());
        }
        self.stores.local.lock().unwrap().save_contact(&c).map_err(err)
    }

    pub fn delete_contact(&self, id: i64) -> R<()> {
        self.stores.local.lock().unwrap().delete_contact(id).map_err(err)
    }

    // ----- Favicons (verschlüsselt im lokalen Speicher) -----

    pub fn cached_favicon(&self, domain: &str) -> R<Option<mail_store::CachedFavicon>> {
        self.stores.local.lock().unwrap().favicon(domain).map_err(err)
    }

    pub fn put_favicon(&self, domain: &str, fetched: i64, image: Option<(&str, &[u8])>) -> R<()> {
        self.stores.local.lock().unwrap().put_favicon(domain, fetched, image).map_err(err)
    }

    /// Häufig verwendete Adressen ohne die eigenen Konten.
    pub fn frequent_addresses(&self, limit: usize) -> R<Vec<mail_core::FrequentAddress>> {
        let own: Vec<String> = self.accounts().iter().flat_map(|a| a.own_addresses().collect::<Vec<_>>()).collect();
        // Je Konto zählen und zusammenführen.
        let mut merged: HashMap<String, mail_core::FrequentAddress> = HashMap::new();
        for a in self.accounts() {
            for f in self.db(&a.id)?.lock().unwrap().frequent_addresses(&own, limit.saturating_mul(4)).map_err(err)? {
                let e = merged.entry(f.email.to_lowercase()).or_insert(mail_core::FrequentAddress { name: None, email: f.email.clone(), count: 0, last: 0 });
                e.count += f.count;
                if e.name.is_none() {
                    e.name = f.name;
                }
            }
        }
        let mut list: Vec<_> = merged.into_values().collect();
        list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.email.cmp(&b.email)));
        list.truncate(limit);
        Ok(list)
    }

    /// Größe und Inhalt des lokalen Caches eines Kontos.
    pub fn cache_info(&self, account_id: &str) -> R<CacheInfo> {
        let stats = self.db(account_id)?.lock().unwrap().cache_stats(account_id).map_err(err)?;
        Ok(CacheInfo { file_bytes: self.stores.file_size(account_id), stats })
    }

    /// Leert den Mail-Cache des Kontos; der nächste Abgleich lädt neu.
    pub fn clear_cache(&self, account_id: &str) -> R<()> {
        self.db(account_id)?.lock().unwrap().clear_mail_cache(account_id).map_err(err)
    }

    /// Gibt freien Platz der Cache-Datei an das System zurück.
    pub fn compact_cache(&self, account_id: &str) -> R<()> {
        self.db(account_id)?.lock().unwrap().compact().map_err(err)
    }

    /// Empfänger-Verlauf eines Kontos: Adressen, an die es schon geschrieben hat.
    pub fn sent_addresses(&self, account_id: &str, limit: usize) -> R<Vec<mail_core::FrequentAddress>> {
        self.db(account_id)?.lock().unwrap().sent_addresses(account_id, limit).map_err(err)
    }

    pub fn reorder_accounts(&self, ids: &[String]) -> R<()> {
        let mut list = self.accounts.write().unwrap();
        let mut sorted = list.clone();
        sorted.sort_by_key(|a| ids.iter().position(|i| *i == a.id).unwrap_or(usize::MAX));
        self.account_file.save(&sorted)?;
        *list = sorted;
        Ok(())
    }

    pub async fn remove_account(&self, id: &str) -> R<()> {
        self.clear_signed_out(Some(id));
        for c in self.take_connections(id) {
            let _ = c.lock().await.disconnect().await;
        }
        {
            let mut list = self.accounts.write().unwrap();
            list.retain(|a| a.id != id);
            self.account_file.save(&list)?;
        }
        self.tokens.lock().unwrap().remove(id);
        self.gone.lock().unwrap().retain(|(a, _, _)| a != id);
        self.drafts.lock().unwrap().retain(|(a, _), _| a != id);
        self.forget_pending(id)?;
        secrets::forget_account(self.secrets.as_ref(), id).map_err(err)?;
        self.stores.remove(id)
    }

    pub fn folders(&self, account_id: &str) -> R<Vec<Folder>> {
        self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)
    }

    pub fn messages(&self, account_id: &str, folder: &str, offset: u32, limit: u32) -> R<Vec<MessageSummary>> {
        self.db(account_id)?.lock().unwrap().list(account_id, folder, limit, offset).map_err(err)
    }

    /// Suche im lokalen Zwischenspeicher, auch im ganzen Text der gespeicherten Mails; ohne
    /// `folder` über alle Ordner des Kontos.
    pub fn search_local(&self, account_id: &str, folder: Option<&str>, query: &str, limit: u32) -> R<Vec<MessageSummary>> {
        self.db(account_id)?.lock().unwrap().search(account_id, folder, query, limit).map_err(err)
    }

    /// Nimmt schon früher gespeicherte Mailtexte nach und nach in die Volltextsuche auf. In
    /// kleinen Portionen mit Pausen, damit die Oberfläche währenddessen nicht wartet.
    pub async fn index_texts(&self) {
        for acc in self.accounts() {
            while let Ok(db) = self.db(&acc.id) {
                let n = db.lock().unwrap().index_missing(25).unwrap_or(0);
                if n == 0 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
        }
    }

    /// Volltextsuche auf dem Server in einem Ordner. Treffer werden zwischengespeichert,
    /// damit sie sich öffnen lassen wie jede andere Nachricht.
    pub async fn search_server(&self, account_id: &str, folder: &str, query: &str, limit: usize) -> R<Vec<MessageSummary>> {
        let (f, q) = (folder.to_string(), query.trim().to_string());
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let found = self
            .with_backend(account_id, |b| {
                let (f, q) = (f.clone(), q.clone());
                Box::pin(async move { b.search(&f, &q, limit).await })
            })
            .await?;
        let db = self.db(account_id)?;
        let store = &mut *db.lock().unwrap();
        store.upsert(&found).map_err(err)?;
        // Aus dem Speicher zurücklesen: dort steht schon eine Vorschau, falls bekannt.
        Ok(found
            .into_iter()
            .map(|m| store.summary(account_id, folder, &m.id).ok().flatten().unwrap_or(m))
            .collect())
    }

    /// Führt `op` auf der Bedien-Verbindung aus (alles, worauf jemand wartet).
    async fn with_backend<T, F>(&self, account_id: &str, op: F) -> R<T>
    where
        F: for<'a> FnMut(&'a mut Box<dyn MailBackend>) -> futures_like::BoxFut<'a, Result<T>>,
    {
        self.with_backend_on(account_id, Lane::User, None, op).await
    }

    /// Führt `op` auf der Verbindung der Spur aus; bei einem Verbindungsfehler wird einmal neu verbunden.
    /// Mit `limit` gilt ein Befehl nach dieser Zeit als hängend; die Verbindung wird dann
    /// verworfen und der Befehl einmal auf einer neuen wiederholt.
    async fn with_backend_on<T, F>(&self, account_id: &str, lane: Lane, limit: Option<Duration>, mut op: F) -> R<T>
    where
        F: for<'a> FnMut(&'a mut Box<dyn MailBackend>) -> futures_like::BoxFut<'a, Result<T>>,
    {
        let conn = self.connection(account_id, lane).await?;
        let account = self.account(account_id)?;
        let mut b = conn.lock().await;
        let key = (account_id.to_string(), lane);
        let idle = self.last_used.lock().unwrap().get(&key).map(|t| t.elapsed());
        if idle.is_some_and(|d| d >= STALE_AFTER) {
            b.ping().await;
        }
        let result = self.run_on(&account, &mut b, limit, &mut op).await;
        self.last_used.lock().unwrap().insert(key, Instant::now());
        result
    }

    async fn run_on<T, F>(&self, account: &Account, b: &mut Box<dyn MailBackend>, limit: Option<Duration>, op: &mut F) -> R<T>
    where
        F: for<'a> FnMut(&'a mut Box<dyn MailBackend>) -> futures_like::BoxFut<'a, Result<T>>,
    {
        if let Some(e) = self.signed_out_error(&account.id) {
            return Err(e);
        }
        let oauth = matches!(account.auth, AuthMethod::OAuth2 { .. });
        for attempt in 0..2 {
            // Für eine (Neu-)Anmeldung immer gültige Zugangsdaten setzen; bei OAuth
            // läuft das Zugriffstoken nach etwa einer Stunde ab.
            if oauth {
                b.set_credentials(self.credentials(account).await?);
            }
            let connected = tokio::time::timeout(CONNECT_TIMEOUT, b.connect())
                .await
                .unwrap_or_else(|_| Err(MailError::Connection("Anmeldung dauert zu lange (Zeitüberschreitung)".into())));
            if let Err(e) = connected {
                if matches!(e, MailError::Auth(_)) {
                    // OAuth: Das Token kann widerrufen sein, also einmal ein frisches holen.
                    if oauth && attempt == 0 {
                        self.forget_token(&account.id).await;
                        continue;
                    }
                    self.sign_out(&account.id);
                    return Err(err(e));
                }
                if attempt == 1 {
                    let _ = b.disconnect().await;
                    return Err(err(e));
                }
                let _ = b.disconnect().await;
                continue;
            }
            let done = match limit {
                Some(d) => tokio::time::timeout(d, op(b))
                    .await
                    .unwrap_or_else(|_| Err(MailError::Connection("Server antwortet nicht (Zeitüberschreitung)".into()))),
                None => op(b).await,
            };
            match done {
                Ok(v) => return Ok(v),
                Err(e @ MailError::NotImplemented(_)) => return Err(err(e)),
                Err(e) if attempt == 1 => {
                    // Eine hängende oder abgerissene Verbindung nicht weiterverwenden.
                    if matches!(e, MailError::Connection(_)) {
                        let _ = b.disconnect().await;
                    }
                    return Err(err(e));
                }
                Err(_) => {
                    // Verbindung vermutlich abgerissen: neu aufbauen und wiederholen.
                    let _ = b.disconnect().await;
                }
            }
        }
        unreachable!()
    }

    /// Merkt sich eine abgelehnte Anmeldung (siehe `signed_out`).
    pub fn sign_out(&self, account_id: &str) {
        self.signed_out.lock().unwrap().insert(account_id.to_string());
    }

    /// Fehlermeldung für ein abgemeldetes Konto, ohne den Server zu fragen.
    fn signed_out_error(&self, account_id: &str) -> Option<String> {
        self.is_signed_out(account_id).then(|| {
            "Anmeldung abgelehnt. Briefkarsten versucht es nicht automatisch erneut, damit der Anbieter das Konto \
             nicht sperrt. Bitte das Passwort in den Kontoeinstellungen prüfen oder „Jetzt erneut versuchen“ wählen."
                .to_string()
        })
    }

    pub fn is_oauth(&self, account_id: &str) -> bool {
        self.account(account_id).is_ok_and(|a| matches!(a.auth, AuthMethod::OAuth2 { .. }))
    }

    /// Verwirft das zwischengespeicherte OAuth-Zugriffstoken; das nächste wird frisch geholt.
    pub async fn forget_token(&self, account_id: &str) {
        *self.token(account_id).lock().await = None;
    }

    pub fn is_signed_out(&self, account_id: &str) -> bool {
        self.signed_out.lock().unwrap().contains(account_id)
    }

    /// Gibt abgemeldete Konten wieder frei (alle mit `None`), etwa für „Jetzt erneut versuchen“.
    pub fn clear_signed_out(&self, account_id: Option<&str>) {
        let mut set = self.signed_out.lock().unwrap();
        match account_id {
            Some(id) => {
                set.remove(id);
            }
            None => set.clear(),
        }
    }

    pub async fn get_message(&self, account_id: &str, folder: &str, id: &str) -> R<(Message, Vec<u8>)> {
        let summary = self
            .db(account_id)?
            .lock()
            .unwrap()
            .summary(account_id, folder, id)
            .map_err(err)?
            .ok_or("Nachricht nicht im Cache")?;
        let raw = self.raw(account_id, folder, id).await?;
        let summary = self.db(account_id)?.lock().unwrap().summary(account_id, folder, id).map_err(err)?.unwrap_or(summary);
        let mut msg = to_message(summary, &raw);
        // Schon übernommene Einladungen tragen die ID des Termins.
        {
            let store = self.stores.local.lock().unwrap();
            for ev in &mut msg.invites {
                ev.id = store.event_by_uid(&ev.uid).map_err(err)?.unwrap_or(0);
            }
        }
        Ok((msg, raw))
    }

    // ----- Kalender -----

    pub fn events(&self, from: i64, to: i64) -> R<Vec<mail_core::CalEvent>> {
        self.stores.local.lock().unwrap().events(from, to).map_err(err)
    }

    pub fn save_event(&self, e: &mail_core::CalEvent) -> R<i64> {
        let mut e = e.clone();
        e.title = e.title.trim().to_string();
        if e.title.is_empty() {
            e.title = "(ohne Titel)".into();
        }
        if e.end <= e.start {
            return Err("Das Ende muss nach dem Beginn liegen".into());
        }
        self.stores.local.lock().unwrap().save_event(&e).map_err(err)
    }

    pub fn delete_event(&self, id: i64) -> R<()> {
        self.stores.local.lock().unwrap().delete_event(id).map_err(err)
    }

    /// Rohinhalt aus dem Cache oder vom Server.
    pub async fn raw(&self, account_id: &str, folder: &str, id: &str) -> R<Vec<u8>> {
        if folder == OUTBOX_FOLDER {
            let n = id.strip_prefix("outbox:").and_then(|n| n.parse().ok()).ok_or("Ungültiger Postausgang-Eintrag")?;
            return self.outbox_raw(account_id, n);
        }
        let cached = self.db(account_id)?.lock().unwrap().body(account_id, folder, id).map_err(err)?;
        match cached {
            Some(raw) => Ok(raw),
            None => self.download_body(account_id, folder, id).await,
        }
    }

    /// Ein Anhang: Name, MIME-Typ, Inhalt.
    pub async fn attachment(&self, account_id: &str, folder: &str, id: &str, part: u32) -> R<(String, String, Vec<u8>)> {
        let raw = self.raw(account_id, folder, id).await?;
        mail_core::parse::attachment_data(&raw, part).ok_or_else(|| "Anhang nicht gefunden".to_string())
    }

    async fn download_body(&self, account_id: &str, folder: &str, id: &str) -> R<Vec<u8>> {
        self.download_body_on(account_id, folder, id, Lane::User).await
    }

    async fn download_body_on(&self, account_id: &str, folder: &str, id: &str, lane: Lane) -> R<Vec<u8>> {
        let (f, i) = (folder.to_string(), id.to_string());
        let raw = self
            .with_backend_on(account_id, lane, (lane == Lane::Background).then_some(SYNC_TIMEOUT), |b| {
                let (f, i) = (f.clone(), i.clone());
                Box::pin(async move { b.fetch_raw(&f, &i).await })
            })
            .await?;
        let parsed = parse_body(&raw).unwrap_or_default();
        self.db(account_id)?
            .lock()
            .unwrap()
            .put_body(account_id, folder, id, &raw, &parsed.preview, parsed.has_attachments)
            .map_err(err)?;
        Ok(raw)
    }

    pub async fn set_seen(&self, account_id: &str, folder: &str, id: &str, seen: bool) -> R<()> {
        self.db(account_id)?.lock().unwrap().set_seen(account_id, folder, id, seen).map_err(err)?;
        let (f, i) = (folder.to_string(), id.to_string());
        let r = self
            .with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                let (f, i) = (f.clone(), i.clone());
                Box::pin(async move { b.set_seen(&f, &i, seen).await })
            })
            .await;
        self.defer(account_id, Pending::Seen { folder: folder.into(), id: id.into(), on: seen }, r)
    }

    pub async fn set_flagged(&self, account_id: &str, folder: &str, id: &str, flagged: bool) -> R<()> {
        self.db(account_id)?.lock().unwrap().set_flagged(account_id, folder, id, flagged).map_err(err)?;
        let (f, i) = (folder.to_string(), id.to_string());
        let r = self
            .with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                let (f, i) = (f.clone(), i.clone());
                Box::pin(async move { b.set_flagged(&f, &i, flagged).await })
            })
            .await;
        self.defer(account_id, Pending::Flagged { folder: folder.into(), id: id.into(), on: flagged }, r)
    }

    /// Tag (IMAP-Schlüsselwort) setzen oder entfernen: erst auf dem Server,
    /// damit eine Ablehnung (Server ohne Schlüsselwörter) nicht nur lokal gilt.
    /// Gibt `true` zurück, wenn der Tag nur lokal gespeichert wurde (Server kann keine Tags).
    pub async fn set_keyword(&self, account_id: &str, folder: &str, id: &str, keyword: &str, on: bool) -> R<bool> {
        if !mail_core::valid_keyword(keyword) {
            return Err(format!("Ungültiger Tag: {keyword}"));
        }
        let (f, i, k) = (folder.to_string(), id.to_string(), keyword.to_string());
        // Kann der Server keine Tags speichern (Outlook.com, POP3), bleibt der Tag lokal.
        let on_server = self
            .with_backend(account_id, |b| {
                let (f, i, k) = (f.clone(), i.clone(), k.clone());
                Box::pin(async move {
                    match b.set_keyword(&f, &i, &k, on).await {
                        Ok(()) => Ok(true),
                        Err(MailError::NotImplemented(_)) => Ok(false),
                        Err(e) => Err(e),
                    }
                })
            })
            .await?;
        let db = self.db(account_id)?;
        let mut db = db.lock().unwrap();
        if on_server {
            db.set_keyword(account_id, folder, id, keyword, on).map_err(err)?;
        }
        // Entfernen immer auch lokal, falls der Tag früher nur hier lag.
        if !on_server || !on {
            db.set_local_tag(account_id, folder, id, keyword, on).map_err(err)?;
        }
        Ok(!on_server)
    }

    /// Alle Nachrichten eines Ordners als gelesen markieren, lokal sofort und auf dem Server.
    pub async fn mark_folder_seen(&self, account_id: &str, folder: &str) -> R<()> {
        self.db(account_id)?.lock().unwrap().set_folder_seen(account_id, folder).map_err(err)?;
        let f = folder.to_string();
        let r = self
            .with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                let f = f.clone();
                Box::pin(async move { b.mark_folder_seen(&f).await })
            })
            .await;
        self.defer(account_id, Pending::FolderSeen { folder: folder.into() }, r)
    }

    /// Papierkorb oder Junk-Ordner endgültig leeren. Andere Ordner lehnt die Engine ab.
    /// Erst der Server, dann der Cache: scheitert der Server, bleibt lokal alles stehen.
    pub async fn empty_folder(&self, account_id: &str, folder: &str) -> R<()> {
        let role = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.path == folder).map(|f| f.role);
        if !matches!(role, Some(FolderRole::Trash | FolderRole::Junk)) {
            return Err("Nur „Gelöschte Elemente“ und „Junk-E-Mail“ können geleert werden".into());
        }
        let f = folder.to_string();
        self.with_backend(account_id, |b| {
            let f = f.clone();
            Box::pin(async move { b.empty_folder(&f).await })
        })
        .await?;
        self.db(account_id)?.lock().unwrap().clear_folder(account_id, folder).map_err(err)
    }

    /// Verschiebt in „Gelöschte Elemente“; dort oder ohne Papierkorb endgültig.
    /// Lokal sofort weg; lehnt der Server ab, steht sie gleich wieder im Ordner.
    pub async fn delete(&self, account_id: &str, folder: &str, id: &str) -> R<Moved> {
        let trash = {
            let db = self.db(account_id)?;
        let store = db.lock().unwrap();
            store.folders(account_id).map_err(err)?.into_iter().find(|f| f.role == FolderRole::Trash).map(|f| f.path)
        };
        // Aus dem Papierkorb (oder ohne Papierkorb) wird endgültig gelöscht: dann kein Rückgängig.
        let target = trash.clone().filter(|t| t != folder);
        let undo = match &target {
            Some(t) => self.undo_info(account_id, folder, id, t).await,
            None => None,
        };
        let taken = self.take_local(account_id, folder, id, target.as_deref())?;
        let (f, i) = (folder.to_string(), id.to_string());
        let r = self
            .with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                let (f, i, t) = (f.clone(), i.clone(), trash.clone());
                Box::pin(async move { b.delete(&f, &i, t.as_deref()).await })
            })
            .await;
        let r = self.defer(account_id, Pending::Delete { folder: folder.into(), id: id.into(), trash }, r);
        self.settle_local(account_id, folder, id, target.as_deref(), taken, r)?;
        Ok(Moved { target, undo })
    }

    /// Angaben zum Rückgängigmachen; `None`, wenn die Nachricht keine `Message-ID` hat.
    /// Erst aus dem lokalen Speicher, sonst nur den Kopf vom Server.
    async fn undo_info(&self, account_id: &str, folder: &str, id: &str, target: &str) -> Option<UndoMove> {
        let cached = self.db(account_id).ok()?.lock().unwrap().body(account_id, folder, id).ok().flatten();
        let mid = match cached.as_deref().and_then(mail_core::parse::message_id) {
            Some(m) => Some(m),
            None => {
                let (f, i) = (folder.to_string(), id.to_string());
                self.with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                    let (f, i) = (f.clone(), i.clone());
                    Box::pin(async move { b.message_id(&f, &i).await })
                })
                .await
                .ok()
                .flatten()
            }
        }?;
        Some(UndoMove { account_id: account_id.into(), folder: folder.into(), target: target.into(), message_id: mid })
    }

    /// Holt eine verschobene Nachricht zurück in ihren alten Ordner.
    pub async fn undo_move(&self, u: &UndoMove) -> R<()> {
        let (t, mid) = (u.target.clone(), u.message_id.clone());
        let ids = self
            .with_backend(&u.account_id, |b| {
                let (t, mid) = (t.clone(), mid.clone());
                Box::pin(async move { b.find_by_header(&t, "Message-ID", &mid).await })
            })
            .await?;
        let id = ids.last().ok_or("Die Nachricht wurde im Zielordner nicht mehr gefunden")?;
        self.move_message(&u.account_id, &u.target, id, &u.folder).await
    }

    /// Pfad des Ordners mit der Rolle `role`, falls vorhanden.
    fn role_path(&self, account_id: &str, role: FolderRole) -> R<Option<String>> {
        let db = self.db(account_id)?;
        let store = db.lock().unwrap();
        Ok(store.folders(account_id).map_err(err)?.into_iter().find(|f| f.role == role).map(|f| f.path))
    }

    /// Verschiebt eine Nachricht. Lokal sofort weg; der Zielordner holt sie beim nächsten Abgleich.
    pub async fn move_message(&self, account_id: &str, folder: &str, id: &str, target: &str) -> R<()> {
        if folder == target {
            return Ok(());
        }
        let taken = self.take_local(account_id, folder, id, Some(target))?;
        let (f, i, t) = (folder.to_string(), id.to_string(), target.to_string());
        let r = self
            .with_backend_on(account_id, Lane::User, Some(QUICK_TIMEOUT), |b| {
                let (f, i, t) = (f.clone(), i.clone(), t.clone());
                Box::pin(async move { b.move_message(&f, &i, &t).await })
            })
            .await;
        let r = self.defer(account_id, Pending::Move { folder: folder.into(), id: id.into(), target: target.into() }, r);
        self.settle_local(account_id, folder, id, Some(target), taken, r)
    }

    /// Nimmt eine Mail lokal aus ihrem Ordner und passt die Zähler beider Ordner an. Gibt sie
    /// samt Inhalt zurück, damit `settle_local` sie bei einer Ablehnung wieder einsetzen kann.
    fn take_local(&self, account_id: &str, folder: &str, id: &str, target: Option<&str>) -> R<Option<Taken>> {
        let db = self.db(account_id)?;
        let mut store = db.lock().unwrap();
        let taken = store.summary(account_id, folder, id).map_err(err)?.map(|summary| Taken {
            summary,
            body: store.body(account_id, folder, id).ok().flatten(),
        });
        self.gone.lock().unwrap().insert((account_id.into(), folder.into(), id.into()));
        if store.delete_message(account_id, folder, id).map_err(err)? {
            if let Some(t) = target {
                let _ = store.adjust_total(account_id, t, 1);
            }
        }
        Ok(taken)
    }

    /// Hat der Server das Verschieben oder Löschen abgelehnt, kommt die Mail lokal zurück. Der
    /// Abgleich fragt nur nach neueren Mails und würde sie sonst nicht wieder anzeigen.
    fn settle_local(&self, account_id: &str, folder: &str, id: &str, target: Option<&str>, taken: Option<Taken>, r: R<()>) -> R<()> {
        if r.is_err() {
            let db = self.db(account_id)?;
            let mut store = db.lock().unwrap();
            self.gone.lock().unwrap().remove(&(account_id.into(), folder.into(), id.into()));
            if let Some(Taken { summary, body }) = taken {
                store.upsert(std::slice::from_ref(&summary)).map_err(err)?;
                if let Some(raw) = body {
                    store.put_body(account_id, folder, id, &raw, &summary.preview, summary.has_attachments).map_err(err)?;
                }
                let _ = store.adjust_total(account_id, folder, 1);
                if let Some(t) = target {
                    let _ = store.adjust_total(account_id, t, -1);
                }
            }
        }
        r
    }

    pub async fn copy_message(&self, account_id: &str, folder: &str, id: &str, target: &str) -> R<()> {
        let (f, i, t) = (folder.to_string(), id.to_string(), target.to_string());
        self.with_backend(account_id, |b| {
            let (f, i, t) = (f.clone(), i.clone(), t.clone());
            Box::pin(async move { b.copy_message(&f, &i, &t).await })
        })
        .await
    }

    /// In den Junk-Ordner; liegt sie schon dort, zurück in den Posteingang („Kein Junk“).
    pub async fn junk(&self, account_id: &str, folder: &str, id: &str) -> R<Moved> {
        let junk = self.role_path(account_id, FolderRole::Junk)?.ok_or("Dieses Konto hat keinen Junk-Ordner")?;
        let target = if folder == junk {
            self.role_path(account_id, FolderRole::Inbox)?.ok_or("Kein Posteingang gefunden")?
        } else {
            junk
        };
        self.move_with_undo(account_id, folder, id, &target).await
    }

    /// Verschieben und dabei die Angaben fürs Rückgängigmachen merken.
    pub async fn move_with_undo(&self, account_id: &str, folder: &str, id: &str, target: &str) -> R<Moved> {
        let undo = if folder == target { None } else { self.undo_info(account_id, folder, id, target).await };
        self.move_message(account_id, folder, id, target).await?;
        Ok(Moved { target: Some(target.to_string()), undo })
    }

    /// Archivieren: in den Archiv-Ordner (bei Gmail „Alle Nachrichten“).
    /// Gibt es keinen, wird „Archiv“ auf der obersten Ebene angelegt.
    /// Gibt den Pfad des Archivs zurück.
    pub async fn archive(&self, account_id: &str, folder: &str, id: &str) -> R<Moved> {
        let target = match self.role_path(account_id, FolderRole::Archive)? {
            Some(p) => p,
            None => {
                let existing = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.name == "Archiv");
                match existing {
                    Some(f) => f.path,
                    None => self.create_folder(account_id, None, "Archiv").await?,
                }
            }
        };
        if target == folder {
            return Err("Die Nachricht liegt schon im Archiv".into());
        }
        self.move_with_undo(account_id, folder, id, &target).await
    }

    /// Ordnerliste neu vom Server holen (nach Anlegen, Umbenennen, Löschen).
    async fn refresh_folders(&self, account_id: &str) -> R<Vec<Folder>> {
        let folders = self.with_backend(account_id, |b| Box::pin(async move { b.list_folders().await })).await?;
        self.db(account_id)?.lock().unwrap().replace_folders(account_id, &folders).map_err(err)?;
        Ok(folders)
    }

    /// Baut den Serverpfad aus Elternordner und angezeigtem Namen.
    fn folder_path(&self, account_id: &str, parent: Option<&str>, name: &str) -> R<String> {
        let name = name.trim();
        let folders = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?;
        let delim = parent
            .and_then(|p| folders.iter().find(|f| f.path == p))
            .or_else(|| folders.first())
            .and_then(|f| f.delimiter.clone())
            .unwrap_or_else(|| "/".into());
        if name.is_empty() {
            return Err("Bitte einen Ordnernamen eingeben".into());
        }
        if name.contains(delim.as_str()) {
            return Err(format!("Der Name darf kein „{delim}“ enthalten"));
        }
        let leaf = mail_imap::encode_utf7_imap(name);
        let path = match parent {
            Some(p) if !p.is_empty() => format!("{p}{delim}{leaf}"),
            _ => leaf,
        };
        if folders.iter().any(|f| f.path == path) {
            return Err(format!("Ein Ordner „{name}“ ist dort schon vorhanden"));
        }
        Ok(path)
    }

    pub async fn create_folder(&self, account_id: &str, parent: Option<&str>, name: &str) -> R<String> {
        let path = self.folder_path(account_id, parent, name)?;
        let p = path.clone();
        self.with_backend(account_id, |b| {
            let p = p.clone();
            Box::pin(async move { b.create_folder(&p).await })
        })
        .await?;
        // Nur den neuen Ordner lokal eintragen statt die ganze Liste mit STATUS je Ordner
        // neu abzufragen (das dauerte bei vielen Ordnern mehrere Sekunden).
        let delimiter = self.folder_delimiter(account_id, parent)?;
        let folder = Folder {
            account_id: account_id.to_string(),
            path: path.clone(),
            name: name.trim().to_string(),
            role: FolderRole::Other,
            unread: 0,
            total: 0,
            delimiter,
        };
        self.db(account_id)?.lock().unwrap().add_folder(&folder).map_err(err)?;
        Ok(path)
    }

    fn folder_delimiter(&self, account_id: &str, parent: Option<&str>) -> R<Option<String>> {
        let folders = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?;
        Ok(parent.and_then(|p| folders.iter().find(|f| f.path == p)).or_else(|| folders.first()).and_then(|f| f.delimiter.clone()))
    }

    /// Umbenennen und/oder unter einen anderen Elternordner verschieben.
    pub async fn rename_folder(&self, account_id: &str, path: &str, parent: Option<&str>, name: &str) -> R<String> {
        let folder = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.path == path);
        let folder = folder.ok_or("Ordner nicht gefunden")?;
        if folder.role == FolderRole::Inbox {
            return Err("Der Posteingang kann nicht umbenannt werden".into());
        }
        if let Some(p) = parent {
            let d = folder.delimiter.clone().unwrap_or_else(|| "/".into());
            if p == path || p.starts_with(&format!("{path}{d}")) {
                return Err("Ein Ordner kann nicht in sich selbst verschoben werden".into());
            }
        }
        let to = self.folder_path(account_id, parent, name)?;
        let (from, t) = (path.to_string(), to.clone());
        self.with_backend(account_id, |b| {
            let (from, t) = (from.clone(), t.clone());
            Box::pin(async move { b.rename_folder(&from, &t).await })
        })
        .await?;
        self.refresh_folders(account_id).await?;
        Ok(to)
    }

    /// Löscht einen eigenen Ordner samt Inhalt (keine Sonderordner).
    pub async fn delete_folder(&self, account_id: &str, path: &str) -> R<()> {
        let folders = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?;
        let folder = folders.iter().find(|f| f.path == path).ok_or("Ordner nicht gefunden")?;
        if folder.role != FolderRole::Other {
            return Err("Sonderordner wie Posteingang oder Papierkorb können nicht gelöscht werden".into());
        }
        // Unterordner zuerst, die tiefsten vorneweg; IMAP löscht sie nicht mit.
        let delim = folder.delimiter.clone().unwrap_or_else(|| "/".into());
        let prefix = format!("{path}{delim}");
        if folders.iter().any(|f| f.path.starts_with(&prefix) && f.role != FolderRole::Other) {
            return Err("Der Ordner enthält einen Sonderordner und kann nicht gelöscht werden".into());
        }
        let mut doomed: Vec<String> = folders.iter().filter(|f| f.path.starts_with(&prefix)).map(|f| f.path.clone()).collect();
        doomed.sort_by_key(|p| std::cmp::Reverse(p.len()));
        doomed.push(path.to_string());
        let result = self
            .with_backend(account_id, |b| {
                let doomed = doomed.clone();
                Box::pin(async move {
                    for p in &doomed {
                        b.delete_folder(p).await?;
                    }
                    Ok(())
                })
            })
            .await;
        if result.is_ok() {
            // Gelöschte Ordner lokal austragen, ohne die ganze Liste neu abzufragen.
            self.db(account_id)?.lock().unwrap().remove_folders(account_id, &doomed).map_err(err)?;
        } else {
            // Teilweise gelöscht: den tatsächlichen Stand vom Server holen.
            self.refresh_folders(account_id).await?;
        }
        result
    }

    pub fn drafts_path(&self, account_id: &str) -> R<String> {
        let db = self.db(account_id)?;
        let store = db.lock().unwrap();
        let folders = store.folders(account_id).map_err(err)?;
        folders
            .into_iter()
            .find(|f| f.role == FolderRole::Drafts)
            .map(|f| f.path)
            .ok_or_else(|| "Dieses Konto hat keinen Ordner „Entwürfe“".to_string())
    }

    /// Speichert einen Entwurf im Entwürfe-Ordner des Servers und ersetzt dabei
    /// die vorige Fassung (erkannt an `draft_id`) sowie optional eine
    /// geöffnete fremde Fassung `replace_id` im Entwürfe-Ordner.
    pub async fn save_draft(&self, account_id: &str, draft: Draft, draft_id: &str, replace_id: Option<String>) -> R<String> {
        let account = self.account(account_id)?;
        let path = self.drafts_path(account_id)?;
        let from = sender(&account, &draft)?;
        let raw = mail_smtp::build_draft(&from, &draft, draft_id).map_err(err)?;
        let (p, id) = (path.clone(), draft_id.to_string());
        let known = self.known_draft(account_id, draft_id);
        let (replaced, stored) = self
            .with_backend(account_id, |b| {
                let (p, id, raw, extra, known) = (p.clone(), id.clone(), raw.clone(), replace_id.clone(), known.clone());
                Box::pin(async move {
                    let old = draft_versions(b.as_mut(), &p, &id, extra, known).await?;
                    let uid = b.store_draft(&p, &raw, &old).await?;
                    let validity = b.uid_validity(&p).await.unwrap_or(None);
                    Ok((old.len(), uid.map(|u| (u, validity))))
                })
            })
            .await?;
        {
            let key = (account_id.to_string(), draft_id.to_string());
            let mut drafts = self.drafts.lock().unwrap();
            match stored {
                Some(s) => drafts.insert(key, s),
                None => drafts.remove(&key),
            };
        }
        // Zähler „[n]“ der Entwürfe gleich anpassen: eine neue Fassung, die alten sind weg.
        let _ = self.db(account_id)?.lock().unwrap().adjust_total(account_id, &path, 1 - replaced as i64);
        Ok(path)
    }

    fn known_draft(&self, account_id: &str, draft_id: &str) -> Option<DraftUid> {
        self.drafts.lock().unwrap().get(&(account_id.to_string(), draft_id.to_string())).cloned()
    }

    /// Zählt einen Entwurf sofort ab, bevor er auf dem Server gelöscht ist: Das Löschen dort
    /// kann Sekunden dauern, der Zähler soll aber gleich stimmen.
    pub fn draft_leaving(&self, account_id: &str) {
        self.adjust_drafts(account_id, -1);
    }

    fn adjust_drafts(&self, account_id: &str, delta: i64) {
        if let (Ok(path), Ok(db)) = (self.drafts_path(account_id), self.db(account_id)) {
            let _ = db.lock().unwrap().adjust_total(account_id, &path, delta);
        }
    }

    /// Entfernt alle Fassungen eines Entwurfs (nach dem Senden oder beim Verwerfen). Vorher
    /// muss `draft_leaving` ihn abgezählt haben; das wird hier durch die echte Zahl ersetzt.
    pub async fn discard_draft(&self, account_id: &str, draft_id: &str, replace_id: Option<String>) -> R<()> {
        let result = self.discard_draft_on_server(account_id, draft_id, replace_id).await;
        if result.is_err() {
            // Der Entwurf liegt noch da.
            self.adjust_drafts(account_id, 1);
        }
        result
    }

    async fn discard_draft_on_server(&self, account_id: &str, draft_id: &str, replace_id: Option<String>) -> R<()> {
        let Ok(path) = self.drafts_path(account_id) else { return Ok(()) };
        let (p, id) = (path.clone(), draft_id.to_string());
        let known = self.known_draft(account_id, draft_id);
        let ids = self
            .with_backend(account_id, |b| {
                let (p, id, extra, known) = (p.clone(), id.clone(), replace_id.clone(), known.clone());
                Box::pin(async move {
                    let old = draft_versions(b.as_mut(), &p, &id, extra, known).await?;
                    b.expunge(&p, &old).await?;
                    Ok(old)
                })
            })
            .await?;
        self.drafts.lock().unwrap().remove(&(account_id.to_string(), draft_id.to_string()));
        if ids.is_empty() {
            return Err("Auf dem Server war keine Fassung des Entwurfs zu finden. Liegt er noch in „Entwürfe“, lösche ihn bitte dort.".into());
        }
        let db = self.db(account_id)?;
        let mut store = db.lock().unwrap();
        // delete_message senkt den Zähler für Fassungen im Cache selbst; für die übrigen
        // (gerade erst gespeichert, noch nicht abgeglichen) hier nachziehen.
        let mut uncached = 0;
        self.gone.lock().unwrap().extend(ids.iter().map(|i| (account_id.to_string(), path.clone(), i.clone())));
        for i in &ids {
            if !store.delete_message(account_id, &path, i).unwrap_or(true) {
                uncached += 1;
            }
        }
        // Eine Fassung hat `draft_leaving` schon abgezählt.
        let _ = store.adjust_total(account_id, &path, 1 - uncached);
        Ok(())
    }

    /// Legt eine Nachricht sofort in den Postausgang (wie andere Mailprogramme), damit der
    /// Editor gleich schließen kann. Gesendet wird danach mit `deliver_queued`.
    /// Gibt die Nummer des Eintrags zurück.
    /// `send_at`: frühester Sendezeitpunkt (Unix-Sekunden), 0 = sofort.
    pub fn queue(&self, account_id: &str, draft: &Draft, send_at: i64) -> R<i64> {
        let account = self.account(account_id)?;
        if account.outgoing.host.trim().is_empty() {
            return Err("Für dieses Konto ist kein Postausgangsserver eingetragen".into());
        }
        let from = sender(&account, draft)?;
        let built = mail_smtp::build_message(&from, draft).map_err(err)?;
        self.db(account_id)?
            .lock()
            .unwrap()
            .outbox_add(&built.from, &built.recipients, &draft.subject, &built.raw, send_at)
            .map_err(err)
    }

    /// Sendet einen gerade in den Postausgang gelegten Eintrag im Hintergrund. Klappt es,
    /// verschwindet er aus dem Postausgang; ohne Verbindung wartet er auf den nächsten
    /// Abgleich; abgelehnte Mails bleiben mit Fehlermeldung liegen.
    pub async fn deliver_queued(&self, account_id: &str, id: i64, notify: &dyn Notify) {
        // Zurückgeholt („Rückgängig“ oder im Editor), schon in Arbeit oder noch nicht an der Reihe: liegen lassen.
        let Some(claim) = self.claim(account_id, id, false).filter(|_| self.is_due(account_id, id)) else { return };
        match self.submit(account_id, claim).await {
            Ok(Some(raw)) => {
                notify.outbox(account_id);
                if let Some(w) = self.file_sent(account_id, raw).await {
                    notify.error(account_id, &w);
                }
                return;
            }
            // Schon weg, oder ohne Verbindung: Der Eintrag geht beim nächsten Abgleich raus.
            Ok(None) | Err(Delivery::Offline(_)) => {}
            Err(Delivery::MaybeSent(e)) => notify.error(account_id, &e),
            Err(Delivery::Failed(e)) => {
                notify.error(account_id, &format!("Senden fehlgeschlagen, die Nachricht liegt im Postausgang: {e}"));
            }
        }
        notify.outbox(account_id);
    }

    /// Reserviert einen Postausgang-Eintrag zum Senden. Alle Wege (sofort, geplant, beim
    /// Abgleich, „Jetzt senden“) gehen hier durch, damit eine Mail nie doppelt rausgeht.
    /// `None`, wenn er schon gesendet wird oder zurückgehalten ist (außer mit `held_too`).
    fn claim(&self, account_id: &str, id: i64, held_too: bool) -> Option<Claim<'_>> {
        let key = (account_id.to_string(), id);
        // Erst `held`, dann `sending`, beide zugleich gehalten (wie in `undo_send`): So kann
        // „Rückgängig“ nicht zwischen Prüfung und Reservierung geraten.
        let held = self.held.lock().unwrap();
        if !held_too && held.contains(&key) {
            return None;
        }
        // Erst hier ein `Claim` bauen: Schon das Verwerfen eines abgelehnten gäbe die fremde
        // Reservierung frei.
        let free = self.sending.lock().unwrap().insert(key.clone());
        if free { Some(Claim { engine: self, key }) } else { None }
    }

    /// Übergibt einen reservierten Eintrag an den Postausgangsserver und nimmt ihn sofort danach
    /// aus dem Postausgang. Das Ablegen in „Gesendete Elemente“ folgt erst dann (`file_sent`):
    /// Wird die App dazwischen beendet, geht die Mail beim nächsten Start nicht noch einmal raus.
    /// Gibt den Rohinhalt zurück; `None`, wenn es den Eintrag nicht mehr gibt. Fehler stehen
    /// danach auch am Eintrag.
    async fn submit(&self, account_id: &str, claim: Claim<'_>) -> std::result::Result<Option<Vec<u8>>, Delivery> {
        let id = claim.key.1;
        let db = self.db(account_id).map_err(Delivery::Failed)?;
        let item = db.lock().unwrap().outbox_message(id).map_err(|e| Delivery::Failed(err(e)))?;
        let Some((from, recipients, raw)) = item else { return Ok(None) };
        let result = self.transmit(account_id, &from, &recipients, &raw).await;
        let mut store = db.lock().unwrap();
        match result {
            Ok(()) => {
                // Für den Empfänger-Verlauf: Hier stehen die echten Adressen. Die Kopie unter
                // „Gesendet“ kommt später und kann vom Server umgeschrieben sein.
                let _ = store.remember_recipients(&named_recipients(&recipients, &raw), chrono::Utc::now().timestamp());
                if store.outbox_remove(id).is_err() {
                    // Gesendet, aber der Eintrag lässt sich nicht entfernen: Reservierung behalten,
                    // damit er bis zum Programmende nicht erneut gesendet wird.
                    let _ = store.outbox_stop(id, "Gesendet, der Eintrag ließ sich aber nicht entfernen.");
                    std::mem::forget(claim);
                    return Ok(Some(raw));
                }
                // Erst den Speicher freigeben: `undo_send` nimmt die Schlösser andersherum.
                drop(store);
                self.held.lock().unwrap().remove(&claim.key);
                Ok(Some(raw))
            }
            Err(Delivery::MaybeSent(e)) => {
                let note = maybe_sent_note(&e);
                if store.outbox_stop(id, &note).is_err() {
                    std::mem::forget(claim);
                }
                Err(Delivery::MaybeSent(note))
            }
            Err(Delivery::Failed(e)) => {
                let _ = store.outbox_failed(id, &e);
                Err(Delivery::Failed(e))
            }
            Err(e) => Err(e),
        }
    }

    /// Nur der SMTP-Versand.
    async fn transmit(&self, account_id: &str, from: &str, recipients: &[String], raw: &[u8]) -> std::result::Result<(), Delivery> {
        let account = self.account(account_id).map_err(Delivery::Failed)?;
        // Bei OAuth scheitert ohne Netz schon das Erneuern des Zugriffstokens: Das ist „offline“
        // und kein abgelehnter Versuch.
        let credentials = self
            .credentials(&account)
            .await
            .map_err(|e| if offline::is_offline(&e) { Delivery::Offline(e) } else { Delivery::Failed(e) })?;
        match (self.sender)(account.outgoing.clone(), credentials).send(from, recipients, raw).await {
            Ok(()) => Ok(()),
            Err(MailError::Connection(e)) => Err(Delivery::Offline(e)),
            Err(e @ MailError::MaybeSent(_)) => Err(Delivery::MaybeSent(err(e))),
            Err(e) => Err(Delivery::Failed(err(e))),
        }
    }

    /// Legt eine gesendete Mail in „Gesendete Elemente“ ab. Die Mail ist hier schon draußen,
    /// deshalb gibt es bei Fehlern nur eine Warnung.
    async fn file_sent(&self, account_id: &str, raw: Vec<u8>) -> Option<String> {
        let account = self.account(account_id).ok()?;
        // Gmail legt gesendete Mails selbst ab; sonst per IMAP APPEND.
        let server_saves = matches!(&account.incoming, IncomingConfig::Imap(s) if s.host.eq_ignore_ascii_case("imap.gmail.com"));
        if server_saves || !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return None;
        }
        let sent = match self.role_path(account_id, FolderRole::Sent) {
            Ok(Some(p)) => p,
            Ok(None) => return Some("Gesendet, aber auf dem Server gibt es keinen Ordner „Gesendete Elemente“.".into()),
            Err(e) => return Some(format!("Gesendet, aber nicht in „Gesendete Elemente“ abgelegt: {e}")),
        };
        let result = self
            .with_backend_on(account_id, Lane::User, Some(APPEND_TIMEOUT), |b| {
                let (p, r) = (sent.clone(), raw.clone());
                Box::pin(async move { b.append(&p, &r, true).await })
            })
            .await;
        if result.is_ok() {
            if let Ok(db) = self.db(account_id) {
                let _ = db.lock().unwrap().adjust_total(account_id, &sent, 1);
            }
        }
        result.err().map(|e| format!("Gesendet, aber nicht in „Gesendete Elemente“ abgelegt: {e}"))
    }

    /// Ist ein Eintrag fällig (kein Sendezeitpunkt oder schon erreicht)?
    fn is_due(&self, account_id: &str, id: i64) -> bool {
        let now = chrono::Utc::now().timestamp();
        self.outbox(account_id).ok().and_then(|l| l.into_iter().find(|i| i.id == id)).is_some_and(|i| i.send_at <= now)
    }

    /// Fällige Einträge mit Sendezeitpunkt aller Konten senden (für „Senden rückgängig“ und
    /// „Später senden“, auch nach einem Neustart). Läuft alle paar Sekunden.
    pub async fn send_due(&self, notify: &dyn Notify) {
        let now = chrono::Utc::now().timestamp();
        for acc in self.accounts() {
            let Ok(items) = self.outbox(&acc.id) else { continue };
            for item in items.into_iter().filter(|i| i.send_at > 0 && i.send_at <= now && i.attempts < 3) {
                self.deliver_queued(&acc.id, item.id, notify).await;
            }
        }
    }

    /// „Rückgängig“: Eintrag festhalten, damit er nicht gesendet wird. Fehler, wenn er gerade
    /// rausgeht oder schon weg ist.
    pub fn undo_send(&self, account_id: &str, id: i64) -> R<()> {
        let key = (account_id.to_string(), id);
        let mut held = self.held.lock().unwrap();
        if self.sending.lock().unwrap().contains(&key) {
            return Err("Die Nachricht wird gerade gesendet.".into());
        }
        if !self.outbox(account_id)?.iter().any(|i| i.id == id) {
            return Err("Die Nachricht ist schon gesendet.".into());
        }
        held.insert(key);
        Ok(())
    }

    /// Sendezeitpunkt eines wartenden Eintrags ändern (Unix-Sekunden, 0 = sofort).
    pub fn outbox_schedule(&self, account_id: &str, id: i64, send_at: i64) -> R<()> {
        // Reservieren, damit die Mail nicht gerade währenddessen rausgeht.
        let _claim = self.claim(account_id, id, true).ok_or("Die Nachricht wird gerade gesendet.")?;
        if !self.db(account_id)?.lock().unwrap().outbox_schedule(id, send_at).map_err(err)? {
            return Err("Die Nachricht ist schon gesendet.".into());
        }
        Ok(())
    }

    /// Wartende Mails eines Kontos.
    pub fn outbox(&self, account_id: &str) -> R<Vec<mail_store::OutboxItem>> {
        self.db(account_id)?.lock().unwrap().outbox().map_err(err)
    }

    /// Rohinhalt eines wartenden Eintrags (zum Anzeigen oder Weiterbearbeiten).
    pub fn outbox_raw(&self, account_id: &str, id: i64) -> R<Vec<u8>> {
        let item = self.db(account_id)?.lock().unwrap().outbox_message(id).map_err(err)?;
        item.map(|(_, _, raw)| raw).ok_or_else(|| "Nachricht nicht mehr im Postausgang".to_string())
    }

    pub fn outbox_remove(&self, account_id: &str, id: i64) -> R<()> {
        self.held.lock().unwrap().remove(&(account_id.to_string(), id));
        self.db(account_id)?.lock().unwrap().outbox_remove(id).map_err(err)
    }

    /// Einen einzelnen Eintrag sofort senden („Jetzt senden“ in der Leseansicht).
    pub async fn send_outbox_item(&self, account_id: &str, id: i64) -> R<Option<String>> {
        let claim = self.claim(account_id, id, true).ok_or("Die Nachricht wird gerade gesendet.")?;
        match self.submit(account_id, claim).await {
            Ok(Some(raw)) => Ok(self.file_sent(account_id, raw).await),
            Ok(None) => Err("Nachricht nicht mehr im Postausgang".into()),
            Err(Delivery::Offline(e)) => Err(format!("Noch keine Verbindung zum Postausgangsserver ({e}). Die Nachricht wartet weiter.")),
            Err(Delivery::MaybeSent(e) | Delivery::Failed(e)) => Err(e),
        }
    }

    /// Einen Eintrag zurückhalten, solange er im Editor bearbeitet wird (oder wieder freigeben).
    pub fn outbox_hold(&self, account_id: &str, id: i64, hold: bool) {
        let key = (account_id.to_string(), id);
        let mut held = self.held.lock().unwrap();
        if hold {
            held.insert(key);
        } else {
            held.remove(&key);
        }
    }

    /// Versucht, den Postausgang zu leeren. Ohne Verbindung bleibt alles liegen;
    /// andere Fehler (etwa abgelehnte Empfänger) werden am Eintrag vermerkt.
    /// Gibt die Zahl der gesendeten Mails zurück. Automatisch (`manual == false`)
    /// werden Einträge nach drei abgelehnten Versuchen nicht mehr angefasst, damit
    /// nicht jeder Abgleich dieselbe Fehlermeldung bringt.
    pub async fn flush_outbox(&self, account_id: &str, notify: &dyn Notify, manual: bool) -> R<usize> {
        let items = self.outbox(account_id)?;
        let mut sent = 0;
        let now = chrono::Utc::now().timestamp();
        // Geplante Mails gehen erst zu ihrem Zeitpunkt raus, auch bei „Senden/Empfangen“.
        for item in items.into_iter().filter(|i| (manual || i.attempts < 3) && i.send_at <= now) {
            let Some(claim) = self.claim(account_id, item.id, false) else { continue };
            match self.submit(account_id, claim).await {
                Ok(Some(raw)) => {
                    sent += 1;
                    if let Some(w) = self.file_sent(account_id, raw).await {
                        notify.error(account_id, &w);
                    }
                }
                Ok(None) => {}
                Err(Delivery::Offline(_)) => break,
                Err(Delivery::MaybeSent(e)) => notify.error(account_id, &format!("Postausgang, „{}“: {e}", item.subject)),
                Err(Delivery::Failed(e)) => {
                    notify.error(account_id, &format!("Postausgang: „{}“ ließ sich nicht senden: {e}", item.subject));
                }
            }
        }
        if sent > 0 || !self.outbox(account_id)?.is_empty() {
            notify.outbox(account_id);
        }
        Ok(sent)
    }

    /// Gleicht ein Konto komplett ab: Ordnerliste, dann jeden Ordner, Posteingang zuerst.
    /// Vorher wird der Postausgang gesendet, falls dort etwas wartet.
    pub async fn sync_account(&self, account_id: &str, notify: &dyn Notify) -> R<()> {
        notify.sync(account_id, true);
        let r = self.sync_account_inner(account_id, notify).await;
        notify.sync(account_id, false);
        r
    }

    async fn sync_account_inner(&self, account_id: &str, notify: &dyn Notify) -> R<()> {
        // Offline Erledigtes zuerst zum Server, sonst holt der Abgleich alte Stände zurück.
        self.replay_pending(account_id).await?;
        if let Err(e) = self.flush_outbox(account_id, notify, false).await {
            notify.error(account_id, &e);
        }
        if let Err(e) = self.wake_snoozed(account_id, notify).await {
            notify.error(account_id, &e);
        }
        let folders = self
            .with_backend_on(account_id, Lane::Background, Some(SYNC_TIMEOUT), |b| Box::pin(async move { b.list_folders().await }))
            .await?;
        notify.online(account_id);
        // Neue Postfächer haben oft nur Posteingang und Junk: Gesendet, Entwürfe und Papierkorb
        // legt erst das Mailprogramm an. Dann anlegen und die Liste neu holen.
        let folders = if self.ensure_special_folders(account_id, &folders).await {
            self.with_backend_on(account_id, Lane::Background, Some(SYNC_TIMEOUT), |b| Box::pin(async move { b.list_folders().await }))
                .await?
        } else {
            folders
        };
        self.db(account_id)?.lock().unwrap().replace_folders(account_id, &folders).map_err(err)?;
        notify.changed(Changed { account_id: account_id.into(), folder: None });

        let mut order: Vec<&Folder> = folders.iter().collect();
        order.sort_by_key(|f| f.role != FolderRole::Inbox);
        for folder in order {
            if let Err(e) = self.sync_one(account_id, folder, notify, Lane::Background).await {
                // Netz weg, Anmeldung abgelehnt, Frist verstrichen: Die übrigen Ordner würden
                // genauso scheitern, also einmal für das Konto melden statt je Ordner.
                if status::is_account_wide(status::kind(&e)) {
                    return Err(e);
                }
                notify.folder_error(account_id, &folder.path, &e);
            }
        }

        if let Err(e) = self.auto_empty(account_id, &folders, notify, chrono::Utc::now().timestamp()).await {
            notify.error(account_id, &format!("Automatisches Leeren: {e}"));
        }

        // Vorschau-Texte für die neuesten Nachrichten im Posteingang laden.
        if let Some(inbox) = folders.iter().find(|f| f.role == FolderRole::Inbox) {
            let missing = self.db(account_id)?.lock().unwrap().missing_bodies(account_id, &inbox.path, PREFETCH_BODIES).map_err(err)?;
            for id in &missing {
                if let Err(e) = self.download_body_on(account_id, &inbox.path, id, Lane::Background).await {
                    notify.error(account_id, &e);
                    break;
                }
            }
            if !missing.is_empty() {
                notify.changed(Changed { account_id: account_id.into(), folder: Some(inbox.path.clone()) });
            }
        }
        Ok(())
    }

    /// Löscht in Papierkorb und Junk endgültig, was dort länger als eingestellt liegt. Gezählt wird
    /// ab dem Abgleich, bei dem die Mail dort zum ersten Mal auftaucht, frühestens ab dem
    /// Einschalten. Nur IMAP; bei POP3 gibt es diese Ordner nicht auf dem Server.
    async fn auto_empty(&self, account_id: &str, folders: &[Folder], notify: &dyn Notify, now: i64) -> R<()> {
        let account = self.account(account_id)?;
        if !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return Ok(());
        }
        for folder in folders {
            let days = match folder.role {
                FolderRole::Trash => account.trash_days,
                FolderRole::Junk => account.junk_days,
                _ => continue,
            };
            let db = self.db(account_id)?;
            if days == 0 {
                db.lock().unwrap().forget_lying(account_id, &folder.path, None).map_err(err)?;
                continue;
            }
            let due = db.lock().unwrap().lying_since(account_id, &folder.path, days, now).map_err(err)?;
            for ids in due.chunks(200) {
                self.with_backend_on(account_id, Lane::Background, Some(SYNC_TIMEOUT), |b| {
                    let (p, ids) = (folder.path.clone(), ids.to_vec());
                    Box::pin(async move { b.expunge(&p, &ids).await })
                })
                .await?;
                self.gone.lock().unwrap().extend(ids.iter().map(|i| (account_id.to_string(), folder.path.clone(), i.clone())));
                let mut store = db.lock().unwrap();
                for id in ids {
                    store.delete_message(account_id, &folder.path, id).map_err(err)?;
                }
                store.forget_lying(account_id, &folder.path, Some(ids)).map_err(err)?;
            }
            if !due.is_empty() {
                notify.changed(Changed { account_id: account_id.into(), folder: Some(folder.path.clone()) });
                notify.changed(Changed { account_id: account_id.into(), folder: None });
            }
        }
        Ok(())
    }

    /// Legt auf IMAP-Servern fehlende Sonderordner an („Sent“, „Drafts“, „Trash“), wie es
    /// Outlook und Thunderbird auch tun. Nutzt der Server einen Präfix für alle Ordner
    /// („INBOX.Junk“), kommen die neuen Ordner auch dorthin; lehnt er den Namen ohne Präfix ab,
    /// wird es mit Präfix versucht. Einmal je Konto und Programmstart. `true`, wenn etwas
    /// angelegt wurde.
    async fn ensure_special_folders(&self, account_id: &str, folders: &[Folder]) -> bool {
        let Ok(account) = self.account(account_id) else { return false };
        if !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return false;
        }
        let missing: Vec<&str> = [(FolderRole::Sent, "Sent"), (FolderRole::Drafts, "Drafts"), (FolderRole::Trash, "Trash")]
            .into_iter()
            .filter(|(role, _)| !folders.iter().any(|f| f.role == *role))
            .map(|(_, name)| name)
            .collect();
        if missing.is_empty() || !self.folders_ensured.lock().unwrap().insert(account_id.to_string()) {
            return false;
        }
        let inbox = folders.iter().find(|f| f.role == FolderRole::Inbox);
        let delimiter = inbox.and_then(|f| f.delimiter.clone()).or_else(|| folders.iter().find_map(|f| f.delimiter.clone()));
        let prefix = match (inbox, &delimiter) {
            (Some(i), Some(d)) => Some(format!("{}{d}", i.path)),
            _ => None,
        };
        let uses_prefix = prefix.as_ref().is_some_and(|p| folders.iter().any(|f| f.role != FolderRole::Inbox && f.path.starts_with(p.as_str())));
        let mut created = false;
        for name in missing {
            let mut tries = Vec::new();
            match &prefix {
                Some(p) if uses_prefix => tries.push(format!("{p}{name}")),
                Some(p) => {
                    tries.push(name.to_string());
                    tries.push(format!("{p}{name}"));
                }
                None => tries.push(name.to_string()),
            }
            for path in tries {
                let r = self
                    .with_backend_on(account_id, Lane::Background, Some(SYNC_TIMEOUT), |b| {
                        let p = path.clone();
                        Box::pin(async move { b.create_folder(&p).await })
                    })
                    .await;
                match r {
                    Ok(()) => {
                        created = true;
                        break;
                    }
                    // Gibt es schon (nur nicht in der Liste): trotzdem neu einlesen.
                    Err(e) if e.to_uppercase().contains("ALREADYEXISTS") || e.to_lowercase().contains("already exists") => {
                        created = true;
                        break;
                    }
                    Err(_) => {}
                }
            }
        }
        created
    }

    /// Gleicht einen Ordner ab und meldet Änderungen und neue Mails.
    async fn sync_one(&self, account_id: &str, folder: &Folder, notify: &dyn Notify, lane: Lane) -> R<()> {
        let lock = self.folder_locks.lock().unwrap().entry((account_id.to_string(), folder.path.clone())).or_default().clone();
        let _guard = lock.lock().await;
        let path = folder.path.clone();
        let known = self.db(account_id)?.lock().unwrap().sync_state(account_id, &path).map_err(err)?;
        let had_state = known.is_some();
        let sync = self
            .with_backend_on(account_id, lane, Some(SYNC_TIMEOUT), |b| {
                let p = path.clone();
                Box::pin(async move { b.sync_folder(&p, known).await })
            })
            .await?;
        notify.online(account_id);
        if sync.reset {
            // Neue UIDs: Die alten Merker gälten sonst für fremde Mails.
            self.gone.lock().unwrap().retain(|(a, f, _)| a != account_id || *f != path);
        }
        let mut changed = self.db(account_id)?.lock().unwrap().apply_sync(account_id, &path, &sync).map_err(err)?;
        if !sync.fill_ids.is_empty() && self.fill_gaps(account_id, &path, &sync.fill_ids, notify, lane).await? {
            changed = true;
        }
        if self.backfill_verified(account_id, &path, lane).await {
            changed = true;
        }
        if changed {
            notify.changed(Changed { account_id: account_id.into(), folder: Some(path.clone()) });
        }
        if folder.role == FolderRole::Inbox && had_state && !sync.reset {
            // Blockierte Absender zuerst, dann die Regeln; nur auf wirklich neue Mails,
            // nicht beim ersten Abgleich.
            let (left, blocked) = self.apply_blocked(account_id, &path, sync.new_messages.clone()).await;
            let (left, hits) = self.apply_rules(account_id, &path, left).await;
            let hits = hits + blocked;
            if hits > 0 {
                notify.changed(Changed { account_id: account_id.into(), folder: None });
            }
            let fresh: Vec<MessageSummary> = left.into_iter().filter(|m| !m.seen).collect();
            if !fresh.is_empty() {
                notify.new_mail(account_id, &fresh);
            }
        }
        Ok(())
    }

    /// Trägt für Mails aus älteren Versionen das DMARC-Ergebnis nach (je Abgleich bis zu
    /// 300, neueste zuerst). Bis dahin zeigen sie Initialen statt eines Logos. Was der
    /// Server nicht mehr liefert, gilt als unbestätigt, damit es nicht immer wieder gefragt wird.
    /// Fehler (etwa offline) bleiben folgenlos; der nächste Abgleich versucht es erneut.
    async fn backfill_verified(&self, account_id: &str, path: &str, lane: Lane) -> bool {
        let Ok(db) = self.db(account_id) else { return false };
        let ids = match db.lock().unwrap().unverified(account_id, path, 300) {
            Ok(ids) if !ids.is_empty() => ids,
            _ => return false,
        };
        let p = path.to_string();
        let batch = ids.clone();
        let found = self
            .with_backend_on(account_id, lane, Some(SYNC_TIMEOUT), |b| {
                let (p, batch) = (p.clone(), batch.clone());
                Box::pin(async move { b.fetch_summaries(&p, &batch).await })
            })
            .await;
        let Ok(found) = found else { return false };
        let results: Vec<(String, bool)> = ids
            .iter()
            .map(|id| (id.clone(), found.iter().any(|m| &m.id == id && m.verified == Some(true))))
            .collect();
        db.lock().unwrap().set_verified(account_id, path, &results).is_ok() && results.iter().any(|(_, v)| *v)
    }

    /// Holt Kopfdaten zu Nachrichten aus `ids`, die lokal fehlen, neueste zuerst und in
    /// Paketen. Nach jedem Paket sieht die Oberfläche die neuen Mails und den Fortschritt.
    /// `true`, wenn etwas dazukam.
    async fn fill_gaps(&self, account_id: &str, path: &str, ids: &[String], notify: &dyn Notify, lane: Lane) -> R<bool> {
        const BATCH: usize = 300;
        let (_, local) = self.db(account_id)?.lock().unwrap().oldest_and_ids(account_id, path).map_err(err)?;
        let mut missing: Vec<u32> = {
            let gone = self.gone.lock().unwrap();
            let is_gone = |i: &String| !gone.is_empty() && gone.contains(&(account_id.to_string(), path.to_string(), i.clone()));
            ids.iter().filter(|i| !local.contains(*i) && !is_gone(i)).filter_map(|i| i.parse().ok()).collect()
        };
        if missing.is_empty() {
            return Ok(false);
        }
        missing.sort_unstable_by(|a, b| b.cmp(a));
        let total = missing.len();
        let mut done = 0;
        let mut added = false;
        let progress = |done: usize| notify.progress(Progress { account_id: account_id.into(), folder: path.into(), done, total });
        progress(0);
        for chunk in missing.chunks(BATCH) {
            let batch: Vec<String> = chunk.iter().map(u32::to_string).collect();
            let p = path.to_string();
            let found = self
                .with_backend_on(account_id, lane, Some(SYNC_TIMEOUT), |b| {
                    let (p, batch) = (p.clone(), batch.clone());
                    Box::pin(async move { b.fetch_summaries(&p, &batch).await })
                })
                .await;
            let found = match found {
                Ok(f) => f,
                Err(e) => {
                    progress(total);
                    return Err(e);
                }
            };
            self.db(account_id)?.lock().unwrap().upsert(&found).map_err(err)?;
            done += chunk.len();
            if !found.is_empty() {
                added = true;
                notify.changed(Changed { account_id: account_id.into(), folder: Some(path.into()) });
            }
            progress(done);
        }
        Ok(added)
    }

    /// Einen einzelnen Ordner abgleichen, etwa den gerade angezeigten.
    /// Holt neue Nachrichten und Änderungen an Gelesen/Kennzeichnung vom Server.
    pub async fn sync_folder(&self, account_id: &str, path: &str, notify: &dyn Notify) -> R<()> {
        let folder = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.path == path);
        match folder {
            Some(f) => {
                self.replay_pending(account_id).await?;
                self.sync_one(account_id, &f, notify, Lane::User).await
            }
            None => Ok(()),
        }
    }

    /// Nur den Posteingang abgleichen (nach einer IDLE-Meldung).
    pub async fn sync_inbox(&self, account_id: &str, notify: &dyn Notify) -> R<()> {
        let inbox = self.db(account_id)?.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.role == FolderRole::Inbox);
        let Some(inbox) = inbox else { return self.sync_account(account_id, notify).await };
        self.replay_pending(account_id).await?;
        // Neue Mails über die Bedien-Verbindung holen: Die Hintergrund-Verbindung kann gerade
        // mit einem langen Abgleich beschäftigt sein, dann käme die Mail erst Minuten später.
        self.sync_one(account_id, &inbox, notify, Lane::User).await?;
        let missing = self.db(account_id)?.lock().unwrap().missing_bodies(account_id, &inbox.path, PREFETCH_BODIES).map_err(err)?;
        for id in &missing {
            self.download_body_on(account_id, &inbox.path, id, Lane::Background).await?;
        }
        if !missing.is_empty() {
            notify.changed(Changed { account_id: account_id.into(), folder: Some(inbox.path.clone()) });
        }
        Ok(())
    }

    /// Eigene Verbindung nur für IMAP IDLE, damit der Abgleich nicht blockiert.
    /// `None` für Konten ohne IMAP.
    pub async fn idle_backend(&self, account_id: &str) -> R<Option<(ImapBackend, String)>> {
        let account = self.account(account_id)?;
        if !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return Ok(None);
        }
        let inbox = self
            .db(account_id)?
            .lock()
            .unwrap()
            .folders(account_id)
            .map_err(err)?
            .into_iter()
            .find(|f| f.role == FolderRole::Inbox)
            .map(|f| f.path)
            .unwrap_or_else(|| "INBOX".into());
        let creds = self.credentials(&account).await?;
        Ok(Some((ImapBackend::new(account, creds), inbox)))
    }

    pub fn has_account(&self, account_id: &str) -> bool {
        self.account(account_id).is_ok()
    }

    /// Gleicht alle Konten gleichzeitig ab. Jedes hat eigene Verbindungen und einen eigenen
    /// Speicher; ein nicht erreichbarer Server hält so die anderen Konten nicht auf.
    pub async fn sync_all(&self, notify: &dyn Notify) {
        let accounts = self.accounts();
        futures::future::join_all(accounts.iter().map(|a| async move {
            if let Err(e) = self.sync_account(&a.id, notify).await {
                notify.error(&a.id, &e);
            }
        }))
        .await;
    }

    /// Nach dem Senden nur „Gesendete Elemente“ nachziehen, nicht das ganze Konto.
    pub async fn sync_sent(&self, account_id: &str, notify: &dyn Notify) -> R<()> {
        match self.role_path(account_id, FolderRole::Sent)? {
            Some(p) => self.sync_folder(account_id, &p, notify).await,
            None => Ok(()),
        }
    }
}

/// Absender einer Mail; eine Adresse, die nicht (mehr) zum Konto gehört, wird abgelehnt.
fn sender(account: &Account, draft: &Draft) -> R<Address> {
    account.sender(draft.from.as_deref()).ok_or_else(|| {
        format!("Die Absenderadresse „{}“ ist bei diesem Konto nicht eingetragen", draft.from.as_deref().unwrap_or_default())
    })
}

/// UID eines abgelegten Entwurfs und die UIDVALIDITY, unter der sie gilt.
type DraftUid = (String, Option<u32>);

/// Alle Fassungen eines Entwurfs auf dem Server: gefundene, die zuletzt abgelegte (`known`, falls
/// der Ordner noch dieselbe UIDVALIDITY hat) und eine ausdrücklich genannte (`extra`).
async fn draft_versions(
    b: &mut dyn MailBackend,
    path: &str,
    draft_id: &str,
    extra: Option<String>,
    known: Option<DraftUid>,
) -> mail_core::Result<Vec<String>> {
    let mut ids = b.find_draft(path, mail_smtp::DRAFT_HEADER, draft_id).await?;
    ids.extend(extra);
    if let Some((uid, validity)) = known {
        if b.uid_validity(path).await? == validity {
            ids.push(uid);
        }
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

/// Empfänger einer gesendeten Mail mit den Namen aus ihren Kopfzeilen (Bcc hat keinen).
fn named_recipients(recipients: &[String], raw: &[u8]) -> Vec<Address> {
    let head = mail_core::parse::parse_header(raw).map(|h| h.to).unwrap_or_default();
    recipients
        .iter()
        .map(|r| Address { name: head.iter().find(|a| a.email.eq_ignore_ascii_case(r)).and_then(|a| a.name.clone()), email: r.clone() })
        .collect()
}

/// Hinweis am Postausgang-Eintrag, wenn unklar ist, ob die Mail angekommen ist.
fn maybe_sent_note(e: &str) -> String {
    format!(
        "Möglicherweise gesendet: Die Verbindung riss beim Senden ab ({}). Bitte in „Gesendete Elemente“ \
         oder beim Empfänger prüfen, bevor du erneut sendest; automatisch wird nicht noch einmal gesendet.",
        e.trim_start_matches("Möglicherweise gesendet, die Verbindung riss beim Senden ab: ")
    )
}

/// Zeitstempel, vor dem lokal nichts aufbewahrt wird; `None` = alles behalten.
fn offline_cutoff(a: &Account) -> Option<i64> {
    a.offline_since(chrono::Utc::now()).and_then(|d| d.and_hms_opt(0, 0, 0)).map(|t| t.and_utc().timestamp())
}

/// Feste Serverdaten der OAuth-Anbieter.
fn oauth_account(provider: OAuthProvider, email: &str, name: Option<&str>) -> Account {
    let server = |host: &str, port, security| ServerConfig { host: host.into(), port, security };
    let (imap, smtp) = match provider {
        OAuthProvider::Google => (server(mail_auth::google::IMAP_HOST, 993, Security::Tls), server(mail_auth::google::SMTP_HOST, 465, Security::Tls)),
        OAuthProvider::Microsoft => (
            server(mail_auth::microsoft::IMAP_HOST, 993, Security::Tls),
            server(mail_auth::microsoft::smtp_host(email), 587, Security::StartTls),
        ),
    };
    Account {
        id: new_id(),
        display_name: name.filter(|n| !n.trim().is_empty()).unwrap_or(email).to_string(),
        email: email.to_string(),
        incoming: IncomingConfig::Imap(imap),
        outgoing: smtp,
        auth: AuthMethod::OAuth2 { provider, username: email.to_string() },
        offline_months: mail_core::DEFAULT_OFFLINE_MONTHS,
        aliases: Vec::new(),
        trash_days: 0,
        junk_days: 0,
    }
}

fn new_id() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("Zufallsgenerator des Systems nicht verfügbar");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub mod futures_like {
    pub type BoxFut<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use mail_auth::secrets::MemoryStore;
    use mail_core::{FolderSync, FolderSyncState};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Verbindung, die beim ersten APPEND hängt wie eine still gekappte TCP-Verbindung.
    #[derive(Default)]
    struct Stalling {
        appends: Arc<AtomicUsize>,
        pings: Arc<AtomicUsize>,
        connects: Arc<AtomicUsize>,
        /// Ohne Netz: Verbinden scheitert.
        offline: Arc<std::sync::atomic::AtomicBool>,
        seen: Arc<AtomicUsize>,
        /// Der Server lehnt Verschieben und Löschen ab.
        rejects: Arc<std::sync::atomic::AtomicBool>,
        /// Antwort auf den nächsten Ordnerabgleich.
        sync: Arc<StdMutex<FolderSync>>,
        /// UIDVALIDITY, die der Server meldet.
        validity: Arc<AtomicUsize>,
        /// Nachgeladene IDs (`fetch_summaries`).
        fetched: Arc<StdMutex<Vec<String>>>,
        /// Endgültig gelöscht (`expunge`): Ordner und IDs.
        expunged: Arc<StdMutex<Vec<(String, Vec<String>)>>>,
    }

    impl Stalling {
        fn twin(&self) -> Self {
            Self {
                appends: self.appends.clone(),
                expunged: self.expunged.clone(),
                pings: self.pings.clone(),
                connects: self.connects.clone(),
                offline: self.offline.clone(),
                seen: self.seen.clone(),
                rejects: self.rejects.clone(),
                sync: self.sync.clone(),
                validity: self.validity.clone(),
                fetched: self.fetched.clone(),
            }
        }
    }

    #[async_trait]
    impl MailBackend for Stalling {
        fn set_credentials(&mut self, _: Credentials) {}
        async fn connect(&mut self) -> Result<()> {
            self.connects.fetch_add(1, Ordering::SeqCst);
            if self.offline.load(Ordering::SeqCst) {
                return Err(MailError::Connection("Netzwerk nicht erreichbar".into()));
            }
            Ok(())
        }
        async fn ping(&mut self) {
            self.pings.fetch_add(1, Ordering::SeqCst);
        }
        async fn append(&mut self, _: &str, _: &[u8], _: bool) -> Result<()> {
            if self.appends.fetch_add(1, Ordering::SeqCst) == 0 {
                std::future::pending::<()>().await;
            }
            Ok(())
        }
        async fn disconnect(&mut self) -> Result<()> {
            Ok(())
        }
        async fn list_folders(&mut self) -> Result<Vec<Folder>> { unimplemented!() }
        async fn sync_folder(&mut self, _: &str, _: Option<FolderSyncState>) -> Result<FolderSync> {
            Ok(self.sync.lock().unwrap().clone())
        }
        async fn uid_validity(&mut self, _: &str) -> Result<Option<u32>> {
            Ok(Some(self.validity.load(Ordering::SeqCst) as u32))
        }
        async fn fetch_summaries(&mut self, folder: &str, ids: &[String]) -> Result<Vec<MessageSummary>> {
            self.fetched.lock().unwrap().extend(ids.iter().cloned());
            Ok(ids.iter().map(|i| summary(folder, i)).collect())
        }
        async fn fetch_raw(&mut self, _: &str, _: &str) -> Result<Vec<u8>> { unimplemented!() }
        async fn set_seen(&mut self, _: &str, _: &str, _: bool) -> Result<()> {
            self.seen.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        async fn set_flagged(&mut self, _: &str, _: &str, _: bool) -> Result<()> { unimplemented!() }
        async fn search(&mut self, _: &str, _: &str, _: usize) -> Result<Vec<MessageSummary>> { unimplemented!() }
        async fn delete(&mut self, _: &str, _: &str, _: Option<&str>) -> Result<()> { unimplemented!() }
        async fn move_message(&mut self, _: &str, _: &str, _: &str) -> Result<()> {
            if self.rejects.load(Ordering::SeqCst) {
                return Err(MailError::Protocol("no response: Zielordner voll".into()));
            }
            Ok(())
        }
        async fn copy_message(&mut self, _: &str, _: &str, _: &str) -> Result<()> { unimplemented!() }
        async fn create_folder(&mut self, _: &str) -> Result<()> { unimplemented!() }
        async fn rename_folder(&mut self, _: &str, _: &str) -> Result<()> { unimplemented!() }
        async fn delete_folder(&mut self, _: &str) -> Result<()> { unimplemented!() }
        async fn message_id(&mut self, _: &str, _: &str) -> Result<Option<String>> { unimplemented!() }
        async fn fetch_older(
            &mut self,
            _: &str,
            _: chrono::DateTime<chrono::Utc>,
            _: &HashSet<String>,
            _: usize,
        ) -> Result<Vec<MessageSummary>> {
            unimplemented!()
        }
        /// Wie Outlook.com: findet eigene Kopfzeilen nicht.
        async fn find_by_header(&mut self, _: &str, _: &str, _: &str) -> Result<Vec<String>> { Ok(Vec::new()) }
        async fn store_draft(&mut self, folder: &str, _: &[u8], replace: &[String]) -> Result<Option<String>> {
            self.expunged.lock().unwrap().push((folder.into(), replace.to_vec()));
            Ok(Some((100 + self.expunged.lock().unwrap().len()).to_string()))
        }
        async fn expunge(&mut self, folder: &str, ids: &[String]) -> Result<()> {
            self.expunged.lock().unwrap().push((folder.into(), ids.to_vec()));
            Ok(())
        }
    }

    fn summary(folder: &str, id: &str) -> MessageSummary {
        MessageSummary {
            id: id.into(),
            account_id: "a1".into(),
            folder: folder.into(),
            from: Address { name: None, email: "anna@example.org".into() },
            subject: format!("Mail {id}"),
            preview: "Vorschau".into(),
            date: chrono::Utc::now(),
            seen: true,
            flagged: false,
            has_attachments: false,
            to: Vec::new(),
            keywords: Vec::new(),
            importance: Default::default(),
            verified: Some(true),
        }
    }

    fn folder(path: &str, role: FolderRole, total: u32) -> Folder {
        Folder { account_id: "a1".into(), path: path.into(), name: path.into(), role, unread: 0, total, delimiter: Some("/".into()) }
    }

    /// Postausgangsserver, der zählt und sich für eine Mail etwas Zeit lässt.
    static SENT: AtomicUsize = AtomicUsize::new(0);
    struct SlowSender;
    #[async_trait]
    impl MailSender for SlowSender {
        async fn send(&self, _: &str, _: &[String], _: &[u8]) -> Result<()> {
            tokio::time::sleep(Duration::from_millis(150)).await;
            SENT.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    struct Quiet;
    impl Notify for Quiet {
        fn changed(&self, _: Changed) {}
        fn error(&self, _: &str, _: &str) {}
    }

    fn block<T>(f: impl std::future::Future<Output = T>) -> T {
        tauri::async_runtime::block_on(f)
    }

    #[test]
    fn eine_mail_geht_nur_einmal_raus() {
        // Der erste APPEND hängt: Der Eintrag muss trotzdem schon weg sein.
        let b = Stalling::default();
        let mut engine = engine_with(b);
        engine.sender = |_, _| Box::new(SlowSender);
        secrets::store_password(engine.secrets.as_ref(), "a1", "x").unwrap();
        engine.db("a1").unwrap().lock().unwrap().replace_folders("a1", &[folder("Sent", FolderRole::Sent, 0)]).unwrap();
        let add = |send_at| engine.db("a1").unwrap().lock().unwrap().outbox_add("t@example.org", &["a@example.org".into()], "x", b"raw", send_at).unwrap();
        let id = add(1);
        block(async {
            // Alle vier Wege zugleich, wie Zeitgeber, Abgleich und Klick es können.
            let all = futures::future::join4(
                engine.deliver_queued("a1", id, &Quiet),
                engine.flush_outbox("a1", &Quiet, true),
                engine.send_due(&Quiet),
                engine.send_outbox_item("a1", id),
            );
            let _ = tokio::time::timeout(Duration::from_millis(600), all).await;
        });
        assert_eq!(SENT.load(Ordering::SeqCst), 1);
        assert!(engine.outbox("a1").unwrap().is_empty(), "vor dem Ablegen in „Gesendet“ entfernt");
        assert!(engine.sending.lock().unwrap().is_empty());

        // „Rückgängig“ hält den Eintrag fest; während des Sendens geht es nicht mehr.
        let id = add(0);
        engine.undo_send("a1", id).unwrap();
        block(engine.deliver_queued("a1", id, &Quiet));
        assert_eq!(SENT.load(Ordering::SeqCst), 1);
        engine.outbox_hold("a1", id, false);
        let claim = engine.claim("a1", id, false).unwrap();
        assert!(engine.undo_send("a1", id).is_err());
        drop(claim);
        engine.undo_send("a1", id).unwrap();
    }

    #[test]
    fn abgelehntes_verschieben_bringt_die_mail_zurueck() {
        let b = Stalling::default();
        let (rejects, offline, fetched) = (b.rejects.clone(), b.offline.clone(), b.fetched.clone());
        let engine = engine_with(b);
        let db = engine.db("a1").unwrap();
        {
            let mut s = db.lock().unwrap();
            s.replace_folders("a1", &[folder("INBOX", FolderRole::Inbox, 2), folder("Ablage", FolderRole::Other, 5)]).unwrap();
            s.upsert(&[summary("INBOX", "7"), summary("INBOX", "8")]).unwrap();
            s.put_body("a1", "INBOX", "7", b"Inhalt", "Vorschau", false).unwrap();
        }
        let totals = || db.lock().unwrap().folders("a1").unwrap().iter().map(|f| (f.path.clone(), f.total)).collect::<HashMap<_, _>>();
        rejects.store(true, Ordering::SeqCst);
        assert!(block(engine.move_message("a1", "INBOX", "7", "Ablage")).is_err());
        assert!(db.lock().unwrap().summary("a1", "INBOX", "7").unwrap().is_some());
        assert_eq!(db.lock().unwrap().body("a1", "INBOX", "7").unwrap().as_deref(), Some(&b"Inhalt"[..]));
        assert_eq!((totals()["INBOX"], totals()["Ablage"]), (2, 5));

        // Ohne Netz gemerkt und erst später abgelehnt: vom Server zurückholen.
        offline.store(true, Ordering::SeqCst);
        block(engine.move_message("a1", "INBOX", "8", "Ablage")).unwrap();
        assert!(db.lock().unwrap().summary("a1", "INBOX", "8").unwrap().is_none());
        offline.store(false, Ordering::SeqCst);
        block(engine.replay_pending("a1")).unwrap();
        assert!(engine.pending_actions("a1").unwrap().is_empty());
        assert_eq!(*fetched.lock().unwrap(), ["8"]);
        assert!(db.lock().unwrap().summary("a1", "INBOX", "8").unwrap().is_some());
    }

    #[test]
    fn neu_nummerierter_ordner_verwirft_gemerkte_aktionen() {
        let b = Stalling::default();
        let (offline, seen, validity) = (b.offline.clone(), b.seen.clone(), b.validity.clone());
        let engine = engine_with(b);
        let db = engine.db("a1").unwrap();
        {
            let mut s = db.lock().unwrap();
            s.replace_folders("a1", &[folder("INBOX", FolderRole::Inbox, 1)]).unwrap();
            let state = Some(FolderSyncState { uid_validity: 5, last_uid: 7 });
            s.apply_sync("a1", "INBOX", &FolderSync { new_messages: vec![summary("INBOX", "7")], state, ..Default::default() }).unwrap();
        }
        let remember = || {
            offline.store(true, Ordering::SeqCst);
            block(engine.set_seen("a1", "INBOX", "7", true)).unwrap();
            offline.store(false, Ordering::SeqCst);
        };
        // Gleiche Nummerierung: wird nachgeholt.
        validity.store(5, Ordering::SeqCst);
        remember();
        assert_eq!(block(engine.replay_pending("a1")).unwrap(), 1);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        // Neu nummeriert: 7 ist jetzt eine andere Mail, also nichts tun und vergessen.
        remember();
        validity.store(6, Ordering::SeqCst);
        assert_eq!(block(engine.replay_pending("a1")).unwrap(), 0);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        assert!(engine.pending_actions("a1").unwrap().is_empty());
    }

    #[test]
    fn abgelehnte_anmeldung_behaelt_gemerkte_aktionen() {
        let b = Stalling::default();
        let offline = b.offline.clone();
        let engine = engine_with(b);
        offline.store(true, Ordering::SeqCst);
        block(engine.set_seen("a1", "INBOX", "7", true)).unwrap();
        offline.store(false, Ordering::SeqCst);
        engine.sign_out("a1");
        assert_eq!(block(engine.replay_pending("a1")).unwrap(), 0);
        assert_eq!(engine.pending_actions("a1").unwrap().len(), 1);
        engine.clear_signed_out(None);
        assert_eq!(block(engine.replay_pending("a1")).unwrap(), 1);
    }

    #[test]
    fn abgleich_holt_fehlende_aber_keine_verschobenen() {
        let b = Stalling::default();
        let (sync, fetched) = (b.sync.clone(), b.fetched.clone());
        let engine = engine_with(b);
        let db = engine.db("a1").unwrap();
        db.lock().unwrap().replace_folders("a1", &[folder("INBOX", FolderRole::Inbox, 3)]).unwrap();
        db.lock().unwrap().upsert(&[summary("INBOX", "1"), summary("INBOX", "2")]).unwrap();
        block(engine.move_message("a1", "INBOX", "2", "Ablage")).unwrap();
        // Der Server nennt noch alle drei: 2 ist gerade verschoben, 3 fehlt wirklich.
        let ids: Vec<String> = ["1", "2", "3"].map(String::from).to_vec();
        *sync.lock().unwrap() = FolderSync {
            state: Some(FolderSyncState { uid_validity: 1, last_uid: 3 }),
            present_ids: ids.clone(),
            fill_ids: ids,
            ..Default::default()
        };
        block(engine.sync_folder("a1", "INBOX", &Quiet)).unwrap();
        assert_eq!(*fetched.lock().unwrap(), ["3"]);
        assert!(db.lock().unwrap().summary("a1", "INBOX", "2").unwrap().is_none());
    }

    fn engine_with(backend: Stalling) -> Engine {
        let dir = std::env::temp_dir().join(format!("bk-engine-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let secrets: Arc<dyn SecretStore> = Arc::new(MemoryStore::default());
        let stores = Stores::open(&dir, "p", secrets.clone()).unwrap();
        let engine = Engine::new(stores, AccountFile::new(&dir), secrets).unwrap();
        let server = ServerConfig { host: "imap.example.org".into(), port: 993, security: Security::Tls };
        engine.accounts.write().unwrap().push(Account {
            id: "a1".into(),
            display_name: "T".into(),
            email: "t@example.org".into(),
            incoming: IncomingConfig::Imap(server.clone()),
            outgoing: server,
            auth: AuthMethod::Password { username: "t".into() },
            offline_months: 0,
            aliases: Vec::new(),
            trash_days: 0,
            junk_days: 0,
        });
        let bg: Box<dyn MailBackend> = Box::new(backend.twin());
        engine.connections.lock().unwrap().insert(("a1".into(), Lane::Background), Arc::new(Mutex::new(bg)));
        let b: Box<dyn MailBackend> = Box::new(backend);
        engine.connections.lock().unwrap().insert(("a1".into(), Lane::User), Arc::new(Mutex::new(b)));
        engine
    }

    #[test]
    fn papierkorb_leert_sich_erst_nach_der_liegezeit() {
        let b = Stalling::default();
        let expunged = b.expunged.clone();
        let engine = engine_with(b);
        let folders = [folder("INBOX", FolderRole::Inbox, 1), folder("Trash", FolderRole::Trash, 2), folder("Junk", FolderRole::Junk, 1)];
        let db = engine.db("a1").unwrap();
        {
            let mut s = db.lock().unwrap();
            s.replace_folders("a1", &folders).unwrap();
            for f in ["INBOX", "Trash", "Junk"] {
                let state = Some(FolderSyncState { uid_validity: 9, last_uid: 5 });
                s.apply_sync("a1", f, &FolderSync { state, new_messages: vec![summary(f, "1")], ..Default::default() }).unwrap();
            }
        }
        let run = |now: i64| block(engine.auto_empty("a1", &folders, &Quiet, now)).unwrap();
        let day = 86_400;
        // Aus: auch nach Jahren passiert nichts.
        run(1000 * day);
        // Eingeschaltet: Ab jetzt zählt die Liegezeit, eine alte Mail geht nicht sofort.
        engine.set_auto_empty("a1", 30, 0).unwrap();
        run(1000 * day);
        run(1029 * day);
        assert!(expunged.lock().unwrap().is_empty());
        // Später dazugekommen: bleibt länger.
        db.lock().unwrap().upsert(&[summary("Trash", "2")]).unwrap();
        run(1029 * day);
        run(1030 * day);
        assert_eq!(*expunged.lock().unwrap(), [("Trash".to_string(), vec!["1".to_string()])], "nur die alte, nur im Papierkorb");
        let left = |f: &str| engine.messages("a1", f, 0, 10).unwrap().len();
        assert_eq!((left("INBOX"), left("Trash"), left("Junk")), (1, 1, 1));
        // Aus und wieder an: Die Zeit beginnt von vorn.
        engine.set_auto_empty("a1", 0, 0).unwrap();
        run(2000 * day);
        engine.set_auto_empty("a1", 30, 0).unwrap();
        run(2000 * day);
        assert_eq!(expunged.lock().unwrap().len(), 1);
        assert!(engine.set_auto_empty("a1", 1, 0).is_err());
    }

    /// Findet die Suche des Servers den Entwurf nicht, räumt die App ihn trotzdem weg.
    #[test]
    fn entwurf_ersetzen_und_verwerfen_ohne_suche() {
        let b = Stalling::default();
        let (expunged, validity) = (b.expunged.clone(), b.validity.clone());
        let engine = engine_with(b);
        engine.db("a1").unwrap().lock().unwrap().replace_folders("a1", &[folder("Drafts", FolderRole::Drafts, 0)]).unwrap();
        let save = || block(engine.save_draft("a1", Draft { subject: "Test".into(), ..Default::default() }, "d-1", None)).unwrap();
        let last = || expunged.lock().unwrap().last().unwrap().1.clone();
        save();
        assert!(last().is_empty());
        save();
        assert_eq!(last(), ["101"], "ersetzt die vorige Fassung");
        block(engine.discard_draft("a1", "d-1", None)).unwrap();
        assert_eq!(last(), ["102"]);
        // Nichts gefunden: nicht so tun, als wäre er gelöscht.
        assert!(block(engine.discard_draft("a1", "d-1", None)).is_err());
        // Neue UIDVALIDITY: Die gemerkte UID gehört jetzt womöglich zu einer fremden Mail.
        save();
        validity.fetch_add(1, Ordering::SeqCst);
        save();
        assert!(last().is_empty());
    }

    #[test]
    fn nur_eingetragene_absenderadressen() {
        let engine = engine_with(Stalling::default());
        let addr = |n: Option<&str>, e: &str| Address { name: n.map(Into::into), email: e.into() };
        let a = engine
            .set_aliases("a1", &[addr(Some(" Info "), " info@example.org "), addr(None, "INFO@example.org"), addr(None, "T@example.org"), addr(None, "")])
            .unwrap();
        assert_eq!(a.aliases, [addr(Some("Info"), "info@example.org")], "ohne Doppelte, Kontoadresse und Leeres");
        for bad in ["ohne", "a@b", "a b@example.org", "a@example.org, b@example.org", "x@y@example.org"] {
            assert!(engine.set_aliases("a1", &[addr(None, bad)]).is_err(), "{bad}");
        }
        let draft = |from: Option<&str>| Draft { from: from.map(Into::into), to: vec![addr(None, "x@example.org")], subject: "S".into(), ..Default::default() };
        let raw = |d: &Draft| String::from_utf8(engine.outbox_raw("a1", engine.queue("a1", d, i64::MAX).unwrap()).unwrap()).unwrap();
        assert!(raw(&draft(Some("Info@example.org"))).contains("From: Info <info@example.org>"));
        assert!(raw(&draft(None)).contains("From: T <t@example.org>"));
        assert!(engine.queue("a1", &draft(Some("fremd@example.org")), 0).is_err());
    }

    #[test]
    fn offline_aktion_wird_nachgeholt() {
        let b = Stalling::default();
        let (offline, seen) = (b.offline.clone(), b.seen.clone());
        let engine = engine_with(b);
        offline.store(true, Ordering::SeqCst);
        let r = tauri::async_runtime::block_on(engine.set_seen("a1", "INBOX", "7", true));
        assert!(r.is_ok(), "ohne Netz gilt die Aktion als erledigt: {r:?}");
        assert_eq!(engine.pending_actions("a1").unwrap(), vec![Pending::Seen { folder: "INBOX".into(), id: "7".into(), on: true }]);
        // Weiter offline: bleibt gemerkt.
        assert_eq!(tauri::async_runtime::block_on(engine.replay_pending("a1")).unwrap(), 0);
        assert_eq!(engine.pending_actions("a1").unwrap().len(), 1);
        offline.store(false, Ordering::SeqCst);
        assert_eq!(tauri::async_runtime::block_on(engine.replay_pending("a1")).unwrap(), 1);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
        assert!(engine.pending_actions("a1").unwrap().is_empty());
    }

    #[test]
    fn haengender_befehl_wird_abgebrochen_und_wiederholt() {
        let b = Stalling::default();
        let (appends, connects) = (b.appends.clone(), b.connects.clone());
        let engine = engine_with(b);
        let started = Instant::now();
        let r = tauri::async_runtime::block_on(engine.with_backend_on("a1", Lane::User, Some(Duration::from_millis(200)), |b| {
            Box::pin(async move { b.append("Sent", b"x", true).await })
        }));
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(appends.load(Ordering::SeqCst), 2, "einmal hängen, dann neu");
        assert_eq!(connects.load(Ordering::SeqCst), 2, "nach dem Abbruch neu verbunden");
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn ruhende_verbindung_wird_vorher_geprueft() {
        let b = Stalling { appends: Arc::new(AtomicUsize::new(1)), ..Default::default() };
        let pings = b.pings.clone();
        let engine = engine_with(b);
        let run = || {
            tauri::async_runtime::block_on(engine.with_backend("a1", |b| Box::pin(async move { b.append("Sent", b"x", true).await })))
                .unwrap()
        };
        run();
        assert_eq!(pings.load(Ordering::SeqCst), 0, "frisch benutzt: keine Prüfung");
        let old = Instant::now().checked_sub(STALE_AFTER + Duration::from_secs(1)).unwrap();
        engine.last_used.lock().unwrap().insert(("a1".into(), Lane::User), old);
        run();
        assert_eq!(pings.load(Ordering::SeqCst), 1, "nach einer Pause wird geprüft");
    }
}
