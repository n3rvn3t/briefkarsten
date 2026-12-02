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
    if pubkey().is_empty() {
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

/// Lädt das Update, prüft die Signatur, installiert es und startet neu.
/// Fortschritt kommt als Ereignis `update://progress`.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    if !installable() {
        return Err("Diese Installation kann sich nicht selbst aktualisieren. Bitte das neue Paket von GitHub laden.".into());
    }
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| format!("Update-Prüfung fehlgeschlagen: {e}"))? else {
        return Err("Es gibt kein neueres Update.".into());
    };
    let mut done = 0u64;
    let events = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                done += chunk as u64;
                let _ = events.emit("update://progress", Progress { done, total });
            },
            || {},
        )
        .await
        .map_err(|e| format!("Update fehlgeschlagen: {e}"))?;
    app.restart()
}
