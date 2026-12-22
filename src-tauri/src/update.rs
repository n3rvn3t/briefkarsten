//! Updates über GitHub-Releases. Die Release-Pipeline signiert Setup (Windows)
//! und AppImage (Linux) und legt eine `latest.json` dazu. Installiert wird nur,
//! wenn die Signatur zum öffentlichen Schlüssel in `updater.pub` passt.
//! Portable Version, .deb und Arch-Paket werden nur benachrichtigt: Dort
//! kümmert sich der Nutzer bzw. der Paketmanager um den Austausch.

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

/// Öffentlicher Schlüssel der Release-Signatur (minisign, Base64). Leer heißt:
/// Dieser Build kann Updates nur melden, nicht installieren.
pub const PUBKEY: &str = include_str!("../updater.pub");

pub fn pubkey() -> &'static str {
    PUBKEY.trim()
}

/// „Briefkarsten Neu“ ist ein Testbuild ohne eigene Releases. Das `latest.json` im Repo gehört
/// zum bisherigen Briefkarsten und würde es über diese Installation legen. Deshalb fragt dieser
/// Build nichts ab und installiert nichts (auch in `tauri.conf.json` steht keine Adresse).
const ENABLED: bool = false;

const RELEASES: &str = "https://github.com/n3rvn3t/briefkarsten/releases/latest";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current: String,
    pub notes: String,
    /// Kann diese Installation das Update selbst einspielen?
    pub can_install: bool,
    pub url: String,
}

#[derive(Serialize, Clone)]
struct Progress {
    done: u64,
    total: Option<u64>,
}

/// Lässt sich diese Installation über den Updater austauschen?
fn installable() -> bool {
    if !ENABLED || pubkey().is_empty() {
        return false;
    }
    if cfg!(windows) {
        // Nur das NSIS-Setup legt den Deinstaller neben die EXE; MSI und die
        // portable ZIP würden sonst doppelt installiert. Ein `data`-Ordner neben
        // der Setup-Installation (etwa aus der portablen Version übernommen)
        // stört nicht: Das Setup ersetzt nur die Programmdateien.
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join("uninstall.exe").exists()))
            .unwrap_or(false)
    } else if cfg!(target_os = "linux") {
        std::env::var_os("APPIMAGE").is_some()
    } else {
        false
    }
}

/// Fragt das neueste Release ab. `None`, wenn die laufende Version aktuell ist.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    if !ENABLED {
        return Ok(None);
    }
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| format!("Update-Prüfung fehlgeschlagen: {e}"))?;
    Ok(update.map(|u| UpdateInfo {
        version: u.version.clone(),
        current: u.current_version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        can_install: installable(),
        url: RELEASES.into(),
    }))
}

/// Geladenes und geprüftes Update, bis der Nutzer dem Neustart zustimmt.
static READY: std::sync::Mutex<Option<(tauri_plugin_updater::Update, Vec<u8>)>> = std::sync::Mutex::new(None);

/// Lädt das Update und prüft die Signatur, installiert aber noch nicht.
/// Fortschritt kommt als Ereignis `update://progress`. Gibt die geladene Version zurück.
#[tauri::command]
pub async fn download_update(app: AppHandle) -> Result<String, String> {
    if !installable() {
        return Err("Diese Installation kann sich nicht selbst aktualisieren. Bitte das neue Paket von GitHub laden.".into());
    }
    if let Some((u, _)) = READY.lock().unwrap().as_ref() {
        return Ok(u.version.clone());
    }
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| format!("Update-Prüfung fehlgeschlagen: {e}"))? else {
        return Err("Es gibt kein neueres Update.".into());
    };
    let mut done = 0u64;
    let events = app.clone();
    // `download` prüft die Signatur gegen `updater.pub`, bevor es die Bytes herausgibt.
    let bytes = update
        .download(
            move |chunk, total| {
                done += chunk as u64;
                let _ = events.emit("update://progress", Progress { done, total });
            },
            || {},
        )
        .await
        .map_err(|e| format!("Update fehlgeschlagen: {e}"))?;
    let version = update.version.clone();
    *READY.lock().unwrap() = Some((update, bytes));
    Ok(version)
}

/// Installiert das zuvor geladene Update und startet neu. Nur nach Zustimmung aufrufen.
#[tauri::command]
pub fn apply_update(app: AppHandle) -> Result<(), String> {
    let Some((update, bytes)) = READY.lock().unwrap().take() else {
        return Err("Kein geladenes Update vorhanden.".into());
    };
    update.install(bytes).map_err(|e| format!("Update fehlgeschlagen: {e}"))?;
    app.restart()
}
