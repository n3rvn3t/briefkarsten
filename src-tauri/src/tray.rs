//! Hinweis auf ungelesene Mails in Taskleiste und Infobereich (Tray) sowie
//! „im Hintergrund weiterlaufen“: Schließen entfernt dann die Oberfläche, die App läuft im Infobereich weiter.
//!
//! Die Oberfläche meldet die Zahl ungelesener Mails in den Posteingängen
//! (`set_unread`) und die Einstellung (`set_background`).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const TRAY: &[u8] = include_bytes!("../icons/tray.png");
const TRAY_NEW: &[u8] = include_bytes!("../icons/tray-new.png");
#[cfg(windows)]
const OVERLAY: &[u8] = include_bytes!("../icons/overlay-mail.png");

#[derive(Default)]
pub struct TrayState {
    /// Schließen versteckt das Fenster, die App läuft im Infobereich weiter.
    background: AtomicBool,
    unread: AtomicU32,
    icon: Mutex<Option<TrayIcon>>,
}

/// Holt das Hauptfenster nach vorn (auch wenn es minimiert ist). Wurde es in den
/// Infobereich geschlossen, baut es die Oberfläche neu auf.
pub fn show_main(app: &AppHandle) {
    let w = match app.get_webview_window("main") {
        Some(w) => w,
        None => match crate::open_main(app) {
            Ok(w) => w,
            Err(_) => return,
        },
    };
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
}

/// Neue Mails, während keine Oberfläche läuft: Zähler am Tray-Symbol erhöhen.
/// Öffnet man das Fenster wieder, übernimmt die Oberfläche den Zähler.
pub fn add_unread(app: &AppHandle, n: u32) {
    let state = app.state::<TrayState>();
    let count = state.unread.load(Ordering::Relaxed).saturating_add(n);
    set_unread(app.clone(), state, count);
}

/// Soll das Schließen des Fensters nur verstecken?
pub fn keep_running(app: &AppHandle) -> bool {
    app.state::<TrayState>().background.load(Ordering::Relaxed)
}

fn tooltip(unread: u32) -> String {
    match unread {
        0 => "Briefkarsten".into(),
        1 => "Briefkarsten · 1 neue Mail".into(),
        n => format!("Briefkarsten · {n} neue Mails"),
    }
}

fn tray_image(unread: u32) -> Option<Image<'static>> {
    Image::from_bytes(if unread > 0 { TRAY_NEW } else { TRAY }).ok()
}

fn build_tray(app: &AppHandle, unread: u32) -> tauri::Result<TrayIcon> {
    let open = MenuItem::with_id(app, "open", "Briefkarsten öffnen", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Beenden", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut b = TrayIconBuilder::with_id("main")
        .tooltip(tooltip(unread))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "open" => show_main(app),
            // Beenden mit Rückfrage, falls Mails im Postausgang liegen oder Editoren offen sind.
            "quit" => crate::request_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show_main(tray.app_handle());
            }
        });
    if let Some(img) = tray_image(unread) {
        b = b.icon(img);
    }
    b.build(app)
}

/// Einstellung „im Hintergrund weiterlaufen“: Tray-Symbol zeigen oder entfernen.
#[tauri::command]
pub fn set_background(app: AppHandle, state: tauri::State<'_, TrayState>, enabled: bool) -> Result<(), String> {
    state.background.store(enabled, Ordering::Relaxed);
    let mut icon = state.icon.lock().unwrap();
    if enabled && icon.is_none() {
        *icon = Some(build_tray(&app, state.unread.load(Ordering::Relaxed)).map_err(|e| e.to_string())?);
    } else if !enabled {
        if let Some(t) = icon.take() {
            let _ = t.set_visible(false);
            app.remove_tray_by_id("main");
        }
        // Ohne Tray-Symbol gäbe es keinen Weg zurück zum versteckten Fenster.
        show_main(&app);
    }
    Ok(())
}

