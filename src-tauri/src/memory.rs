//! Arbeitsspeicher der WebView klein halten.
//!
//! - Hardwarebeschleunigung (nur Linux/WebKitGTK): Ohne GPU-Compositing legt WebKit für
//!   die Oberfläche und jede angezeigte Mail keine eigenen Grafikpuffer an. Das spart im
//!   Messaufbau rund ein Drittel des Speichers und verhindert, dass er mit jeder geöffneten
//!   Mail wächst. Standard ist aus; einschalten lässt sie sich unter Einstellungen ›
//!   Darstellung. Die Wahl liegt als Datei `hardware-acceleration` im Datenordner, weil sie
//!   vor dem ersten Fenster gebraucht wird.
//! - Hardwarebeschleunigung unter Windows (WebView2): Ausgeschaltet startet WebView2 mit
//!   `--disable-gpu`; der GPU-Prozess belegte im Test rund 70 MB. WebView2 verlangt für alle
//!   Fenster dieselben Startargumente, deshalb gilt eine Änderung erst nach einem Neustart.
//! - Speicherziel (nur Windows): Ist ein Fenster minimiert, bekommt seine WebView das
//!   Speicherziel „niedrig“ (`ICoreWebView2_19::SetMemoryUsageTargetLevel`); WebView2 gibt
//!   dann Caches frei und lagert aus. Beim Wiederherstellen gilt wieder „normal“.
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

/// Windows: Startargumente für WebView2. Sie werden beim ersten Fenster festgelegt, weil alle
/// Fenster einer App dieselben brauchen; sonst schlägt das Anlegen weiterer Fenster fehl.
#[cfg(windows)]
pub fn browser_args(app: &AppHandle) -> &'static str {
    static ARGS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ARGS.get_or_init(|| {
        // Die Vorgabe von wry, die beim Setzen eigener Argumente sonst wegfiele.
        let mut args = String::from("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection");
        if !enabled(app) {
            args.push_str(" --disable-gpu");
        }
        args
    })
}

/// Windows: Speicherziel der WebView setzen (niedrig, solange das Fenster minimiert ist).
pub fn set_low_memory(window: &tauri::WebviewWindow, low: bool) {
    #[cfg(windows)]
    let _ = window.with_webview(move |w| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        };
        use windows_core::Interface;
        let level = if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
        // SAFETY: Aufrufe der WebView2-COM-Schnittstelle auf dem Thread der WebView (with_webview);
        // ältere WebView2-Laufzeiten ohne ICoreWebView2_19 werden übersprungen.
        unsafe {
            if let Ok(core) = w.controller().CoreWebView2() {
                if let Ok(v19) = core.cast::<ICoreWebView2_19>() {
                    let _ = v19.SetMemoryUsageTargetLevel(level);
                }
            }
        }
    });
    #[cfg(not(windows))]
    let _ = (window, low);
}

/// Gibt es die Einstellung auf diesem System? (WebKitGTK unter Linux, WebView2 unter Windows.)
#[tauri::command]
pub fn hardware_acceleration(gpu: State<'_, Gpu>) -> Option<bool> {
    cfg!(any(target_os = "linux", windows)).then(|| gpu.0.load(Ordering::Relaxed))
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
