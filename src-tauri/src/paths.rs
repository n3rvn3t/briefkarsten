//! Speicherorte. Portabler Modus (Windows-ZIP): Liegt neben der EXE eine Datei
//! `portable.txt` oder ein Ordner `data`, bleiben alle Daten in `data/`.

use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub fn portable_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let data = exe_dir.join("data");
    (exe_dir.join("portable.txt").exists() || data.is_dir()).then_some(data)
}

pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = match portable_dir() {
        Some(d) => d,
        None => app.path().app_data_dir().map_err(|e| e.to_string())?,
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("Datenordner {}: {e}", dir.display()))?;
    Ok(dir)
}

/// Kennung des Datenprofils. Jeder Datenordner bekommt eine eigene, zufällige ID,
/// damit eine portable Kopie (z. B. auf einem USB-Stick) ihren eigenen
/// Cache-Schlüssel im Schlüsselbund nutzt und nicht mit einer installierten
/// Version oder einer zweiten Kopie kollidiert. Bewusst nicht vom Pfad
/// abgeleitet, weil sich der Laufwerksbuchstabe eines Sticks ändern kann.
pub fn profile_id(dir: &std::path::Path) -> Result<String, String> {
    if portable_dir().is_none() {
        return Ok("default".into());
    }
    let file = dir.join("profile.id");
    if let Ok(id) = std::fs::read_to_string(&file) {
        let id = id.trim();
        if !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(format!("portable-{id}"));
        }
    }
    let mut raw = [0u8; 8];
    getrandom::fill(&mut raw).map_err(|e| format!("Zufallsgenerator: {e}"))?;
    let id: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&file, &id).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(format!("portable-{id}"))
}

/// WebView-Daten (Cookies, Cache, WebView2-Profil) im portablen Modus ebenfalls
/// in `data/`, damit auf dem Rechner nichts zurückbleibt.
pub fn webview_dir() -> Option<PathBuf> {
    portable_dir().map(|d| d.join("webview"))
}

/// Tresor mit Master-Passwort (nur portabel).
pub fn vault_file(dir: &std::path::Path) -> PathBuf {
    dir.join("vault.json")
}

/// Merker, dass die portable Kopie den Schlüsselbund des Systems nutzt.
pub fn mode_file(dir: &std::path::Path) -> PathBuf {
    dir.join("secrets.mode")
}

/// Ordner für geöffnete Anhänge; wird bei jedem Start geleert.
pub fn temp_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = data_dir(app)?.join("tmp");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

pub fn clear_temp(app: &AppHandle) {
    if let Ok(dir) = data_dir(app) {
        let _ = std::fs::remove_dir_all(dir.join("tmp"));
    }
}
