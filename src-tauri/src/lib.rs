mod accounts;
mod cache;
mod engine;
mod favicons;
mod fonts;
mod mailnotify;
mod memory;
mod netwatch;
mod notify_avatar;
mod paths;
mod takeover;
mod titlebar;
mod tray;
mod update;
mod winnotify;
mod winstate;

use engine::{Changed, Engine, Notify};
use mail_auth::secrets::{OsKeyring, SecretStore};
use mail_auth::vault::Vault;
use mail_core::{MailBackend, MailError, Account, Address, AuthMethod, Draft, OAuthProvider, Folder, IncomingConfig, MessageSummary, Security, ServerConfig};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// Abstand zwischen automatischen Abgleichen (bis IMAP IDLE kommt).
const SYNC_INTERVAL: Duration = Duration::from_secs(5 * 60);

/// Was vor dem Start noch fehlt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Pending {
    /// Portable Version, erster Start: Speicherart wählen.
    Choose,
    /// Tresor vorhanden: Master-Passwort eingeben.
    Unlock,
}

struct AppState {
    engine: RwLock<Result<Arc<Engine>, String>>,
    /// Desktop-Benachrichtigungen bei neuer Mail (Einstellung der Oberfläche).
    notifications: std::sync::atomic::AtomicBool,
    /// Avatare als Logo (Favicon) statt nur Initialen (Einstellung „Avatare“).
    avatar_logos: std::sync::atomic::AtomicBool,
    pending: RwLock<Option<Pending>>,
    portable: bool,
    oauth_cancel: Arc<tokio::sync::Notify>,
    /// Ordner, die gerade per `sync_folder` abgeglichen werden.
    folder_syncs: Arc<std::sync::Mutex<std::collections::HashSet<String>>>,
    /// Gerade angezeigter Ordner (Konto, Pfad); bekommt eine eigene IDLE-Verbindung.
    watched: tokio::sync::watch::Sender<Option<(String, String)>>,
    /// Startinhalt losgelöster Editor-Fenster (nur im Speicher, nie auf der Platte).
    compose_inits: std::sync::Mutex<std::collections::HashMap<String, serde_json::Value>>,
}

impl AppState {
    fn engine(&self) -> Result<Arc<Engine>, String> {
        self.engine.read().unwrap().clone()
    }
}

struct Events(AppHandle);

/// Avatar des Absenders als PNG im Cache-Ordner ablegen: Logo der Domain, wenn „Logos“
/// eingestellt ist, der Absender per DMARC bestätigt ist und es eines gibt, sonst Initialen.
async fn notification_avatar(app: &AppHandle, from: &Address, verified: bool) -> Option<std::path::PathBuf> {
    let state = app.state::<AppState>();
    let logos = state.avatar_logos.load(std::sync::atomic::Ordering::Relaxed) && verified;
    let av = avatar::avatar_for(from.name.as_deref(), &from.email);
    let (fallback, logo) = match av {
        avatar::Avatar::Favicon { domain, fallback } if logos => {
            let bytes = match state.engine() {
                Ok(engine) => favicons::load(&engine, &domain).await.ok().flatten().map(|(_, b)| b),
                Err(_) => None,
            };
            (fallback, bytes)
        }
        avatar::Avatar::Favicon { fallback, .. } => (fallback, None),
        avatar::Avatar::Initials(i) => (i, None),
    };
    let img = logo.as_deref().and_then(notify_avatar::logo).unwrap_or_else(|| notify_avatar::initials(&fallback.text, &fallback.color));
    let bytes = notify_avatar::png(&img)?;
    let dir = app.path().app_cache_dir().ok()?.join("notification-avatars");
    std::fs::create_dir_all(&dir).ok()?;
    // Ein Bild je Absender, Name ohne die Adresse selbst.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in from.email.to_ascii_lowercase().bytes().chain([logo.is_some() as u8]) {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    let path = dir.join(format!("{h:016x}.png"));
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}

/// Für die Einstellungen: eine Probe-Benachrichtigung, auch im Vordergrund.
#[tauri::command]
fn test_notification(app: AppHandle) -> Result<(), String> {
    mailnotify::show(&app, "Briefkarsten", "So sehen Benachrichtigungen bei neuer Mail aus.", None, None)
}

impl Notify for Events {
    fn new_mail(&self, account_id: &str, messages: &[MessageSummary]) {
        let _ = self.0.emit("mail://new", serde_json::json!({ "account_id": account_id, "count": messages.len() }));
        let state = self.0.state::<AppState>();
        if !state.notifications.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        // Nur melden, wenn Briefkarsten nicht ohnehin im Vordergrund ist.
        if self.0.get_webview_window("main").and_then(|w| w.is_focused().ok()).unwrap_or(false) {
            return;
        }
        // Ohne Oberfläche (im Infobereich) zählt das Tray-Symbol selbst mit.
        if self.0.get_webview_window("main").is_none() {
            tray::add_unread(&self.0, messages.len() as u32);
        }
        let (title, body) = match messages {
            [m] => {
                let title = m.from.name.clone().unwrap_or_else(|| m.from.email.clone());
                let body = if m.subject.is_empty() { "(kein Betreff)".to_string() } else { m.subject.clone() };
                // Eine einzelne Mail: mit Absenderbild (Logo oder Initialen, je nach Einstellung).
                let app = self.0.clone();
                let from = m.from.clone();
                let verified = m.verified == Some(true);
                let target = mailnotify::Target::from(m);
                tauri::async_runtime::spawn(async move {
                    let image = notification_avatar(&app, &from, verified).await;
                    let _ = mailnotify::show(&app, &title, &body, image.as_deref(), Some(&target));
                });
                return;
            }
            many => {
                let mut names: Vec<String> = many.iter().map(|m| m.from.name.clone().unwrap_or_else(|| m.from.email.clone())).collect();
                names.dedup();
                let shown = names.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                (format!("{} neue Nachrichten", many.len()), if names.len() > 3 { format!("{shown} …") } else { shown })
            }
        };
        let _ = mailnotify::show(&self.0, &title, &body, None, None);
    }
    fn changed(&self, c: Changed) {
        let _ = self.0.emit("mail://changed", c);
    }
    fn progress(&self, p: engine::Progress) {
        let _ = self.0.emit("mail://progress", p);
    }
    fn outbox(&self, account_id: &str) {
        let _ = self.0.emit("mail://outbox", serde_json::json!({ "account_id": account_id }));
    }
    fn sync(&self, account_id: &str, running: bool) {
        let _ = self.0.emit("mail://sync", serde_json::json!({ "account_id": account_id, "running": running }));
    }
    fn error(&self, account_id: &str, message: &str) {
        let kind = engine::status::kind(message);
        if kind == engine::status::Kind::Offline {
            netwatch::set_offline(account_id, true);
        }
        let _ = self.0.emit("mail://error", serde_json::json!({ "account_id": account_id, "message": message, "kind": kind, "folder": null }));
    }
    fn folder_error(&self, account_id: &str, folder: &str, message: &str) {
        let kind = engine::status::kind(message);
        let _ = self.0.emit("mail://error", serde_json::json!({ "account_id": account_id, "message": message, "kind": kind, "folder": folder }));
    }
    fn online(&self, account_id: &str) {
        netwatch::set_offline(account_id, false);
        let _ = self.0.emit("mail://online", serde_json::json!({ "account_id": account_id }));
    }
}

#[derive(Serialize)]
struct SummaryWithAvatar {
    #[serde(flatten)]
    summary: MessageSummary,
    avatar: avatar::Avatar,
    /// Avatar des ersten Empfängers, für Gesendet und Entwürfe.
    to_avatar: Option<avatar::Avatar>,
    /// Anzeigename gibt einen anderen Absender vor als die Adresse (Schild in der Liste).
    suspicious: bool,
}

impl From<MessageSummary> for SummaryWithAvatar {
    fn from(summary: MessageSummary) -> Self {
        let avatar = avatar::avatar_for(summary.from.name.as_deref(), &summary.from.email);
        // Markenlogo nur, wenn der eigene Mailserver den Absender per DMARC bestätigt hat.
        // Sonst könnte eine gefälschte Mail mit dem echten Logo vertrauenswürdig wirken.
        let avatar = if summary.verified == Some(true) { avatar } else { avatar::initials_only(avatar) };
        let to_avatar = summary.to.first().map(|a| avatar::avatar_for(a.name.as_deref(), &a.email));
        let suspicious = mail_core::phishing::name_mismatch(summary.from.name.as_deref(), &summary.from.email).is_some();
        Self { summary, avatar, to_avatar, suspicious }
    }
}

/// Nachricht für den Lesebereich, Kopfdaten inklusive Avatar.
/// HTML kommt nur bereinigt und als eigenes Dokument mit strenger CSP.
#[derive(Serialize)]
struct MessageView {
    summary: SummaryWithAvatar,
    to: Vec<Address>,
    cc: Vec<Address>,
    reply_to: Vec<Address>,
    text_body: Option<String>,
    html: Option<String>,
    blocked_remote: bool,
    attachments: Vec<mail_core::Attachment>,
    /// Termine aus Einladungen; `id` > 0, wenn schon im Kalender.
    invites: Vec<mail_core::CalEvent>,
    message_id: Option<String>,
    references: Vec<String>,
    /// Nur bei Nachrichten im Entwürfe-Ordner: zum Weiterbearbeiten.
    draft: Option<DraftView>,
    /// Gründe für einen Phishing-Hinweis; leer = unauffällig.
    phishing: Vec<String>,
    /// Gründe für einen Spam-Verdacht (Punktwertung, siehe `phishing::spam_reasons`).
    spam: Vec<String>,
    /// Oberster Kopf „Authentication-Results“ (für „Details“).
    auth_results: Option<String>,
    /// Abbestellen laut `List-Unsubscribe`, falls angegeben.
    unsubscribe: Option<mail_core::parse::Unsubscribe>,
}

