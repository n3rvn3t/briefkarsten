//! Fensterleiste: Die App zeichnet ihre eigene (Standard, `TitleBar.svelte`), oder das
//! Betriebssystem setzt seine Leiste über das Fenster.
//!
//! Die Wahl steht zusätzlich zu den Einstellungen der Oberfläche in einer Datei, weil sie
//! schon beim Anlegen eines Fensters feststehen muss. Sonst blitzte die falsche Leiste auf.

use tauri::{AppHandle, Manager};

const FILE: &str = "fensterleiste.txt";
const SYSTEM: &str = "system";

fn own_from(raw: Option<&str>) -> bool {
    raw.map(str::trim) != Some(SYSTEM)
}

/// Zeichnet die App die Fensterleiste selbst?
pub fn own(app: &AppHandle) -> bool {
    let raw = crate::paths::data_dir(app).ok().and_then(|d| std::fs::read_to_string(d.join(FILE)).ok());
    own_from(raw.as_deref())
}

/// Wahl merken und sofort auf alle offenen Fenster anwenden.
#[tauri::command]
pub fn set_own_titlebar(app: AppHandle, own: bool) -> Result<(), String> {
    if self::own(&app) != own {
        let dir = crate::paths::data_dir(&app)?;
        std::fs::write(dir.join(FILE), if own { "eigene" } else { SYSTEM }).map_err(|e| e.to_string())?;
    }
    for w in app.webview_windows().values() {
        if w.is_decorated().unwrap_or(own) == own {
            w.set_decorations(!own).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigene_leiste_ist_standard() {
        assert!(own_from(None));
        assert!(own_from(Some("eigene")));
        assert!(!own_from(Some("system\n")));
    }
}