/// Zahl ungelesener Mails: Symbol in der Taskleiste und im Infobereich anpassen.
#[tauri::command]
pub fn set_unread(app: AppHandle, state: tauri::State<'_, TrayState>, count: u32) {
    if state.unread.swap(count, Ordering::Relaxed) == count {
        return;
    }
    if let Some(t) = state.icon.lock().unwrap().as_ref() {
        let _ = t.set_tooltip(Some(tooltip(count)));
        let _ = t.set_icon(tray_image(count));
    }
    let Some(w) = app.get_webview_window("main") else { return };
    // Windows: kleines Brief-Symbol auf dem Taskleistensymbol wie bei Outlook.
    #[cfg(windows)]
    let _ = w.set_overlay_icon(if count > 0 { Image::from_bytes(OVERLAY).ok() } else { None });
    // macOS: Zähler am Dock-Symbol.
    #[cfg(target_os = "macos")]
    let _ = w.set_badge_count(if count > 0 { Some(count as i64) } else { None });
    // Linux: Tauri setzt den Zähler nur über libunity, die es etwa unter Arch/KDE nicht gibt.
    // Deshalb das Signal selbst senden; KDE Plasma, Dash to Dock und Plank werten es aus.
    // Zusätzlich bekommt das Fenstersymbol einen roten Punkt (Taskleisten, die das Fenstersymbol zeigen).
    #[cfg(target_os = "linux")]
    {
        launcher::set_count(count);
        if let Some(icon) = app.default_window_icon() {
            let _ = w.set_icon(if count > 0 { with_dot(icon) } else { icon.clone() });
        }
    }
}

/// Kopie des Symbols mit rotem Punkt oben rechts (wie der Punkt am Tray-Symbol).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn with_dot(icon: &Image<'_>) -> Image<'static> {
    let (w, h) = (icon.width() as i64, icon.height() as i64);
    let mut px = icon.rgba().to_vec();
    let r = (w.min(h) as f64 * 0.2).max(3.0);
    let (cx, cy) = (w as f64 - r - 1.0, r + 1.0);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
            let i = ((y * w + x) * 4) as usize;
            if d <= r + 1.2 && d > r {
                px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]); // weißer Rand
            } else if d <= r {
                px[i..i + 4].copy_from_slice(&[209, 52, 56, 255]);
            }
        }
    }
    Image::new_owned(px, w as u32, h as u32)
}

#[cfg(target_os = "linux")]
mod launcher {
    //! Zähler am Starter per D-Bus-Signal `com.canonical.Unity.LauncherEntry.Update`.
    use std::collections::HashMap;
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    use zbus::zvariant::Value;

    /// Je nach Paket heißt die Desktop-Datei anders (Arch, .deb/AppImage, Flatpak-Stil).
    const URIS: [&str; 3] = [
        "application://briefkarsten.desktop",
        "application://Briefkarsten.desktop",
        "application://org.briefkarsten.app.desktop",
    ];

    /// Ein eigener Thread sendet die Signale der Reihe nach, damit der Aufrufer nie auf D-Bus wartet.
    static TX: OnceLock<Mutex<Sender<u32>>> = OnceLock::new();

    pub fn set_count(count: u32) {
        let tx = TX.get_or_init(|| {
            let (tx, rx) = channel::<u32>();
            std::thread::spawn(move || {
                let Ok(conn) = zbus::blocking::Connection::session() else { return };
                while let Ok(mut n) = rx.recv() {
                    // Nur den neuesten Stand senden.
                    while let Ok(m) = rx.try_recv() {
                        n = m;
                    }
                    let mut props: HashMap<&str, Value> = HashMap::new();
                    props.insert("count", Value::I64(n as i64));
                    props.insert("count-visible", Value::Bool(n > 0));
                    for uri in URIS {
                        let _ = conn.emit_signal(
                            None::<&str>,
                            "/com/canonical/unity/launcherentry/briefkarsten",
                            "com.canonical.Unity.LauncherEntry",
                            "Update",
                            &(uri, &props),
                        );
                    }
                }
            });
            Mutex::new(tx)
        });
        let _ = tx.lock().unwrap().send(count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punkt_oben_rechts() {
        let icon = Image::new_owned(vec![0; 32 * 32 * 4], 32, 32);
        let dot = with_dot(&icon);
        let at = |x: usize, y: usize| &dot.rgba()[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        assert_eq!(at(25, 7), &[209, 52, 56, 255]);
        assert_eq!(at(3, 28), &[0, 0, 0, 0]);
    }

    /// Manuell: `dbus-run-session -- sh -c 'dbus-monitor & cargo test -p briefkarsten launcher -- --ignored'`
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn launcher_signal() {
        launcher::set_count(3);
        std::thread::sleep(std::time::Duration::from_millis(800));
    }

    #[test]
    fn tooltip_nennt_die_anzahl() {
        assert_eq!(tooltip(0), "Briefkarsten");
        assert_eq!(tooltip(1), "Briefkarsten · 1 neue Mail");
        assert_eq!(tooltip(7), "Briefkarsten · 7 neue Mails");
    }

    #[test]
    fn symbole_lassen_sich_laden() {
        assert!(tray_image(0).is_some());
        assert!(tray_image(3).is_some());
    }
}