#[derive(Serialize)]
struct DraftView {
    id: Option<String>,
    bcc: Vec<Address>,
    /// Bereinigtes HTML ohne Dokumentrahmen für den Editor.
    html: Option<String>,
}

#[derive(Serialize)]
struct Status {
    ready: bool,
    error: Option<String>,
    portable: bool,
    /// "keyring" oder "vault"
    secrets: &'static str,
    pending: Option<Pending>,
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
    let engine = state.engine.read().unwrap();
    let pending = *state.pending.read().unwrap();
    let vault = paths::portable_dir().is_some_and(|d| Vault::exists(&paths::vault_file(&d)));
    Status {
        ready: engine.is_ok(),
        error: if pending.is_some() { None } else { engine.as_ref().err().cloned() },
        portable: state.portable,
        secrets: if vault { "vault" } else { "keyring" },
        pending,
    }
}

#[derive(Serialize)]
struct DataLocation {
    path: String,
    custom: bool,
    movable: bool,
    error: Option<String>,
}

#[tauri::command]
fn data_location(app: AppHandle) -> Result<DataLocation, String> {
    let l = paths::current_location(&app)?;
    Ok(DataLocation { path: l.path.display().to_string(), custom: l.custom, movable: l.movable, error: l.error })
}

/// Ordnerauswahl für den Datenordner.
#[tauri::command]
async fn choose_data_dir(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog().file().set_title("Datenordner wählen").blocking_pick_folder().map(|p| p.to_string())
}

/// Ordnerauswahl für die Übernahme aus einem anderen Briefkarsten.
#[tauri::command]
async fn choose_old_dir(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog().file().set_title("Ordner des anderen Briefkarsten wählen").blocking_pick_folder().map(|p| p.to_string())
}

#[derive(Serialize)]
struct OutboxEntry {
    account_id: String,
    #[serde(flatten)]
    item: mail_store::OutboxItem,
}

/// Wartende Mails aller Konten.
#[tauri::command(async)]
fn list_outbox(state: State<'_, AppState>) -> Result<Vec<OutboxEntry>, String> {
    let engine = state.engine()?;
    let mut out = Vec::new();
    for a in engine.accounts() {
        for item in engine.outbox(&a.id)? {
            out.push(OutboxEntry { account_id: a.id.clone(), item });
        }
    }
    Ok(out)
}

#[tauri::command]
fn remove_outbox(app: AppHandle, state: State<'_, AppState>, account_id: String, id: i64) -> Result<(), String> {
    state.engine()?.outbox_remove(&account_id, id)?;
    Events(app).outbox(&account_id);
    Ok(())
}

/// Fenster mit den gemeinsamen Einstellungen (Datenordner des Webviews, Drag & Drop an die Seite).
fn new_window(app: &AppHandle, label: &str, url: tauri::WebviewUrl, title: &str, size: (f64, f64), min: (f64, f64)) -> tauri::Result<tauri::WebviewWindow> {
    let main = label == "main";
    let mut window = tauri::WebviewWindowBuilder::new(app, label, url)
        .title(title)
        // Hauptfenster erst zeigen, wenn Größe, Position und „maximiert“ wiederhergestellt sind.
        .visible(!main)
        .decorations(!titlebar::own(app))
        .inner_size(size.0, size.1)
        .min_inner_size(min.0, min.1)
        // Dateien per Drag & Drop gehen an die Seite (Anhänge im Editor).
        .disable_drag_drop_handler();
    if let Some(dir) = paths::webview_dir() {
        window = window.data_directory(dir);
    }
    #[cfg(windows)]
    {
        window = window.additional_browser_args(memory::browser_args(app));
    }
    let window = window.build()?;
    memory::apply(&window);
    if main {
        winstate::show_restored(app, &window);
    }
    Ok(window)
}

/// Das Hauptfenster neu aufbauen, nachdem es beim Schließen in den Infobereich entfernt wurde.
pub(crate) fn open_main(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    new_window(app, "main", tauri::WebviewUrl::default(), "Briefkarsten", (1280.0, 800.0), (900.0, 560.0))
}

/// Den Mail-Editor in einem eigenen Fenster öffnen. Der Inhalt bleibt bis zur Übergabe im Speicher.
///
/// Muss `async` sein: Ein synchroner Befehl läuft unter Windows auf dem Hauptthread,
/// und WebView2 braucht genau diesen zum Anlegen des Fensters. Sonst bleibt das neue
/// Fenster weiß und die ganze App hängt (Tauri-Doku, „Create windows in commands“).
#[tauri::command]
async fn open_compose_window(app: AppHandle, state: State<'_, AppState>, init: serde_json::Value, title: String) -> Result<(), String> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    let label = format!("compose-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
    state.compose_inits.lock().unwrap().insert(label.clone(), init);
    let url = tauri::WebviewUrl::App(format!("index.html?compose={label}").into());
    let title = if title.trim().is_empty() { "Neue Nachricht".to_string() } else { title };
    if let Err(e) = new_window(&app, &label, url, &title, (900.0, 720.0), (560.0, 420.0)) {
        state.compose_inits.lock().unwrap().remove(&label);
        return Err(e.to_string());
    }
    Ok(())
}

/// Startinhalt für ein losgelöstes Editor-Fenster abholen (nur einmal möglich).
#[tauri::command]
fn take_compose_init(window: tauri::WebviewWindow, state: State<'_, AppState>) -> Option<serde_json::Value> {
    state.compose_inits.lock().unwrap().remove(window.label())
}

/// Eine wartende Mail sofort senden; gibt ggf. eine Warnung zurück (gesendet, aber nicht abgelegt).
#[tauri::command]
async fn send_outbox_item(app: AppHandle, state: State<'_, AppState>, account_id: String, id: i64) -> Result<Option<String>, String> {
    let result = state.engine()?.send_outbox_item(&account_id, id).await;
    Events(app).outbox(&account_id);
    result
}

/// Eintrag zurückhalten, solange er im Editor bearbeitet wird, damit er nicht nebenher gesendet wird.
#[tauri::command]
fn hold_outbox(state: State<'_, AppState>, account_id: String, id: i64, hold: bool) -> Result<(), String> {
    state.engine()?.outbox_hold(&account_id, id, hold);
    Ok(())
}

/// Eine wartende Mail wie eine normale Nachricht anzeigen. Mit `draft` lässt sie sich
/// im Editor weiterbearbeiten (der Eintrag wird erst beim erneuten Senden ersetzt).
#[tauri::command(async)]
fn get_outbox_message(state: State<'_, AppState>, account_id: String, id: i64) -> Result<MessageView, String> {
    let engine = state.engine()?;
    let raw = engine.outbox_raw(&account_id, id)?;
    let head = mail_core::parse::parse_header(&raw).ok_or("Nachricht nicht lesbar")?;
    let body = mail_core::parse::parse_body(&raw).unwrap_or_default();
    let summary = mail_core::MessageSummary {
        id: format!("outbox:{id}"),
        account_id: account_id.clone(),
        folder: engine::OUTBOX_FOLDER.to_string(),
        from: head.from,
        subject: head.subject,
        preview: mail_core::parse::preview_of(body.text_body.as_deref().unwrap_or(""), 160),
        date: head.date.unwrap_or_else(chrono::Utc::now),
        seen: true,
        flagged: false,
        has_attachments: head.has_attachments,
        to: head.to.into_iter().take(5).collect(),
        keywords: Vec::new(),
        importance: head.importance,
        verified: None,
    };
    let m = mail_core::parse::to_message(summary, &raw);
    let images = || mail_core::parse::inline_images(&raw).into_iter().map(|(cid, mime, data)| (cid, (mime, data))).collect();
    let info = mail_core::parse::draft_info(&raw);
    let draft = DraftView { id: info.id, bcc: info.bcc, html: m.html_body.as_deref().map(|h| mail_core::html::sanitize_for_editor(h, images())) };
    let safe = m.html_body.as_deref().map(|h| mail_core::html::sanitize(h, images(), false));
    Ok(MessageView {
        summary: m.summary.into(),
        to: m.to,
        cc: m.cc,
        reply_to: m.reply_to,
        text_body: m.text_body,
        blocked_remote: safe.as_ref().is_some_and(|s| s.blocked_remote),
        html: safe.map(|s| mail_core::html::wrap_document(&s.html, false, false)),
        attachments: m.attachments.into_iter().filter(|a| !a.inline).collect(),
        invites: m.invites,
        message_id: m.message_id,
        references: m.references,
        draft: Some(draft),
        phishing: Vec::new(),
        spam: Vec::new(),
        auth_results: None,
        unsubscribe: None,
    })
}

