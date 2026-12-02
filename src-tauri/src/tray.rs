//! Hinweis auf ungelesene Mails in Taskleiste und Infobereich (Tray) sowie
//! „im Hintergrund weiterlaufen“: Schließen versteckt dann nur das Fenster.
//!
//! Die Oberfläche meldet die Zahl ungelesener Mails in den Posteingängen
//! (`set_unread`) und die Einstellung (`set_background`).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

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

/// Holt das Hauptfenster nach vorn (auch wenn es versteckt oder minimiert ist).
pub fn show_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Soll das Schließen des Fensters nur verstecken?
pub fn keep_running(app: &AppHandle) -> bool {
    app.state::<TrayState>().background.load(Ordering::Relaxed)
}

fn tooltip(unread: u32) -> String {
    match unread {
        0 => "Briefkarsten".into(),
        1 => "Briefkarsten · 1 ungelesene Mail".into(),
        n => format!("Briefkarsten · {n} ungelesene Mails"),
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
            "quit" => app.exit(0),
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
    // Linux (KDE, Dash to Dock u. a.): Zähler am Starter.
    #[cfg(not(windows))]
    let _ = w.set_badge_count(if count > 0 { Some(count as i64) } else { None });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_nennt_die_anzahl() {
        assert_eq!(tooltip(0), "Briefkarsten");
        assert_eq!(tooltip(1), "Briefkarsten · 1 ungelesene Mail");
        assert_eq!(tooltip(7), "Briefkarsten · 7 ungelesene Mails");
    }

    #[test]
    fn symbole_lassen_sich_laden() {
        assert!(tray_image(0).is_some());
        assert!(tray_image(3).is_some());
    }
}
