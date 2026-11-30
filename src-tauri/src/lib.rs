mod accounts;
mod engine;
mod paths;

use engine::{Changed, Engine, Notify};
use mail_auth::secrets::{self, OsKeyring};
use mail_core::{Account, Address, AuthMethod, Draft, OAuthProvider, Folder, IncomingConfig, MessageSummary, Security, ServerConfig};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// Abstand zwischen automatischen Abgleichen (bis IMAP IDLE kommt).
const SYNC_INTERVAL: Duration = Duration::from_secs(5 * 60);

struct AppState {
    engine: Result<Arc<Engine>, String>,
    portable: bool,
    oauth_cancel: Arc<tokio::sync::Notify>,
}

impl AppState {
    fn engine(&self) -> Result<Arc<Engine>, String> {
        self.engine.clone()
    }
}

struct Events(AppHandle);

impl Notify for Events {
    fn changed(&self, c: Changed) {
        let _ = self.0.emit("mail://changed", c);
    }
    fn error(&self, account_id: &str, message: &str) {
        let _ = self.0.emit("mail://error", serde_json::json!({ "account_id": account_id, "message": message }));
    }
}

#[derive(Serialize)]
struct SummaryWithAvatar {
    #[serde(flatten)]
    summary: MessageSummary,
    avatar: avatar::Avatar,
}

impl From<MessageSummary> for SummaryWithAvatar {
    fn from(summary: MessageSummary) -> Self {
        let avatar = avatar::avatar_for(summary.from.name.as_deref(), &summary.from.email);
        Self { summary, avatar }
    }
}

/// Nachricht für den Lesebereich, Kopfdaten inklusive Avatar.
#[derive(Serialize)]
struct MessageView {
    summary: SummaryWithAvatar,
    to: Vec<Address>,
    cc: Vec<Address>,
    reply_to: Vec<Address>,
    text_body: Option<String>,
    html_body: Option<String>,
    message_id: Option<String>,
    references: Vec<String>,
}

#[derive(Serialize)]
struct Status {
    ready: bool,
    error: Option<String>,
    portable: bool,
}

#[derive(Debug, Deserialize, Serialize)]
struct NewAccount {
    display_name: String,
    email: String,
    username: String,
    password: Option<String>,
    imap_host: String,
    imap_port: u16,
    imap_security: Security,
    smtp_host: String,
    smtp_port: u16,
    smtp_security: Security,
}

#[tauri::command]
fn app_status(state: State<'_, AppState>) -> Status {
    Status { ready: state.engine.is_ok(), error: state.engine.as_ref().err().cloned(), portable: state.portable }
}

#[tauri::command]
fn list_accounts(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    Ok(state.engine()?.accounts())
}

/// Serverdaten aus der Adresse raten. Bekannte Anbieter fest, sonst `imap.<domain>`.
#[tauri::command]
fn suggest_servers(email: String) -> NewAccount {
    let domain = email.rsplit_once('@').map(|(_, d)| d.trim().to_ascii_lowercase()).unwrap_or_default();
    let (imap, smtp, smtp_port, smtp_sec) = match domain.as_str() {
        "gmail.com" | "googlemail.com" => ("imap.gmail.com".into(), "smtp.gmail.com".into(), 465, Security::Tls),
        "outlook.com" | "outlook.de" | "hotmail.com" | "hotmail.de" | "live.com" | "live.de" | "msn.com" => {
            ("outlook.office365.com".into(), "smtp.office365.com".into(), 587, Security::StartTls)
        }
        "web.de" => ("imap.web.de".into(), "smtp.web.de".into(), 587, Security::StartTls),
        "gmx.de" | "gmx.net" | "gmx.at" | "gmx.ch" => ("imap.gmx.net".into(), "mail.gmx.net".into(), 587, Security::StartTls),
        "t-online.de" => ("secureimap.t-online.de".into(), "securesmtp.t-online.de".into(), 465, Security::Tls),
        "posteo.de" => ("posteo.de".into(), "posteo.de".into(), 465, Security::Tls),
        "mailbox.org" => ("imap.mailbox.org".into(), "smtp.mailbox.org".into(), 465, Security::Tls),
        "icloud.com" | "me.com" | "mac.com" => ("imap.mail.me.com".into(), "smtp.mail.me.com".into(), 587, Security::StartTls),
        "yahoo.com" | "yahoo.de" => ("imap.mail.yahoo.com".into(), "smtp.mail.yahoo.com".into(), 465, Security::Tls),
        _ if !domain.is_empty() => (format!("imap.{domain}"), format!("smtp.{domain}"), 587, Security::StartTls),
        _ => (String::new(), String::new(), 587, Security::StartTls),
    };
    NewAccount {
        display_name: String::new(),
        username: email.trim().to_string(),
        email: email.trim().to_string(),
        password: None,
        imap_host: imap,
        imap_port: 993,
        imap_security: Security::Tls,
        smtp_host: smtp,
        smtp_port,
        smtp_security: smtp_sec,
    }
}