/// Quelltext einer Mail (Kopfzeilen und Rohdaten) zum Anzeigen. Nicht-UTF-8-Bytes werden ersetzt.
#[tauri::command]
async fn message_source(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<String, String> {
    let raw = state.engine()?.raw(&account_id, &folder, &id).await?;
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

/// Echte Anhänge einer Mail (Entwurf oder Postausgang) für den Editor, Base64-kodiert.
#[tauri::command]
async fn attachment_files(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<Vec<mail_core::OutgoingAttachment>, String> {
    let raw = state.engine()?.raw(&account_id, &folder, &id).await?;
    Ok(mail_core::parse::attachment_files(&raw))
}

/// Postausgang jetzt senden; gibt die Zahl der gesendeten Mails zurück.
#[tauri::command]
async fn send_outbox(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let engine = state.engine()?;
    let notify = Events(app);
    let mut sent = 0;
    for a in engine.accounts() {
        sent += engine.flush_outbox(&a.id, &notify, true).await?;
        notify.outbox(&a.id);
    }
    Ok(sent)
}

/// Blockierte Absender (Adressen oder `@domain`), für alle Konten.
#[tauri::command]
fn blocked_senders(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    state.engine()?.blocked_senders()
}

#[tauri::command]
fn set_blocked_senders(state: State<'_, AppState>, list: Vec<String>) -> Result<Vec<String>, String> {
    state.engine()?.set_blocked_senders(list)
}

/// Absender blockieren; vorhandene Mails von ihm wandern aus allen Posteingängen in Junk.
#[tauri::command]
async fn block_sender(app: AppHandle, state: State<'_, AppState>, entry: String) -> Result<usize, String> {
    let engine = state.engine()?;
    let n = engine.block_sender(&entry).await?;
    if n > 0 {
        for acc in engine.accounts() {
            let _ = app.emit("mail://changed", Changed { account_id: acc.id, folder: None });
        }
    }
    Ok(n)
}

#[tauri::command]
fn get_rules(state: State<'_, AppState>, account_id: String) -> Result<Vec<mail_core::rules::Rule>, String> {
    state.engine()?.rules(&account_id)
}

#[tauri::command]
fn set_rules(state: State<'_, AppState>, account_id: String, rules: Vec<mail_core::rules::Rule>) -> Result<(), String> {
    state.engine()?.set_rules(&account_id, rules)
}

/// Regeln jetzt auf den ganzen Posteingang anwenden; Anzahl betroffener Mails.
#[tauri::command]
async fn run_rules(app: AppHandle, state: State<'_, AppState>, account_id: String) -> Result<usize, String> {
    let n = state.engine()?.run_rules(&account_id).await?;
    let _ = app.emit("mail://changed", Changed { account_id, folder: None });
    Ok(n)
}

/// Wiedervorlage bis `until` (Unix-Sekunden); gibt den Ordner „Wiedervorlage“ zurück.
#[tauri::command]
async fn snooze_message(state: State<'_, AppState>, account_id: String, folder: String, id: String, until: i64, unless_reply: Option<bool>) -> Result<String, String> {
    state.engine()?.snooze(&account_id, &folder, &id, until, unless_reply.unwrap_or(false)).await
}

/// Zeitpunkte der Wiedervorlage für die Mails im Ordner „Wiedervorlage“ (Nachrichten-ID, Unix-Sekunden).
#[tauri::command]
async fn snooze_labels(state: State<'_, AppState>, account_id: String, folder: String) -> Result<Vec<(String, i64)>, String> {
    state.engine()?.snooze_labels(&account_id, &folder).await
}

#[tauri::command(async)]
fn list_snoozed(state: State<'_, AppState>, account_id: String) -> Result<Vec<engine::snooze::Snoozed>, String> {
    state.engine()?.snoozed(&account_id)
}

/// Zuletzt gewählte PST-Datei. Die Oberfläche bekommt nur den Namen; Vorschau und
/// Import lesen immer diese Datei, nie einen Pfad aus der WebView.
static PST_FILE: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

fn pst_file() -> Result<std::path::PathBuf, String> {
    PST_FILE.lock().unwrap().clone().ok_or_else(|| "Keine PST-Datei gewählt".into())
}

#[derive(Serialize)]
struct PstChosen {
    name: String,
    size: u64,
    folders: Vec<engine::pst_import::PstFolder>,
}

/// Dateiauswahl für den PST-Import, gleich mit Ordnervorschau.
#[tauri::command]
async fn choose_pst_file(app: AppHandle) -> Result<Option<PstChosen>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("Outlook-Datendatei importieren")
        .add_filter("Outlook-Datendatei", &["pst", "PST"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    let folders = engine::pst_import::preview(path.clone()).await?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    *PST_FILE.lock().unwrap() = Some(path);
    Ok(Some(PstChosen { name, size, folders }))
}

/// Importiert die gewählte PST-Datei in ein IMAP-Konto; Fortschritt über „mail://progress“.
#[tauri::command]
async fn import_pst(app: AppHandle, state: State<'_, AppState>, account_id: String) -> Result<engine::pst_import::PstImported, String> {
    let file = pst_file()?;
    let engine = state.engine()?;
    let notify = Events(app.clone());
    let result = engine.import_pst(&account_id, file, &notify).await?;
    *PST_FILE.lock().unwrap() = None;
    // Die neuen Ordner im Hintergrund abgleichen.
    tauri::async_runtime::spawn(async move {
        let notify = Events(app);
        if let Err(e) = engine.sync_account(&account_id, &notify).await {
            notify.error(&account_id, &e);
        }
    });
    Ok(result)
}

/// Merkt den Umzug vor und startet neu; kopiert wird beim Start, bevor etwas geöffnet ist.
#[tauri::command]
fn set_data_dir(app: AppHandle, path: Option<String>) -> Result<(), String> {
    paths::schedule_move(&app, path.as_deref().map(std::path::Path::new))?;
    app.restart()
}

/// Erster Start der portablen Version: Schlüsselbund oder Tresor mit Master-Passwort.
#[tauri::command]
async fn setup_secrets(app: AppHandle, state: State<'_, AppState>, mode: String, password: Option<String>) -> Result<(), String> {
    if *state.pending.read().unwrap() != Some(Pending::Choose) {
        return Err("Der Speicher ist bereits eingerichtet".into());
    }
    let dir = paths::data_dir(&app)?;
    let store: Arc<dyn SecretStore> = match mode.as_str() {
        "keyring" => {
            std::fs::write(paths::mode_file(&dir), "keyring\n").map_err(|e| e.to_string())?;
            Arc::new(OsKeyring)
        }
        "vault" => {
            let password = password.ok_or("Bitte ein Master-Passwort eingeben")?;
            let file = paths::vault_file(&dir);
            Arc::new(blocking(move || Vault::create(&file, &password)).await?)
        }
        _ => return Err("Unbekannte Speicherart".into()),
    };
    start(&app, &state, open_engine(&app, store))
}

/// Tresor mit dem Master-Passwort öffnen.
#[tauri::command]
async fn unlock_vault(app: AppHandle, state: State<'_, AppState>, password: String) -> Result<(), String> {
    if *state.pending.read().unwrap() != Some(Pending::Unlock) {
        return Err("Der Tresor ist bereits geöffnet".into());
    }
    let file = paths::vault_file(&paths::data_dir(&app)?);
    let vault = blocking(move || Vault::unlock(&file, &password)).await?;
    start(&app, &state, open_engine(&app, Arc::new(vault)))
}

/// Argon2id braucht bewusst Rechenzeit; nicht im Async-Thread ausführen.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, mail_auth::AuthError> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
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
        offline_months: mail_core::DEFAULT_OFFLINE_MONTHS,
        aliases: Vec::new(),
        trash_days: 0,
        junk_days: 0,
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

#[tauri::command]
async fn update_account(state: State<'_, AppState>, account_id: String, input: NewAccount) -> Result<Account, String> {
    let engine = state.engine()?;
    let old = engine.accounts().into_iter().find(|a| a.id == account_id).ok_or("Konto unbekannt")?;
    let name = if input.display_name.trim().is_empty() { input.email.clone() } else { input.display_name.trim().into() };
    let account = match old.auth {
        AuthMethod::OAuth2 { .. } => Account { display_name: name, ..old },
        AuthMethod::Password { .. } => {
            if input.imap_host.trim().is_empty() || input.email.trim().is_empty() {
                return Err("E-Mail-Adresse und IMAP-Server sind Pflichtfelder".into());
            }
            Account {
                display_name: name,
                email: input.email.trim().into(),
                incoming: IncomingConfig::Imap(ServerConfig { host: input.imap_host.trim().into(), port: input.imap_port, security: input.imap_security }),
                outgoing: ServerConfig { host: input.smtp_host.trim().into(), port: input.smtp_port, security: input.smtp_security },
                auth: AuthMethod::Password { username: input.username.trim().into() },
                ..old
            }
        }
    };
    engine.update_account(account, input.password).await
}

/// „Beenden“ im Hauptmenü: schließt die App ganz, auch das Tray-Symbol. Die Oberfläche
/// ruft das erst nach ihrer Rückfrage auf (offene Editoren, Postausgang).
#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// „Beenden“ aus dem Infobereich, solange die Oberfläche fragen soll.
static QUIT_PENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Beenden über das Tray-Menü. Läuft die Oberfläche, fragt sie wie beim Beenden aus dem
/// Hauptmenü nach. Ohne Oberfläche wird nur dann eine geöffnet, wenn es etwas zu fragen
/// gibt (Mails im Postausgang oder offene Editor-Fenster); sonst sofort beenden.
pub(crate) fn request_quit(app: &AppHandle) {
    if app.get_webview_window("main").is_some() {
        tray::show_main(app);
        let _ = app.emit_to("main", "app://quit-request", ());
        return;
    }
    let editors = app.webview_windows().keys().any(|l| l.starts_with("compose-"));
    let outbox = app.state::<AppState>().engine().ok().is_some_and(|e| {
        e.accounts().iter().any(|a| e.outbox(&a.id).is_ok_and(|o| !o.is_empty()))
    });
    if !editors && !outbox {
        app.exit(0);
        return;
    }
    QUIT_PENDING.store(true, std::sync::atomic::Ordering::Relaxed);
    tray::show_main(app);
}

/// Beim Start der Oberfläche: Soll sie gleich die Beenden-Frage zeigen?
#[tauri::command]
fn take_quit_request() -> bool {
    QUIT_PENDING.swap(false, std::sync::atomic::Ordering::Relaxed)
}

#[tauri::command]
fn set_display_name(state: State<'_, AppState>, account_id: String, name: String) -> Result<Account, String> {
    state.engine()?.set_display_name(&account_id, &name)
}

/// Weitere Absenderadressen eines Kontos (Auswahl im Feld „Von“).
#[tauri::command]
fn set_aliases(state: State<'_, AppState>, account_id: String, aliases: Vec<Address>) -> Result<Account, String> {
    state.engine()?.set_aliases(&account_id, &aliases)
}

/// Papierkorb und Junk nach so vielen Tagen automatisch leeren (0 = nie).
#[tauri::command]
fn set_auto_empty(app: AppHandle, state: State<'_, AppState>, account_id: String, trash_days: u32, junk_days: u32) -> Result<Account, String> {
    let engine = state.engine()?;
    let account = engine.set_auto_empty(&account_id, trash_days, junk_days)?;
    // Gleich abgleichen: Ab jetzt zählt die Liegezeit.
    tauri::async_runtime::spawn(async move {
        let _ = engine.sync_account(&account_id, &Events(app)).await;
    });
    Ok(account)
}

#[tauri::command(async)]
fn cache_info(state: State<'_, AppState>, account_id: String) -> Result<engine::CacheInfo, String> {
    state.engine()?.cache_info(&account_id)
}

#[tauri::command]
async fn clear_cache(app: AppHandle, state: State<'_, AppState>, account_id: String) -> Result<engine::CacheInfo, String> {
    let engine = state.engine()?;
    let e = engine.clone();
    let id = account_id.clone();
    // VACUUM kann bei großen Caches dauern: nicht im Hauptthread.
    tauri::async_runtime::spawn_blocking(move || e.clear_cache(&id)).await.map_err(|e| e.to_string())??;
    let notify = Events(app);
    notify.changed(engine::Changed { account_id: account_id.clone(), folder: None });
    let info = engine.cache_info(&account_id)?;
    tauri::async_runtime::spawn(async move {
        if let Err(e) = engine.sync_account(&account_id, &notify).await {
            notify.error(&account_id, &e);
        }
    });
    Ok(info)
}

#[tauri::command]
async fn compact_cache(state: State<'_, AppState>, account_id: String) -> Result<engine::CacheInfo, String> {
    let engine = state.engine()?;
    let e = engine.clone();
    let id = account_id.clone();
    tauri::async_runtime::spawn_blocking(move || e.compact_cache(&id)).await.map_err(|e| e.to_string())??;
    engine.cache_info(&account_id)
}

#[tauri::command(async)]
fn set_offline_months(app: AppHandle, state: State<'_, AppState>, account_id: String, months: u32) -> Result<(), String> {
    let engine = state.engine()?;
    engine.set_offline_months(&account_id, months)?;
    let id = account_id.clone();
    tauri::async_runtime::spawn(async move {
        let _ = engine.sync_account(&id, &Events(app)).await;
    });
    Ok(())
}

#[tauri::command]
async fn load_older(state: State<'_, AppState>, account_id: String, folder: String) -> Result<Vec<SummaryWithAvatar>, String> {
    Ok(state.engine()?.load_older(&account_id, &folder, 100).await?.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
fn list_events(state: State<'_, AppState>, from: i64, to: i64) -> Result<Vec<mail_core::CalEvent>, String> {
    state.engine()?.events(from, to)
}

#[tauri::command]
fn save_event(state: State<'_, AppState>, event: mail_core::CalEvent) -> Result<i64, String> {
    state.engine()?.save_event(&event)
}

#[tauri::command]
fn delete_event(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.engine()?.delete_event(id)
}

#[tauri::command(async)]
fn list_contacts(state: State<'_, AppState>) -> Result<Vec<mail_core::Contact>, String> {
    state.engine()?.contacts()
}

#[tauri::command]
fn save_contact(state: State<'_, AppState>, contact: mail_core::Contact) -> Result<i64, String> {
    state.engine()?.save_contact(&contact)
}

#[tauri::command]
fn delete_contact(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.engine()?.delete_contact(id)
}

#[tauri::command(async)]
fn sent_addresses(state: State<'_, AppState>, account_id: String, limit: Option<usize>) -> Result<Vec<mail_core::FrequentAddress>, String> {
    state.engine()?.sent_addresses(&account_id, limit.unwrap_or(500).clamp(1, 2000))
}

#[tauri::command(async)]
fn frequent_addresses(state: State<'_, AppState>, limit: Option<usize>) -> Result<Vec<mail_core::FrequentAddress>, String> {
    state.engine()?.frequent_addresses(limit.unwrap_or(50).clamp(1, 500))
}

#[tauri::command]
fn reorder_accounts(state: State<'_, AppState>, ids: Vec<String>) -> Result<(), String> {
    state.engine()?.reorder_accounts(&ids)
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

/// Eigene Microsoft-App (Client-ID, Mandant) aus Einstellungen › Konten.
#[tauri::command]
fn get_microsoft_app() -> mail_auth::oauth::MicrosoftApp {
    mail_auth::oauth::microsoft_app()
}

#[tauri::command]
fn set_microsoft_app(app: mail_auth::oauth::MicrosoftApp) -> Result<(), String> {
    mail_auth::oauth::save_microsoft_app(&app).map_err(|e| e.to_string())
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
    // Ausdrücklich gewünscht: auch abgelehnte Anmeldungen einmal neu versuchen.
    engine.clear_signed_out(None);
    netwatch::wake();
    tauri::async_runtime::spawn(async move { engine.sync_all(&Events(app)).await });
    Ok(())
}

/// Gleicht den angezeigten Ordner im Hintergrund ab (beim Öffnen, bei Fokus, regelmäßig).
/// Läuft schon ein Abgleich dieses Ordners, wird der Aufruf übersprungen.
#[tauri::command]
async fn sync_folder(app: AppHandle, state: State<'_, AppState>, account_id: String, folder: String) -> Result<(), String> {
    let engine = state.engine()?;
    let key = format!("{account_id}\u{0}{folder}");
    if !state.folder_syncs.lock().unwrap().insert(key.clone()) {
        return Ok(());
    }
    let busy = state.folder_syncs.clone();
    tauri::async_runtime::spawn(async move {
        // Fehler (etwa offline) still übergehen; der reguläre Abgleich meldet sie.
        let _ = engine.sync_folder(&account_id, &folder, &Events(app)).await;
        busy.lock().unwrap().remove(&key);
    });
    Ok(())
}

/// Die Oberfläche meldet den angezeigten Ordner; Änderungen darin kommen dann per IDLE sofort an.
#[tauri::command]
fn watch_folder(state: State<'_, AppState>, account_id: Option<String>, folder: Option<String>) {
    let next = account_id.zip(folder);
    state.watched.send_if_modified(|cur| {
        let changed = *cur != next;
        *cur = next.clone();
        changed
    });
}

#[tauri::command]
async fn move_message(state: State<'_, AppState>, account_id: String, folder: String, id: String, target: String) -> Result<engine::Moved, String> {
    state.engine()?.move_with_undo(&account_id, &folder, &id, &target).await
}

#[tauri::command]
async fn undo_move(state: State<'_, AppState>, undo: engine::UndoMove) -> Result<(), String> {
    state.engine()?.undo_move(&undo).await
}

#[tauri::command]
async fn copy_message(state: State<'_, AppState>, account_id: String, folder: String, id: String, target: String) -> Result<(), String> {
    state.engine()?.copy_message(&account_id, &folder, &id, &target).await
}

#[tauri::command]
async fn archive_message(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<engine::Moved, String> {
    state.engine()?.archive(&account_id, &folder, &id).await
}

#[tauri::command]
async fn junk_message(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<engine::Moved, String> {
    state.engine()?.junk(&account_id, &folder, &id).await
}

#[tauri::command]
async fn create_folder(state: State<'_, AppState>, account_id: String, parent: Option<String>, name: String) -> Result<String, String> {
    state.engine()?.create_folder(&account_id, parent.as_deref(), &name).await
}

#[tauri::command]
async fn rename_folder(
    state: State<'_, AppState>,
    account_id: String,
    path: String,
    parent: Option<String>,
    name: String,
) -> Result<String, String> {
    state.engine()?.rename_folder(&account_id, &path, parent.as_deref(), &name).await
}

#[tauri::command]
async fn delete_folder(state: State<'_, AppState>, account_id: String, path: String) -> Result<(), String> {
    state.engine()?.delete_folder(&account_id, &path).await
}

#[tauri::command(async)]
fn list_folders(state: State<'_, AppState>, account_id: String) -> Result<Vec<Folder>, String> {
    state.engine()?.folders(&account_id)
}

#[tauri::command(async)]
fn list_messages(
    state: State<'_, AppState>,
    account_id: String,
    folder: String,
    offset: Option<u32>,
    limit: Option<u32>,
) -> Result<Vec<SummaryWithAvatar>, String> {
    let limit = limit.unwrap_or(200).clamp(1, 20_000);
    Ok(state.engine()?.messages(&account_id, &folder, offset.unwrap_or(0), limit)?.into_iter().map(Into::into).collect())
}

#[tauri::command]
async fn search_messages(
    state: State<'_, AppState>,
    query: String,
    account_id: Option<String>,
    folder: Option<String>,
    local: Option<bool>,
) -> Result<Vec<SummaryWithAvatar>, String> {
    let engine = state.engine()?;
    let found = match (account_id, folder) {
        (Some(a), Some(f)) if local == Some(true) => engine.search_local(&a, Some(&f), &query, 2000)?,
        (Some(a), Some(f)) => engine.search_server(&a, &f, &query, 200).await?,
        _ => {
            let mut all = Vec::new();
            for a in engine.accounts() {
                all.extend(engine.search_local(&a.id, None, &query, 500)?);
            }
            all.sort_by(|x, y| y.date.cmp(&x.date));
            all.truncate(500);
            all
        }
    };
    Ok(found.into_iter().map(Into::into).collect())
}

#[tauri::command]
async fn get_message(
    state: State<'_, AppState>,
    account_id: String,
    folder: String,
    id: String,
    allow_remote: Option<bool>,
) -> Result<MessageView, String> {
    let engine = state.engine()?;
    let (m, raw) = engine.get_message(&account_id, &folder, &id).await?;
    let allow = allow_remote.unwrap_or(false);
    let is_draft = engine.folders(&account_id)?.iter().any(|f| f.path == folder && f.role == mail_core::FolderRole::Drafts);
    let draft = is_draft.then(|| {
        let info = mail_core::parse::draft_info(&raw);
        let html = m.html_body.as_deref().map(|h| {
            let images = mail_core::parse::inline_images(&raw).into_iter().map(|(cid, mime, data)| (cid, (mime, data))).collect();
            mail_core::html::sanitize_for_editor(h, images)
        });
        DraftView { id: info.id, bcc: info.bcc, html }
    });
    let safe = m.html_body.as_deref().map(|html| {
        let images = mail_core::parse::inline_images(&raw).into_iter().map(|(cid, mime, data)| (cid, (mime, data))).collect();
        mail_core::html::sanitize(html, images, allow)
    });
    let mut m = m;
    m.summary.verified = Some(mail_core::phishing::sender_verified(&m.auth_results, &m.summary.from.email));
    let phishing = mail_core::phishing::reasons(m.summary.from.name.as_deref(), &m.summary.from.email, &m.auth_results);
    let spam = mail_core::phishing::spam_reasons(m.summary.from.name.as_deref(), &m.summary.from.email, &m.summary.subject, &m.auth_results);
    Ok(MessageView {
        summary: m.summary.into(),
        to: m.to,
        cc: m.cc,
        reply_to: m.reply_to,
        text_body: m.text_body,
        blocked_remote: safe.as_ref().is_some_and(|s| s.blocked_remote && !allow),
        html: safe.map(|s| mail_core::html::wrap_document(&s.html, allow, false)),
        attachments: m.attachments.into_iter().filter(|a| !a.inline).collect(),
        invites: m.invites,
        message_id: m.message_id,
        references: m.references,
        draft,
        phishing,
        spam,
        auth_results: m.auth_results.into_iter().next(),
        unsubscribe: mail_core::parse::unsubscribe(&raw),
    })
}

/// Die Originalmail als HTML für das Zitat beim Antworten und Weiterleiten: Gestaltung und Bilder
/// bleiben erhalten. `None`, wenn die Mail kein HTML enthält. Externe Bilder lädt der Editor nur,
/// wenn sie für diese Mail freigegeben sind (`allow_remote`).
#[tauri::command]
async fn quote_source(state: State<'_, AppState>, account_id: String, folder: String, id: String, allow_remote: bool) -> Result<Option<String>, String> {
    let (m, raw) = state.engine()?.get_message(&account_id, &folder, &id).await?;
    Ok(m.html_body.as_deref().map(|html| {
        let images = mail_core::parse::inline_images(&raw).into_iter().map(|(cid, mime, data)| (cid, (mime, data))).collect();
        mail_core::html::quote(html, images, allow_remote)
    }))
}

/// Welche Wörterbücher die Rechtschreibprüfung auf diesem Gerät findet („de“, „en“).
#[tauri::command(async)]
fn spell_languages() -> Vec<&'static str> {
    spell::languages()
}

/// Prüft Wörter mit den Wörterbüchern des Systems und gibt die unbekannten zurück.
#[tauri::command(async)]
fn spell_check(words: Vec<String>) -> Vec<String> {
    spell::unknown(words)
}

/// Vorschläge für ein falsch geschriebenes Wort.
#[tauri::command(async)]
fn spell_suggest(word: String) -> Vec<String> {
    spell::suggest(&word)
}

/// Ergebnis von „Abbestellen“: erledigt (Ein-Klick oder Mail) oder eine Webseite zum Öffnen.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum UnsubscribeResult {
    Done { how: String },
    Open { url: String },
}

/// Newsletter abbestellen. Bevorzugt Ein-Klick (RFC 8058), sonst eine Abbestell-Mail über
/// den Postausgang; bleibt nur eine Webseite, öffnet die Oberfläche sie nach Rückfrage.
#[tauri::command]
async fn unsubscribe(app: AppHandle, state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<UnsubscribeResult, String> {
    let engine = state.engine()?;
    let raw = engine.raw(&account_id, &folder, &id).await?;
    let u = mail_core::parse::unsubscribe(&raw).ok_or("Diese Mail bietet kein Abbestellen an")?;
    if u.one_click {
        if let Some(url) = &u.https {
            mail_auth::web::unsubscribe_one_click(url).await?;
            return Ok(UnsubscribeResult::Done { how: "web".into() });
        }
    }
    if let Some(to) = &u.mailto {
        let draft = Draft {
            to: vec![Address { name: None, email: to.clone() }],
            subject: u.mailto_subject.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "unsubscribe".into()),
            text: "unsubscribe".into(),
            ..Default::default()
        };
        let qid = engine.queue(&account_id, &draft, 0)?;
        Events(app.clone()).outbox(&account_id);
        tauri::async_runtime::spawn(async move {
            engine.deliver_queued(&account_id, qid, &Events(app)).await;
        });
        return Ok(UnsubscribeResult::Done { how: "mail".into() });
    }
    match u.https {
        Some(url) => Ok(UnsubscribeResult::Open { url }),
        None => Err("Diese Mail bietet kein Abbestellen an".into()),
    }
}

/// Dateiendungen, die Briefkarsten nie direkt öffnet, nur speichert: Programme, Skripte,
/// Installationspakete, Datenträgerabbilder, Verknüpfungen und Office-Dateien mit Makros.
/// Muss zu `RISKY` in `ui/src/lib/attachments.ts` passen (ein Test vergleicht beide).
const RISKY: &[&str] = &[
    // Programme und Skripte
    "exe", "com", "bat", "cmd", "scr", "pif", "cpl", "js", "jse", "vbs", "vbe", "wsf", "wsh", "wsc", "ps1", "psm1",
    "hta", "jar", "jnlp", "dll", "ocx", "sh", "run", "appimage", "desktop", "app", "command", "py", "pyw",
    // Pakete und Abbilder
    "msi", "msp", "mst", "msix", "msixbundle", "appx", "appxbundle", "appinstaller", "application", "deb", "rpm",
    "flatpakref", "dmg", "pkg", "iso", "img", "vhd", "vhdx",
    // Verknüpfungen und Systemdateien, die Befehle auslösen
    "lnk", "url", "website", "webloc", "reg", "inf", "scf", "chm", "msc", "settingcontent-ms", "library-ms",
    "search-ms", "diagcab", "theme", "themepack",
    // Office mit Makros oder aktiven Inhalten
    "docm", "dotm", "xlsm", "xltm", "xlam", "xlsb", "xll", "pptm", "potm", "ppam", "ppsm", "sldm", "one", "iqy", "slk",
];

fn risky(name: &str) -> bool {
    // Windows ignoriert Punkte und Leerzeichen am Ende: „x.exe.“ startet wie „x.exe“.
    let name = name.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    name.rsplit_once('.').is_some_and(|(_, ext)| RISKY.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Dateiname aus der Oberfläche ohne Pfadteile und Sonderzeichen (kein Schreiben außerhalb des Zielordners).
fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean = base.trim().replace(|c: char| c.is_control() || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'), "_");
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();
    if clean.is_empty() { "Anhang".into() } else { clean }
}

/// Freier Dateiname in `dir`: „Name.pdf“, „Name (2).pdf“, …
fn free_path(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    let mut p = dir.join(name);
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    p
}

/// Download-Ordner des Systems, sonst `~/Downloads`.
fn downloads(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir().map(|h| h.join("Downloads")))
        .map_err(|e| format!("Download-Ordner nicht gefunden: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

#[derive(Serialize)]
struct SavedAttachment {
    path: String,
    risky: bool,
}

/// Zuletzt gewählter Ordner beim Speichern (für diese Sitzung), sonst Downloads.
static SAVE_DIR: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);
/// Dateien, die in dieser Sitzung über den Speichern-Dialog angelegt wurden („Im Ordner zeigen“).
static SAVED_FILES: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Fragt per Systemdialog, wohin ein Anhang gespeichert wird. `None`: abgebrochen.
fn ask_save_path(app: &AppHandle, name: &str) -> Result<Option<std::path::PathBuf>, String> {
    use tauri_plugin_dialog::DialogExt;
    let last = SAVE_DIR.lock().unwrap().clone().filter(|d| d.is_dir());
    let dir = match last {
        Some(d) => d,
        None => downloads(app)?,
    };
    let picked = app
        .dialog()
        .file()
        .set_title("Anhang speichern")
        .set_directory(&dir)
        .set_file_name(name)
        .blocking_save_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else { return Ok(None) };
    if let Some(parent) = path.parent() {
        *SAVE_DIR.lock().unwrap() = Some(parent.to_path_buf());
    }
    Ok(Some(path))
}

/// Schreibt den Anhang an den gewählten Ort und merkt ihn für „Im Ordner zeigen“.
fn write_saved(path: std::path::PathBuf, data: &[u8]) -> Result<SavedAttachment, String> {
    std::fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let out = SavedAttachment { path: path.display().to_string(), risky: risky(&name) };
    let mut saved = SAVED_FILES.lock().unwrap();
    if saved.len() >= 200 {
        saved.remove(0);
    }
    saved.push(path);
    Ok(out)
}

/// Speichert einen Anhang; ein Dialog fragt, wohin. `None`: abgebrochen.
#[tauri::command]
async fn save_attachment(app: AppHandle, state: State<'_, AppState>, account_id: String, folder: String, id: String, part: u32) -> Result<Option<SavedAttachment>, String> {
    let (name, _, data) = state.engine()?.attachment(&account_id, &folder, &id, part).await?;
    let Some(path) = ask_save_path(&app, &safe_name(&name))? else { return Ok(None) };
    write_saved(path, &data).map(Some)
}

/// Öffnet einen Anhang mit dem zuständigen Programm. Ausführbare Dateien nie.
#[tauri::command]
async fn open_attachment(app: AppHandle, state: State<'_, AppState>, account_id: String, folder: String, id: String, part: u32) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let (name, _, data) = state.engine()?.attachment(&account_id, &folder, &id, part).await?;
    let name = safe_name(&name);
    if risky(&name) {
        return Err(format!("„{name}“ könnte ein Programm sein und wird aus Sicherheitsgründen nicht direkt geöffnet. Bitte speichern und vorher prüfen."));
    }
    let dir = paths::temp_dir(&app)?;
    let path = free_path(&dir, &name);
    std::fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
    app.opener().open_path(path.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// Anhang aus dem Editor (noch nicht gesendet) speichern; ein Dialog fragt, wohin.
/// Asynchron, damit der Dialog nicht den Hauptthread blockiert.
#[tauri::command]
async fn save_file(app: AppHandle, name: String, data: String) -> Result<Option<SavedAttachment>, String> {
    let bytes = mail_core::parse::decode_base64(&data).ok_or("Datei nicht lesbar")?;
    let Some(path) = ask_save_path(&app, &safe_name(&name))? else { return Ok(None) };
    write_saved(path, &bytes).map(Some)
}

/// Anhang aus dem Editor mit dem zuständigen Programm öffnen. Ausführbare Dateien nie.
#[tauri::command(async)]
fn open_file(app: AppHandle, name: String, data: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let name = safe_name(&name);
    if risky(&name) {
        return Err(format!("„{name}“ könnte ein Programm sein und wird aus Sicherheitsgründen nicht direkt geöffnet. Bitte speichern und vorher prüfen."));
    }
    let bytes = mail_core::parse::decode_base64(&data).ok_or("Datei nicht lesbar")?;
    let dir = paths::temp_dir(&app)?;
    let path = free_path(&dir, &name);
    std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    app.opener().open_path(path.display().to_string(), None::<&str>).map_err(|e| e.to_string())
}

/// Zeigt eine gespeicherte Datei im Dateimanager.
#[tauri::command]
fn reveal_file(app: AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = downloads(&app)?;
    let p = std::path::Path::new(&path);
    if !p.starts_with(&dir) && !SAVED_FILES.lock().unwrap().iter().any(|s| s == p) {
        return Err("Nur gespeicherte Anhänge oder Dateien im Download-Ordner".into());
    }
    app.opener().reveal_item_in_dir(path).map_err(|e| e.to_string())
}

/// Öffnet einen Link aus einer Mail im Standardbrowser (nur http/https).
#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let parsed = url::Url::parse(&url).map_err(|_| "Ungültiger Link".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Nur Webadressen können geöffnet werden".into());
    }
    app.opener().open_url(parsed.as_str(), None::<&str>).map_err(|e| e.to_string())
}

/// Prüft einen Link online bei Google Safe Browsing (nur Hash-Präfixe gehen an Google).
#[tauri::command]
async fn check_link_online(state: State<'_, AppState>, url: String) -> Result<mail_auth::safebrowsing::Verdict, String> {
    let store = state.engine()?.secrets();
    let key = blocking(move || store.get(mail_auth::safebrowsing::KEY_NAME))
        .await?
        .ok_or("Kein API-Schlüssel für Google Safe Browsing hinterlegt")?;
    mail_auth::safebrowsing::check(&key, &url).await
}

/// Probeabfrage mit dem Schlüssel; klappt sie, wird er im Schlüsselbund bzw. Tresor gespeichert.
#[tauri::command]
async fn test_safe_browsing_key(state: State<'_, AppState>, key: String) -> Result<(), String> {
    let key = key.trim().to_string();
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("Der Schlüssel enthält ungültige Zeichen".into());
    }
    mail_auth::safebrowsing::test_key(&key).await?;
    let store = state.engine()?.secrets();
    blocking(move || store.set(mail_auth::safebrowsing::KEY_NAME, &key)).await
}

/// Ist ein Schlüssel für Safe Browsing hinterlegt?
#[tauri::command]
async fn safe_browsing_key_set(state: State<'_, AppState>) -> Result<bool, String> {
    let store = state.engine()?.secrets();
    Ok(blocking(move || store.get(mail_auth::safebrowsing::KEY_NAME)).await?.is_some())
}

/// Entfernt den Schlüssel für Safe Browsing.
#[tauri::command]
async fn clear_safe_browsing_key(state: State<'_, AppState>) -> Result<(), String> {
    let store = state.engine()?.secrets();
    blocking(move || store.delete(mail_auth::safebrowsing::KEY_NAME)).await
}

/// Sendet eine Nachricht; die Antwort ist eine Warnung oder `null`.
#[tauri::command]
async fn save_draft(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    draft: Draft,
    draft_id: String,
    replace_id: Option<String>,
) -> Result<(), String> {
    let engine = state.engine()?;
    let path = engine.save_draft(&account_id, draft, &draft_id, replace_id).await?;
    tauri::async_runtime::spawn(async move {
        let _ = engine.sync_folder(&account_id, &path, &Events(app)).await;
    });
    Ok(())
}

#[tauri::command]
async fn discard_draft(app: AppHandle, state: State<'_, AppState>, account_id: String, draft_id: String, replace_id: Option<String>) -> Result<(), String> {
    let engine = state.engine()?;
    remove_draft(&app, &engine, &account_id, &draft_id, replace_id).await
}

/// Entwurf entfernen. Der Zähler der Entwürfe sinkt sofort; danach gleicht der Ordner einmal
/// mit dem Server ab, damit er auch dann stimmt, wenn gerade nebenher abgeglichen wurde.
async fn remove_draft(app: &AppHandle, engine: &Arc<Engine>, account_id: &str, draft_id: &str, replace_id: Option<String>) -> Result<(), String> {
    let changed = || {
        let _ = app.emit("mail://changed", serde_json::json!({ "account_id": account_id, "folder": null }));
    };
    engine.draft_leaving(account_id);
    changed();
    let result = engine.discard_draft(account_id, draft_id, replace_id).await;
    changed();
    // Auch nach einem Fehler: Die Liste soll zeigen, was wirklich noch auf dem Server liegt.
    if let Ok(path) = engine.drafts_path(account_id) {
        let (engine, account, events) = (engine.clone(), account_id.to_string(), Events(app.clone()));
        tauri::async_runtime::spawn(async move {
            let _ = engine.sync_folder(&account, &path, &events).await;
        });
    }
    result
}

#[tauri::command]
async fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    draft: Draft,
    draft_id: Option<String>,
    replace_id: Option<String>,
    send_at: Option<i64>,
) -> Result<i64, String> {
    let engine = state.engine()?;
    // Sofort in den Postausgang, damit der Editor gleich schließt; gesendet wird im Hintergrund,
    // mit `send_at` erst zu diesem Zeitpunkt (Senden rückgängig, Später senden).
    let send_at = send_at.filter(|t| *t > chrono::Utc::now().timestamp()).unwrap_or(0);
    let id = engine.queue(&account_id, &draft, send_at)?;
    Events(app.clone()).outbox(&account_id);
    tauri::async_runtime::spawn(async move {
        let notify = Events(app.clone());
        // Der Inhalt liegt jetzt im Postausgang; der Entwurf wird nicht mehr gebraucht.
        if let Some(d) = draft_id {
            if let Err(e) = remove_draft(&app, &engine, &account_id, &d, replace_id).await {
                notify.error(&account_id, &format!("Der Entwurf konnte nicht entfernt werden: {e}"));
            }
        }
        let wait = send_at - chrono::Utc::now().timestamp();
        if wait > 0 {
            // Kurze Wartezeit (Rückgängig) hier abwarten; Späteres übernimmt `send_due`.
            if wait > 120 {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_secs(wait as u64)).await;
        }
        engine.deliver_queued(&account_id, id, &notify).await;
        if let Err(e) = engine.sync_sent(&account_id, &notify).await {
            notify.error(&account_id, &e);
        }
    });
    Ok(id)
}

/// „Rückgängig“ nach dem Senden: die Mail bleibt im Postausgang und wird nicht gesendet,
/// bis sie im Editor erneut gesendet oder verworfen wird.
#[tauri::command]
fn undo_send(state: State<'_, AppState>, account_id: String, id: i64) -> Result<(), String> {
    state.engine()?.undo_send(&account_id, id)
}

/// Sendezeitpunkt einer wartenden Mail ändern.
#[tauri::command]
fn schedule_outbox(app: AppHandle, state: State<'_, AppState>, account_id: String, id: i64, send_at: i64) -> Result<(), String> {
    if send_at <= chrono::Utc::now().timestamp() {
        return Err("Der Zeitpunkt liegt nicht in der Zukunft.".into());
    }
    state.engine()?.outbox_schedule(&account_id, id, send_at)?;
    Events(app).outbox(&account_id);
    Ok(())
}

#[tauri::command]
async fn set_seen(state: State<'_, AppState>, account_id: String, folder: String, id: String, seen: bool) -> Result<(), String> {
    state.engine()?.set_seen(&account_id, &folder, &id, seen).await
}

#[tauri::command]
async fn mark_folder_seen(state: State<'_, AppState>, account_id: String, folder: String) -> Result<(), String> {
    state.engine()?.mark_folder_seen(&account_id, &folder).await
}

#[tauri::command]
async fn empty_folder(state: State<'_, AppState>, account_id: String, folder: String) -> Result<(), String> {
    state.engine()?.empty_folder(&account_id, &folder).await
}

#[tauri::command]
fn set_notifications(state: State<'_, AppState>, enabled: bool, logos: Option<bool>) {
    state.notifications.store(enabled, std::sync::atomic::Ordering::Relaxed);
    if let Some(l) = logos {
        state.avatar_logos.store(l, std::sync::atomic::Ordering::Relaxed);
    }
}

#[tauri::command]
async fn set_flagged(state: State<'_, AppState>, account_id: String, folder: String, id: String, flagged: bool) -> Result<(), String> {
    state.engine()?.set_flagged(&account_id, &folder, &id, flagged).await
}

#[tauri::command]
async fn set_keyword(state: State<'_, AppState>, account_id: String, folder: String, id: String, keyword: String, on: bool) -> Result<bool, String> {
    state.engine()?.set_keyword(&account_id, &folder, &id, &keyword, on).await
}

#[tauri::command]
async fn delete_message(state: State<'_, AppState>, account_id: String, folder: String, id: String) -> Result<engine::Moved, String> {
    state.engine()?.delete(&account_id, &folder, &id).await
}

fn open_engine(app: &AppHandle, secrets_store: Arc<dyn SecretStore>) -> Result<Arc<Engine>, String> {
    let dir = paths::data_dir(app)?;
    let profile = paths::profile_id(&dir)?;
    let stores = cache::Stores::open(&dir, &profile, secrets_store.clone()).map_err(|e| {
        format!("{e}. Briefkarsten speichert Zugangsdaten und die Cache-Schlüssel im Schlüsselbund des Systems (unter Linux z. B. GNOME Keyring oder KWallet).")
    })?;
    Ok(Arc::new(Engine::new(stores, accounts::AccountFile::new(&dir), secrets_store)?))
}

/// Was beim Start passiert: installiert immer Schlüsselbund; portabel je nach Wahl.
fn initial(app: &AppHandle) -> (Result<Arc<Engine>, String>, Option<Pending>) {
    let Some(dir) = paths::portable_dir() else {
        return (open_engine(app, Arc::new(OsKeyring)), None);
    };
    if Vault::exists(&paths::vault_file(&dir)) {
        (Err("Tresor gesperrt".into()), Some(Pending::Unlock))
    } else if paths::mode_file(&dir).exists() {
        if let Err(e) = takeover::adopt_keyring(&dir, &OsKeyring, &mail_auth::secrets::ForeignKeyring::TEST) {
            return (Err(e), None);
        }
        (open_engine(app, Arc::new(OsKeyring)), None)
    } else {
        (Err("Speicher nicht eingerichtet".into()), Some(Pending::Choose))
    }
}

/// Engine übernehmen und den regelmäßigen Abgleich starten.
fn start(app: &AppHandle, state: &AppState, engine: Result<Arc<Engine>, String>) -> Result<(), String> {
    let engine = engine?;
    *state.engine.write().unwrap() = Ok(engine.clone());
    *state.pending.write().unwrap() = None;
    let handle = app.clone();
    let polling = engine.clone();
    tauri::async_runtime::spawn(async move {
        let notify = Events(handle);
        loop {
            polling.sync_all(&notify).await;
            tokio::time::sleep(SYNC_INTERVAL).await;
        }
    });
    // Geplante Mails (Später senden, auch nach einem Neustart) zu ihrem Zeitpunkt senden.
    let (handle, due) = (app.clone(), engine.clone());
    tauri::async_runtime::spawn(async move {
        let notify = Events(handle);
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            due.send_due(&notify).await;
        }
    });
    let texts = engine.clone();
    tauri::async_runtime::spawn(async move { texts.index_texts().await });
    start_idle(app.clone(), engine.clone());
    netwatch::spawn(engine.clone(), Events(app.clone()));
    // Abgleiche (auch per IDLE und beim Öffnen von Ordnern) hinterlassen freien, aber
    // nicht zurückgegebenen Speicher; alle 30 Sekunden ans System zurückgeben.
    tauri::async_runtime::spawn(async {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            memory::trim();
        }
    });
    tauri::async_runtime::spawn(watch_loop(app.clone(), engine, state.watched.subscribe()));
    Ok(())
}

/// Zweite IDLE-Verbindung auf den gerade angezeigten Ordner (der Posteingang hat seine eigene).
/// Wechselt der Ordner, wird die Verbindung beendet und für den neuen aufgebaut.
async fn watch_loop(app: AppHandle, engine: Arc<Engine>, mut rx: tokio::sync::watch::Receiver<Option<(String, String)>>) {
    let notify = Events(app);
    let mut wake = netwatch::subscribe();
    loop {
        let target = rx.borrow_and_update().clone();
        let Some((account, folder)) = target else {
            if rx.changed().await.is_err() {
                return;
            }
            continue;
        };
        // Abgelehnte Anmeldung: nicht erneut probieren, bis das Konto freigegeben ist.
        if engine.is_signed_out(&account) {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(60)) => {}
                r = rx.changed() => if r.is_err() { return },
                _ = wake.changed() => {}
            }
            continue;
        }
        let mut backend = match engine.idle_backend(&account).await {
            Ok(Some((b, inbox))) if inbox != folder => b,
            // Posteingang (läuft schon) oder kein IMAP: auf den nächsten Wechsel warten.
            Ok(_) => {
                if rx.changed().await.is_err() {
                    return;
                }
                continue;
            }
            Err(_) => {
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_secs(30)) => {}
                    r = rx.changed() => if r.is_err() { return },
                }
                continue;
            }
        };
        // Einige Runden auf derselben Verbindung, dann frisch anmelden (OAuth-Token).
        for _ in 0..4 {
            let res = tokio::select! {
                r = backend.idle(&folder, IDLE_TIMEOUT) => Some(r),
                _ = rx.changed() => None,
                // Aufgewacht oder Netz zurück: neu verbinden.
                _ = wake.changed() => None,
            };
            match res {
                // Ordner gewechselt: Verbindung aufgeben, neu beginnen.
                None => break,
                Some(Ok(true)) => {
                    let _ = engine.sync_folder(&account, &folder, &notify).await;
                }
                Some(Ok(false)) => {}
                Some(Err(MailError::NotImplemented(_))) => {
                    let _ = backend.disconnect().await;
                    if rx.changed().await.is_err() {
                        return;
                    }
                    break;
                }
                // Abgelehnt: Der Posteingang-IDLE entscheidet über die Abmeldung, hier nur aufhören.
                Some(Err(MailError::Auth(_))) => {
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(60)) => {}
                        _ = rx.changed() => {}
                    }
                    break;
                }
                Some(Err(_)) => {
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                        _ = rx.changed() => {}
                    }
                    break;
                }
            }
        }
        let _ = backend.disconnect().await;
    }
}

