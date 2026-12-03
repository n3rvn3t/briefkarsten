//! Installierte Systemschriften für die Schriftart-Auswahl im Mail-Editor.

use std::sync::OnceLock;

static FONTS: OnceLock<Vec<String>> = OnceLock::new();

/// Familiennamen aller installierten Schriften, alphabetisch und ohne Doppelte.
/// Das Einlesen dauert je nach System einen Moment, daher einmal pro Start.
#[tauri::command]
pub async fn system_fonts() -> Vec<String> {
    if let Some(f) = FONTS.get() {
        return f.clone();
    }
    let list = tauri::async_runtime::spawn_blocking(read_fonts).await.unwrap_or_default();
    FONTS.get_or_init(|| list).clone()
}

fn read_fonts() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    families(db.faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())))
}

/// Bereinigt die Namen: versteckte Systemschriften (macOS, beginnen mit „.“) und
/// Leereinträge fallen weg, Groß-/Kleinschreibung zählt beim Sortieren nicht.
fn families(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = names
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty() && !n.starts_with('.'))
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_and_sorts() {
        let raw = ["Verdana", ".SF NS", "arial", "Arial", "", "  Georgia "].map(String::from);
        assert_eq!(families(raw.into_iter()), ["arial", "Georgia", "Verdana"]);
    }

    #[test]
    fn reads_installed_fonts() {
        // In CI und auf Entwicklerrechnern ist immer mindestens eine Schrift installiert.
        let f = read_fonts();
        assert!(!f.is_empty());
        assert!(f.windows(2).all(|w| w[0].to_lowercase() <= w[1].to_lowercase()));
    }
}
