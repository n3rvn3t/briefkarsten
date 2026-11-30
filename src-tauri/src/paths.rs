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
