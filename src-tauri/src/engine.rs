//! Konten, Verbindungen und Abgleich. Läuft komplett im Rust-Teil, damit der
//! Abgleich nicht an der WebView hängt.

use crate::accounts::AccountFile;
use mail_auth::secrets::{self, SecretStore};
use mail_core::parse::{parse_body, to_message};
use mail_core::{Account, AccountId, Address, AuthMethod, Credentials, Draft, Folder, FolderRole, IncomingConfig, MailBackend, MailError, MailSender, Message, MessageSummary, Result};
use mail_smtp::SmtpSender;
use mail_imap::ImapBackend;
use mail_store::Store;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex as StdMutex, RwLock};
use tokio::sync::Mutex;

/// So viele neueste Nachrichten je Ordner werden für die Vorschau vorgeladen.
const PREFETCH_BODIES: u32 = 30;

pub type Shared<T> = Arc<Mutex<T>>;

pub struct Engine {
    store: StdMutex<Store>,
    accounts: RwLock<Vec<Account>>,
    account_file: AccountFile,
    secrets: Arc<dyn SecretStore>,
    connections: StdMutex<HashMap<AccountId, Shared<Box<dyn MailBackend>>>>,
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
}

type R<T> = std::result::Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Engine {
    pub fn new(store: Store, account_file: AccountFile, secrets: Arc<dyn SecretStore>) -> R<Self> {
        let accounts = account_file.load()?;
        Ok(Self {
            store: StdMutex::new(store),
            accounts: RwLock::new(accounts),
            account_file,
            secrets,
            connections: StdMutex::new(HashMap::new()),
        })
    }

    pub fn accounts(&self) -> Vec<Account> {
        self.accounts.read().unwrap().clone()
    }

    fn account(&self, id: &str) -> R<Account> {
        self.accounts().into_iter().find(|a| a.id == id).ok_or_else(|| format!("Konto {id} unbekannt"))
    }

    fn credentials(&self, account: &Account) -> R<Credentials> {
        match &account.auth {
            AuthMethod::Password { username } => {
                let password = secrets::load_password(self.secrets.as_ref(), &account.id)
                    .map_err(err)?
                    .ok_or("Kein Passwort im Schlüsselbund gespeichert")?;
                Ok(Credentials::Password { username: username.clone(), password })
            }
            AuthMethod::OAuth2 { .. } => Err("OAuth2-Anmeldung folgt in einem späteren Schritt".into()),
        }
    }

    fn backend_for(account: Account, creds: Credentials) -> R<Box<dyn MailBackend>> {
        match account.incoming {
            IncomingConfig::Imap(_) => Ok(Box::new(ImapBackend::new(account, creds))),
            IncomingConfig::Pop3 { .. } => Ok(Box::new(mail_pop3::Pop3Backend::new(account, creds))),
        }
    }

    fn connection(&self, account_id: &str) -> R<Shared<Box<dyn MailBackend>>> {
        let mut map = self.connections.lock().unwrap();
        if let Some(c) = map.get(account_id) {
            return Ok(c.clone());
        }
        let account = self.account(account_id)?;
        let creds = self.credentials(&account)?;
        let c = Arc::new(Mutex::new(Self::backend_for(account, creds)?));
        map.insert(account_id.to_string(), c.clone());
        Ok(c)
    }

    /// Prüft die Zugangsdaten, legt das Konto an und speichert das Passwort im Schlüsselbund.
    pub async fn add_account(&self, mut account: Account, password: String) -> R<Account> {
        if account.id.is_empty() {
            account.id = new_id();
        }
        let creds = Credentials::Password { username: account.auth.username().to_string(), password: password.clone() };
        let mut backend = Self::backend_for(account.clone(), creds)?;
        backend.connect().await.map_err(err)?;
        let folders = backend.list_folders().await.map_err(err)?;
        let _ = backend.disconnect().await;
        if !account.outgoing.host.trim().is_empty() {
            let creds = Credentials::Password { username: account.auth.username().to_string(), password: password.clone() };
            SmtpSender { server: account.outgoing.clone(), credentials: creds }
                .test()
                .await
                .map_err(|e| format!("Postausgang (SMTP): {e}"))?;
        }

        secrets::store_password(self.secrets.as_ref(), &account.id, &password).map_err(err)?;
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
        self.store.lock().unwrap().replace_folders(&account.id, &folders).map_err(err)?;
        Ok(account)
    }

    pub async fn remove_account(&self, id: &str) -> R<()> {
        let conn = self.connections.lock().unwrap().remove(id);
        if let Some(c) = conn {
            let _ = c.lock().await.disconnect().await;
        }
        {
            let mut list = self.accounts.write().unwrap();
            list.retain(|a| a.id != id);
            self.account_file.save(&list)?;
        }
        secrets::forget_account(self.secrets.as_ref(), id).map_err(err)?;
        self.store.lock().unwrap().remove_account(id).map_err(err)
    }

    pub fn folders(&self, account_id: &str) -> R<Vec<Folder>> {
        self.store.lock().unwrap().folders(account_id).map_err(err)
    }

    pub fn messages(&self, account_id: &str, folder: &str, offset: u32, limit: u32) -> R<Vec<MessageSummary>> {
        self.store.lock().unwrap().list(account_id, folder, limit, offset).map_err(err)
    }

    /// Führt `op` auf der Verbindung aus; bei einem Verbindungsfehler wird einmal neu verbunden.
    async fn with_backend<T, F>(&self, account_id: &str, mut op: F) -> R<T>
    where
        F: for<'a> FnMut(&'a mut Box<dyn MailBackend>) -> futures_like::BoxFut<'a, Result<T>>,
    {
        let conn = self.connection(account_id)?;
        let mut b = conn.lock().await;
        for attempt in 0..2 {
            if let Err(e) = b.connect().await {
                if matches!(e, MailError::Auth(_)) || attempt == 1 {
                    return Err(err(e));
                }
                continue;
            }
            match op(&mut b).await {
                Ok(v) => return Ok(v),
                Err(e @ MailError::NotImplemented(_)) => return Err(err(e)),
                Err(e) if attempt == 1 => return Err(err(e)),
                Err(_) => {
                    // Verbindung vermutlich abgerissen: neu aufbauen und wiederholen.
                    let _ = b.disconnect().await;
                }
            }
        }
        unreachable!()
    }

    pub async fn get_message(&self, account_id: &str, folder: &str, id: &str) -> R<Message> {
        let summary = self
            .store
            .lock()
            .unwrap()
            .summary(account_id, folder, id)
            .map_err(err)?
            .ok_or("Nachricht nicht im Cache")?;
        let cached = self.store.lock().unwrap().body(account_id, folder, id).map_err(err)?;
        let raw = match cached {
            Some(raw) => raw,
            None => self.download_body(account_id, folder, id).await?,
        };
        let summary = self.store.lock().unwrap().summary(account_id, folder, id).map_err(err)?.unwrap_or(summary);
        Ok(to_message(summary, &raw))
    }

    async fn download_body(&self, account_id: &str, folder: &str, id: &str) -> R<Vec<u8>> {
        let (f, i) = (folder.to_string(), id.to_string());
        let raw = self
            .with_backend(account_id, |b| {
                let (f, i) = (f.clone(), i.clone());
                Box::pin(async move { b.fetch_raw(&f, &i).await })
            })
            .await?;
        let parsed = parse_body(&raw).unwrap_or_default();
        self.store
            .lock()
            .unwrap()
            .put_body(account_id, folder, id, &raw, &parsed.preview, parsed.has_attachments)
            .map_err(err)?;
        Ok(raw)
    }

    pub async fn set_seen(&self, account_id: &str, folder: &str, id: &str, seen: bool) -> R<()> {
        self.store.lock().unwrap().set_seen(account_id, folder, id, seen).map_err(err)?;
        let (f, i) = (folder.to_string(), id.to_string());
        self.with_backend(account_id, |b| {
            let (f, i) = (f.clone(), i.clone());
            Box::pin(async move { b.set_seen(&f, &i, seen).await })
        })
        .await
    }

    /// Sendet eine Nachricht und legt sie in „Gesendete Elemente“ ab.
    /// Gibt eine Warnung zurück, wenn der Versand klappte, das Ablegen aber nicht.
    pub async fn send(&self, account_id: &str, draft: Draft) -> R<Option<String>> {
        let account = self.account(account_id)?;
        if account.outgoing.host.trim().is_empty() {
            return Err("Für dieses Konto ist kein Postausgangsserver eingetragen".into());
        }
        let from = Address { name: Some(account.display_name.clone()).filter(|n| n != &account.email), email: account.email.clone() };
        let built = mail_smtp::build_message(&from, &draft).map_err(err)?;
        let sender = SmtpSender { server: account.outgoing.clone(), credentials: self.credentials(&account)? };
        sender.send(&built.from, &built.recipients, &built.raw).await.map_err(err)?;

        // Gmail legt gesendete Mails selbst ab; sonst per IMAP APPEND.
        let server_saves = matches!(&account.incoming, IncomingConfig::Imap(s) if s.host.eq_ignore_ascii_case("imap.gmail.com"));
        if server_saves || !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return Ok(None);
        }
        let sent = self.store.lock().unwrap().folders(account_id).map_err(err)?.into_iter().find(|f| f.role == FolderRole::Sent);
        let Some(sent) = sent else {
            return Ok(Some("Gesendet, aber auf dem Server gibt es keinen Ordner „Gesendete Elemente“.".into()));
        };
        let raw = built.raw;
        let result = self
            .with_backend(account_id, |b| {
                let (p, r) = (sent.path.clone(), raw.clone());
                Box::pin(async move { b.append(&p, &r, true).await })
            })
            .await;
        Ok(result.err().map(|e| format!("Gesendet, aber nicht in „Gesendete Elemente“ abgelegt: {e}")))
    }

    /// Gleicht ein Konto komplett ab: Ordnerliste, dann jeden Ordner, Posteingang zuerst.
    pub async fn sync_account(&self, account_id: &str, notify: &dyn Notify) -> R<()> {
        let folders = self
            .with_backend(account_id, |b| Box::pin(async move { b.list_folders().await }))
            .await?;
        self.store.lock().unwrap().replace_folders(account_id, &folders).map_err(err)?;
        notify.changed(Changed { account_id: account_id.into(), folder: None });

        let mut order: Vec<&Folder> = folders.iter().collect();
        order.sort_by_key(|f| f.role != FolderRole::Inbox);
        for folder in order {
            let path = folder.path.clone();
            let known = self.store.lock().unwrap().sync_state(account_id, &path).map_err(err)?;
            let result = self
                .with_backend(account_id, |b| {
                    let p = path.clone();
                    Box::pin(async move { b.sync_folder(&p, known).await })
                })
                .await;
            match result {
                Ok(sync) => {
                    let changed = sync.reset || !sync.new_messages.is_empty() || !sync.flag_updates.is_empty();
                    self.store.lock().unwrap().apply_sync(account_id, &path, &sync).map_err(err)?;
                    if changed {
                        notify.changed(Changed { account_id: account_id.into(), folder: Some(path.clone()) });
                    }
                }
                Err(e) => notify.error(account_id, &format!("{}: {e}", folder.name)),
            }
        }

        // Vorschau-Texte für die neuesten Nachrichten im Posteingang laden.
        if let Some(inbox) = folders.iter().find(|f| f.role == FolderRole::Inbox) {
            let missing = self.store.lock().unwrap().missing_bodies(account_id, &inbox.path, PREFETCH_BODIES).map_err(err)?;
            for id in &missing {
                if let Err(e) = self.download_body(account_id, &inbox.path, id).await {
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

    pub async fn sync_all(&self, notify: &dyn Notify) {
        for a in self.accounts() {
            if let Err(e) = self.sync_account(&a.id, notify).await {
                notify.error(&a.id, &e);
            }
        }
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
