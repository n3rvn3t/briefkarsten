//! Arbeitsspeicher der WebView klein halten.
//!
//! - Hardwarebeschleunigung (nur Linux/WebKitGTK): Ohne GPU-Compositing legt WebKit für
//!   die Oberfläche und jede angezeigte Mail keine eigenen Grafikpuffer an. Das spart im
//!   Messaufbau rund ein Drittel des Speichers und verhindert, dass er mit jeder geöffneten
//!   Mail wächst. Standard ist aus; einschalten lässt sie sich unter Einstellungen ›
//!   Darstellung. Die Wahl liegt als Datei `hardware-acceleration` im Datenordner, weil sie
//!   vor dem ersten Fenster gebraucht wird.
//! - Cache-Modell „Dokumentbetrachter“: WebKit hält keine bereits verlassenen Seiten und
//!   nur einen kleinen Zwischenspeicher für Bilder und Skripte. Die Oberfläche ist eine
//!   einzige lokale Seite, ein großer Browser-Cache bringt ihr nichts.

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager, State};

/// Ist die Hardwarebeschleunigung eingeschaltet?
#[derive(Default)]
pub struct Gpu(AtomicBool);

const FILE: &str = "hardware-acceleration";

/// Gemerkte Wahl lesen (fehlt die Datei, bleibt sie aus).
pub fn load(app: &AppHandle) -> bool {
    crate::paths::data_dir(app)
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(FILE)).ok())
        .is_some_and(|s| s.trim() == "on")
}

pub fn init(app: &AppHandle) {
    app.manage(Gpu(AtomicBool::new(load(app))));
}

fn enabled(app: &AppHandle) -> bool {
    app.try_state::<Gpu>().is_some_and(|g| g.0.load(Ordering::Relaxed))
}

/// Einstellungen auf ein (neues) Fenster anwenden.
pub fn apply(window: &tauri::WebviewWindow) {
    #[cfg(target_os = "linux")]
    {
        let on = enabled(window.app_handle());
        let _ = window.with_webview(move |w| {
            use webkit2gtk::{CacheModel, HardwareAccelerationPolicy, SettingsExt, WebContextExt, WebViewExt};
            let view = w.inner();
            if let Some(settings) = WebViewExt::settings(&view) {
                settings.set_hardware_acceleration_policy(if on { HardwareAccelerationPolicy::Always } else { HardwareAccelerationPolicy::Never });
            }
            if let Some(ctx) = view.context() {
                ctx.set_cache_model(CacheModel::DocumentViewer);
            }
        });
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (window, enabled);
}

/// Gibt es die Einstellung auf diesem System? (Nur WebKitGTK unter Linux.)
#[tauri::command]
pub fn hardware_acceleration(gpu: State<'_, Gpu>) -> Option<bool> {
    cfg!(target_os = "linux").then(|| gpu.0.load(Ordering::Relaxed))
}

#[tauri::command]
pub fn set_hardware_acceleration(app: AppHandle, gpu: State<'_, Gpu>, enabled: bool) -> Result<(), String> {
    gpu.0.store(enabled, Ordering::Relaxed);
    let dir = crate::paths::data_dir(&app)?;
    std::fs::write(dir.join(FILE), if enabled { "on" } else { "off" }).map_err(|e| e.to_string())?;
    for w in app.webview_windows().values() {
        apply(w);
    }
    Ok(())
}

// glibc gibt freigegebenen Speicher der Thread-Arenen nicht von selbst ans System zurück.
// Nach einem Abgleich (Flags aller Mails, tausende kleine Zeilen) blieben so dauerhaft
// mehrere Dutzend MB belegt. Deshalb: wenige Arenen und nach jedem Abgleich aufräumen.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
}

/// Vor dem Start der Threads aufrufen: höchstens zwei malloc-Arenen.
pub fn limit_arenas() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: mallopt mit M_ARENA_MAX (-8) ändert nur eine Einstellung des Allokators.
    unsafe {
        mallopt(-8, 2);
    }
}

/// Freien Speicher an das System zurückgeben (nach Abgleich oder geschlossenem Fenster).
pub fn trim() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim ist jederzeit aufrufbar und gibt nur freie Seiten zurück.
    unsafe {
        malloc_trim(0);
    }
}
