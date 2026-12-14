//! Position, Größe, Monitor und „maximiert“ des Hauptfensters merken und beim nächsten
//! Öffnen wiederherstellen (beim Start und wenn das Fenster aus dem Infobereich neu
//! aufgebaut wird).
//!
//! Gemerkt wird laufend aus den Fensterereignissen (verschoben, Größe geändert), weil das
//! Fenster beim Schließen in den Infobereich oder beim Beenden schon weg sein kann, wenn
//! man es abfragen möchte. Geschrieben wird beim Schließen, beim Zerstören und beim Beenden.
//!
//! Wayland erlaubt Programmen nicht, ihre Position abzufragen oder zu setzen. Dort kommen
//! keine „verschoben“-Ereignisse; gemerkt werden dann nur Größe und „maximiert“, und die
//! Position bestimmt der Fenstermanager.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, PhysicalPosition, PhysicalSize, WebviewWindow};

const FILE: &str = "fenster.json";

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WinState {
    /// Linke obere Ecke (physische Pixel) im nicht maximierten Zustand; fehlt unter Wayland.
    pub x: Option<i32>,
    pub y: Option<i32>,
    /// Innere Größe (physische Pixel) im nicht maximierten Zustand.
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// Zuletzt bekannter Zustand des Hauptfensters.
static CURRENT: Mutex<Option<WinState>> = Mutex::new(None);

fn file(app: &AppHandle) -> Option<PathBuf> {
    crate::paths::data_dir(app).ok().map(|d| d.join(FILE))
}

fn load(app: &AppHandle) -> Option<WinState> {
    let raw = std::fs::read(file(app)?).ok()?;
    serde_json::from_slice::<WinState>(&raw).ok().filter(|s| s.width >= 200 && s.height >= 150)
}

/// Rechteck eines Monitors: (x, y, Breite, Höhe) in physischen Pixeln.
type Rect = (i32, i32, u32, u32);

/// Liegt die Titelleiste des gemerkten Fensters (oben, ein Stück weit) auf einem der
/// angeschlossenen Monitore? Sonst (Monitor abgesteckt) die Position nicht übernehmen,
/// damit das Fenster nicht unerreichbar außerhalb landet.
pub fn on_screen(s: &WinState, monitors: &[Rect]) -> bool {
    let (Some(x), Some(y)) = (s.x, s.y) else { return false };
    // Punkt etwas rechts unterhalb der linken oberen Ecke: dort liegt die Titelleiste.
    let (px, py) = (x.saturating_add((s.width / 2).min(100) as i32), y.saturating_add(10));
    monitors.iter().any(|&(mx, my, mw, mh)| px >= mx && py >= my && px < mx + mw as i32 && py < my + mh as i32)
}

/// Gemerkten Zustand auf ein frisch gebautes, noch unsichtbares Hauptfenster anwenden.
pub fn restore(app: &AppHandle, w: &WebviewWindow) {
    let Some(s) = load(app) else { return };
    *CURRENT.lock().unwrap() = Some(s);
    let monitors: Vec<Rect> = w
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height))
        .collect();
    let _ = w.set_size(PhysicalSize::new(s.width, s.height));
    if on_screen(&s, &monitors) {
        let _ = w.set_position(PhysicalPosition::new(s.x.unwrap_or(0), s.y.unwrap_or(0)));
    }
    if s.maximized {
        let _ = w.maximize();
    }
}

/// Bei „verschoben“ und „Größe geändert“: aktuellen Zustand übernehmen.
pub fn track(w: &tauri::Window, moved: Option<PhysicalPosition<i32>>) {
    if w.label() != "main" || w.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = w.is_maximized().unwrap_or(false);
    let mut cur = CURRENT.lock().unwrap();
    let mut s = cur.unwrap_or_default();
    s.maximized = maximized;
    // Maximiert nur den Schalter merken; Größe und Position bleiben die des normalen
    // Fensters, damit „Verkleinern“ nach dem nächsten Start wieder dorthin zurückgeht.
    if !maximized {
        if let Ok(size) = w.inner_size() {
            if size.width > 0 && size.height > 0 {
                s.width = size.width;
                s.height = size.height;
            }
        }
        if let Some(p) = moved {
            s.x = Some(p.x);
            s.y = Some(p.y);
        }
    }
    if s.width > 0 {
        *cur = Some(s);
    }
}

/// Gemerkten Zustand in den Datenordner schreiben.
pub fn persist(app: &AppHandle) {
    let Some(s) = *CURRENT.lock().unwrap() else { return };
    let Some(path) = file(app) else { return };
    if let Ok(json) = serde_json::to_vec_pretty(&s) {
        let _ = std::fs::write(path, json);
    }
}

/// Hilfsfunktion für den Aufbau des Hauptfensters: gemerkten Zustand anwenden und zeigen.
pub fn show_restored(app: &AppHandle, w: &WebviewWindow) {
    restore(app, w);
    let _ = w.show();
    // Unter manchen Fenstermanagern greift „maximieren“ erst am sichtbaren Fenster.
    if CURRENT.lock().unwrap().is_some_and(|s| s.maximized) && !w.is_maximized().unwrap_or(false) {
        let _ = w.maximize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(x: i32, y: i32) -> WinState {
        WinState { x: Some(x), y: Some(y), width: 1200, height: 800, maximized: false }
    }

    #[test]
    fn position_nur_auf_vorhandenem_monitor() {
        let zwei = [(0, 0, 2560, 1440), (2560, 0, 1920, 1080)];
        assert!(on_screen(&st(100, 100), &zwei));
        // Zweiter Monitor rechts daneben.
        assert!(on_screen(&st(3000, 50), &zwei));
        // Zweiter Monitor abgesteckt: Position verwerfen.
        assert!(!on_screen(&st(3000, 50), &zwei[..1]));
        // Monitor links vom Hauptmonitor (negative Koordinaten).
        assert!(on_screen(&st(-1800, 20), &[(-1920, 0, 1920, 1080), (0, 0, 2560, 1440)]));
        // Ohne Position (Wayland) nie setzen.
        assert!(!on_screen(&WinState { x: None, y: None, ..st(0, 0) }, &zwei));
    }

    #[test]
    fn datei_rundreise() {
        let s = WinState { x: Some(-5), y: Some(30), width: 1400, height: 900, maximized: true };
        let back: WinState = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}