/// Hält für jedes IMAP-Konto eine IDLE-Verbindung auf den Posteingang offen,
/// damit neue Mails sofort erscheinen. Neue Konten kommen innerhalb einer Minute dazu.
fn start_idle(app: AppHandle, engine: Arc<Engine>) {
    use std::collections::HashSet;
    let running: Arc<std::sync::Mutex<HashSet<String>>> = Arc::default();
    tauri::async_runtime::spawn(async move {
        // Kurz warten, bis die App steht; IDLE hat eine eigene Verbindung.
        tokio::time::sleep(Duration::from_secs(5)).await;
        loop {
            for a in engine.accounts() {
                if running.lock().unwrap().insert(a.id.clone()) {
                    tauri::async_runtime::spawn(idle_loop(app.clone(), engine.clone(), a.id, running.clone()));
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

/// IDLE nach spätestens fünf Minuten erneuern: Router und NAT kappen ruhende Verbindungen
/// oft still, dann kämen keine Meldungen mehr an, bis die Verbindung neu aufgebaut wird.
const IDLE_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Wartezeit nach einem Fehler: beginnt bei 5 Sekunden, verdoppelt sich bis 5 Minuten.
const IDLE_BACKOFF_MIN: Duration = Duration::from_secs(5);
const IDLE_BACKOFF_MAX: Duration = Duration::from_secs(5 * 60);

async fn idle_loop(app: AppHandle, engine: Arc<Engine>, id: String, running: Arc<std::sync::Mutex<std::collections::HashSet<String>>>) {
    let notify = Events(app);
    let mut wake = netwatch::subscribe();
    let mut backoff = IDLE_BACKOFF_MIN;
    let next = |b: Duration| (b * 2).min(IDLE_BACKOFF_MAX);
    // OAuth: Ein abgelehntes Token wird einmal durch ein frisches ersetzt, erst dann gilt
    // die Anmeldung als abgelehnt.
    let mut fresh_token_tried = false;
    while engine.has_account(&id) {
        // Abgelehnte Anmeldung: nicht erneut probieren, bis jemand das Konto freigibt.
        if engine.is_signed_out(&id) {
            netwatch::sleep_or_wake(&mut wake, Duration::from_secs(60)).await;
            continue;
        }
        let (mut backend, inbox) = match engine.idle_backend(&id).await {
            Ok(Some(b)) => b,
            // Kein IMAP: nie wieder versuchen (Konto bleibt als „läuft“ markiert).
            Ok(None) => return,
            Err(_) => {
                netwatch::sleep_or_wake(&mut wake, backoff).await;
                backoff = next(backoff);
                continue;
            }
        };
        // Nach (Wieder-)Verbinden einmal nachsehen: Während die Verbindung weg war, kann
        // etwas angekommen sein, das IDLE nicht mehr gemeldet hat.
        if let Err(e) = engine.sync_inbox(&id, &notify).await {
            notify.error(&id, &e);
        }
        // Einige Runden auf derselben Verbindung, dann frisch anmelden (OAuth-Token).
        for _ in 0..12 {
            let res = tokio::select! {
                r = backend.idle(&inbox, IDLE_TIMEOUT) => Some(r),
                // Aufgewacht oder Netz zurück: Die Verbindung ist vermutlich tot, neu aufbauen.
                _ = wake.changed() => None,
            };
            match res {
                None => {
                    backoff = IDLE_BACKOFF_MIN;
                    break;
                }
                Some(Ok(changed)) => {
                    backoff = IDLE_BACKOFF_MIN;
                    fresh_token_tried = false;
                    if changed {
                        if let Err(e) = engine.sync_inbox(&id, &notify).await {
                            notify.error(&id, &e);
                        }
                    }
                }
                Some(Err(MailError::NotImplemented(_))) => return,
                Some(Err(e @ MailError::Auth(_))) => {
                    if engine.is_oauth(&id) && !fresh_token_tried {
                        fresh_token_tried = true;
                        engine.forget_token(&id).await;
                    } else {
                        engine.sign_out(&id);
                        notify.error(&id, &e.to_string());
                    }
                    break;
                }
                Some(Err(_)) => {
                    netwatch::sleep_or_wake(&mut wake, backoff).await;
                    backoff = next(backoff);
                    break;
                }
            }
            if !engine.has_account(&id) {
                break;
            }
        }
        let _ = backend.disconnect().await;
    }
    running.lock().unwrap().remove(&id);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Muss vor allen Threads laufen (Umgebungsvariablen für WebKitGTK).
    memory::webkit_env();
    memory::limit_arenas();
    tauri::Builder::default()
        // Zweiter Start (etwa während die App im Infobereich läuft): vorhandenes Fenster zeigen.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().pubkey(update::pubkey()).build())
        .manage(tray::TrayState::default())
        .on_window_event(|window, event| {
            // Minimiert: WebView2 soll Speicher freigeben (nur Windows, siehe memory.rs).
            if let tauri::WindowEvent::Resized(_) = event {
                if let Some(w) = window.app_handle().get_webview_window(window.label()) {
                    memory::set_low_memory(&w, window.is_minimized().unwrap_or(false));
                }
                winstate::track(window, None);
            }
            // Position, Größe und „maximiert“ des Hauptfensters merken (siehe winstate.rs).
            if let tauri::WindowEvent::Moved(pos) = event {
                winstate::track(window, Some(*pos));
            }
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if window.label() == "main" {
                    winstate::persist(window.app_handle());
                }
            }
            // Im Hintergrund weiterlaufen: Schließen entfernt die Oberfläche samt WebView aus dem
            // Speicher, nur Abgleich, IDLE und Tray bleiben (siehe `run`, ExitRequested).
            // Der zusätzliche IDLE-Zugang auf den zuletzt angezeigten Ordner wird beendet.
            if let tauri::WindowEvent::Destroyed = event {
                if window.label() == "main" {
                    winstate::persist(window.app_handle());
                    if let Some(state) = window.app_handle().try_state::<AppState>() {
                        let _ = state.watched.send(None);
                    }
                    memory::trim();
                }
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            memory::init(&handle);
            open_main(&handle)?;
            paths::clear_temp(&handle);
            mailnotify::setup(&handle);
            if let Ok(dir) = paths::data_dir(&handle) {
                let _ = winnotify::register(&handle.config().identifier, &dir);
                mail_auth::oauth::set_override_file(dir.join("oauth.json"));
            }
            let (engine, pending) = initial(&handle);
            let state = AppState {
                engine: RwLock::new(Err("Speicher nicht geöffnet".into())),
                pending: RwLock::new(pending),
                notifications: std::sync::atomic::AtomicBool::new(true),
                avatar_logos: std::sync::atomic::AtomicBool::new(true),
                portable: paths::portable_dir().is_some(),
                oauth_cancel: Arc::new(tokio::sync::Notify::new()),
                folder_syncs: Default::default(),
                watched: tokio::sync::watch::channel(None).0,
                compose_inits: Default::default(),
            };
            if pending.is_none() {
                if let Err(e) = start(&handle, &state, engine) {
                    *state.engine.write().unwrap() = Err(e);
                }
            }
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_status,
            favicons::favicon,
            memory::hardware_acceleration,
            memory::gpu_active,
            memory::set_hardware_acceleration,
            titlebar::set_own_titlebar,
            fonts::system_fonts,
            update::check_update,
            update::download_update,
            update::apply_update,
            takeover::take_over,
            takeover::take_over_done,
            data_location,
            choose_data_dir,
            choose_old_dir,
            set_data_dir,
            choose_pst_file,
            list_outbox,
            snooze_message,
            list_snoozed,
            snooze_labels,
            blocked_senders,
            set_blocked_senders,
            block_sender,
            undo_send,
            unsubscribe,
            get_rules,
            set_rules,
            run_rules,
            remove_outbox,
            get_outbox_message,
            attachment_files,
            message_source,
            send_outbox_item,
            hold_outbox,
            schedule_outbox,
            quote_source,
            spell_languages,
            spell_check,
            spell_suggest,
            open_compose_window,
            take_compose_init,
            save_file,
            open_file,
            send_outbox,
            import_pst,
            setup_secrets,
            unlock_vault,
            list_accounts,
            suggest_servers,
            add_account,
            oauth_providers,
            get_microsoft_app,
            check_link_online,
            test_safe_browsing_key,
            safe_browsing_key_set,
            clear_safe_browsing_key,
            list_contacts,
            list_events,
            save_event,
            delete_event,
            save_contact,
            delete_contact,
            frequent_addresses,
            sent_addresses,
            cache_info,
            clear_cache,
            compact_cache,
            set_microsoft_app,
            add_oauth_account,
            cancel_oauth,
            remove_account,
            sync_now,
            sync_folder,
            watch_folder,
            update_account,
            reorder_accounts,
            move_message,
            undo_move,
            copy_message,
            junk_message,
            archive_message,
            create_folder,
            rename_folder,
            delete_folder,
            list_folders,
            list_messages,
            load_older,
            set_offline_months,
            set_display_name,
            set_aliases,
            set_auto_empty,
            quit_app,
            take_quit_request,
            get_message,
            search_messages,
            set_seen,
            mark_folder_seen,
            empty_folder,
            set_flagged,
            set_keyword,
            save_attachment,
            open_attachment,
            reveal_file,
            open_link,
            set_notifications,
            tray::set_background,
            tray::set_unread,
            test_notification,
            delete_message,
            send_message,
            save_draft,
            discard_draft
        ])
        .build(tauri::generate_context!())
        .expect("Briefkarsten konnte nicht gestartet werden")
        .run(|app, event| {
            // Beim Beenden die Fensterlage sichern (das Fenster ist dann womöglich schon weg).
            if let tauri::RunEvent::Exit = event {
                winstate::persist(app);
            }
            // Letztes Fenster zu, aber „im Hintergrund weiterlaufen“ ist an: nicht beenden.
            // „Beenden“ im Menü ruft `exit(0)` und trägt deshalb einen Code.
            if let tauri::RunEvent::ExitRequested { code: None, api, .. } = event {
                if tray::keep_running(app) {
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    #[test]
    fn riskante_anhaenge() {
        for n in ["x.exe", "X.EXE", "x.exe.", "x.exe . ", "a.pdf.lnk", "Rechnung.docm", "b.url"] {
            assert!(super::risky(n), "{n}");
        }
        for n in ["x.pdf", "bild.jpg", "exe", "Tabelle.xlsx"] {
            assert!(!super::risky(n), "{n}");
        }
        // Die Oberfläche fragt mit derselben Liste, ob sie „Öffnen“ anbietet.
        let ts = include_str!("../../ui/src/lib/attachments.ts");
        let list = ts.split("RISKY = \"").nth(1).and_then(|s| s.split('"').next()).unwrap();
        assert_eq!(list.split(' ').collect::<std::collections::BTreeSet<_>>(), super::RISKY.iter().copied().collect());
    }

    #[test]
    fn safe_names() {
        assert_eq!(super::safe_name("../../etc/passwd"), "passwd");
        assert_eq!(super::safe_name("C:\\x\\a?.pdf"), "a_.pdf");
        assert_eq!(super::safe_name(".."), "Anhang");
        assert_eq!(super::safe_name("Bericht.pdf"), "Bericht.pdf");
    }
}