#[tauri::command]
async fn add_account(app: AppHandle, state: State<'_, AppState>, input: NewAccount) -> Result<Account, String> {
    let engine = state.engine()?;
    let password = input.password.filter(|p| !p.is_empty()).ok_or("Bitte ein Passwort eingeben")?;
    if input.imap_host.trim().is_empty() || input.email.trim().is_empty() {
        return Err("E-Mail-Adresse und IMAP-Server sind Pflichtfelder".into());
    }
    let account = Account {
        id: String::new(),
        display_name: if input.display_name.trim().is_empty() { input.email.clone() } else { input.display_name.trim().into() },
        email: input.email.trim().into(),
        incoming: IncomingConfig::Imap(ServerConfig { host: input.imap_host.trim().into(), port: input.imap_port, security: input.imap_security }),
        outgoing: ServerConfig { host: input.smtp_host.trim().into(), port: input.smtp_port, security: input.smtp_security },
        auth: AuthMethod::Password { username: input.username.trim().into() },
    };
    let account = engine.add_account(account, password).await?;
    let id = account.id.clone();
    tauri::async_runtime::spawn(async move {
        let notify = Events(app);
        if let Err(e) = engine.sync_account(&id, &notify).await {
            notify.error(&id, &e);
        }
    });
    Ok(account)
}

/// Welche Anbieter in diesem Build eine Client-ID haben.
#[tauri::command]
fn oauth_providers() -> Vec<OAuthProvider> {
    [OAuthProvider::Google, OAuthProvider::Microsoft]
        .into_iter()
        .filter(|p| mail_auth::oauth::OAuthConfig::for_provider(*p).is_ok())
        .collect()
}

#[tauri::command]
async fn add_oauth_account(
    app: AppHandle,
    state: State<'_, AppState>,
    provider: OAuthProvider,
    login_hint: Option<String>,
) -> Result<Account, String> {
    use tauri_plugin_opener::OpenerExt;
    let engine = state.engine()?;
    let opener = app.clone();
    // Den Link immer auch an die Oberfläche geben: Öffnet sich kein Browser,
    // kann man ihn dort kopieren. Ein Fehler beim Öffnen bricht daher nicht ab.
    let open = move |url: &str| {
        let opened = opener.opener().open_url(url, None::<&str>).is_ok();
        let _ = opener.emit("oauth://url", serde_json::json!({ "url": url, "opened": opened }));
        Ok(())
    };
    let account = engine.add_oauth_account(provider, login_hint, open, &state.oauth_cancel).await?;
    let id = account.id.clone();
    tauri::async_runtime::spawn(async move {
        let notify = Events(app);
        if let Err(e) = engine.sync_account(&id, &notify).await {
            notify.error(&id, &e);
        }
    });
    Ok(account)
}

#[tauri::command]
fn cancel_oauth(state: State<'_, AppState>) {
    state.oauth_cancel.notify_waiters();
}

#[tauri::command]
async fn remove_account(state: State<'_, AppState>, account_id: String) -> Result<(), String> {
    state.engine()?.remove_account(&account_id).await
}

#[tauri::command]
async fn sync_now(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let engine = state.engine()?;
    tauri::async_runtime::spawn(async move { engine.sync_all(&Events(app)).await });
    Ok(())
}

#[tauri::command]
fn list_folders(state: State<'_, AppState>, account_id: String) -> Result<Vec<Folder>, String> {
    state.engine()?.folders(&account_id)
}

#[tauri::command]
fn list_messages(state: State<'_, AppState>, account_id: String, folder: String, offset: Option<u32>) -> Result<Vec<SummaryWithAvatar>, String> {
    Ok(state.engine()?.messages(&account_id, &folder, offset.unwrap_or(0), 200)?.into_iter().map(Into::into).collect())
}

#[tauri::command]
async fn get_message(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<MessageView, String> {
    let m = state.engine()?.get_message(&account_id, &folder, &id).await?;
    Ok(MessageView {
        summary: m.summary.into(),
        to: m.to,
        cc: m.cc,
        reply_to: m.reply_to,
        text_body: m.text_body,
        html_body: m.html_body,
        message_id: m.message_id,
        references: m.references,
    })
}

/// Sendet eine Nachricht; die Antwort ist eine Warnung oder `null`.
#[tauri::command]
async fn send_message(app: AppHandle, state: State<'_, AppState>, account_id: String, draft: Draft) -> Result<Option<String>, String> {
    let engine = state.engine()?;
    let warning = engine.send(&account_id, draft).await?;
    // „Gesendete Elemente“ im Hintergrund nachziehen.
    tauri::async_runtime::spawn(async move {
        let notify = Events(app);
        if let Err(e) = engine.sync_account(&account_id, &notify).await {
            notify.error(&account_id, &e);
        }
    });
    Ok(warning)
}

#[tauri::command]
async fn set_seen(state: State<'_, AppState>, account_id: String, folder: String, id: String, seen: bool) -> Result<(), String> {
    state.engine()?.set_seen(&account_id, &folder, &id, seen).await
}

fn open_engine(app: &AppHandle) -> Result<Arc<Engine>, String> {
    let dir = paths::data_dir(app)?;
    let keyring = Arc::new(OsKeyring);
    let key = secrets::cache_key(keyring.as_ref(), "default").map_err(|e| {
        format!("{e}. Briefkarsten speichert Zugangsdaten und den Cache-Schlüssel nur im Schlüsselbund des Systems (unter Linux z. B. GNOME Keyring oder KWallet).")
    })?;
    let store = mail_store::Store::open(&dir.join("cache.db"), &key).map_err(|e| e.to_string())?;
    Ok(Arc::new(Engine::new(store, accounts::AccountFile::new(&dir), keyring)?))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let engine = open_engine(&handle);
            if let Ok(engine) = engine.clone() {
                tauri::async_runtime::spawn(async move {
                    let notify = Events(handle);
                    loop {
                        engine.sync_all(&notify).await;
                        tokio::time::sleep(SYNC_INTERVAL).await;
                    }
                });
            }
            app.manage(AppState { engine, portable: paths::portable_dir().is_some(), oauth_cancel: Arc::new(tokio::sync::Notify::new()) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_status,
            list_accounts,
            suggest_servers,
            add_account,
            oauth_providers,
            add_oauth_account,
            cancel_oauth,
            remove_account,
            sync_now,
            list_folders,
            list_messages,
            get_message,
            set_seen,
            send_message
        ])
        .run(tauri::generate_context!())
        .expect("Briefkarsten konnte nicht gestartet werden");
}
