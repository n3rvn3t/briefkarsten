//! Arbeitsspeicher der WebView klein halten.
//!
//! - Hardwarebeschleunigung (nur Linux/WebKitGTK): Ohne GPU-Compositing legt WebKit für
//!   die Oberfläche und jede angezeigte Mail keine eigenen Grafikpuffer an. Das spart im
//!   Messaufbau rund ein Drittel des Speichers und verhindert, dass er mit jeder geöffneten
//!   Mail wächst. Standard ist trotzdem an, weil WebKitGTK ohne Beschleunigung unter Wayland
//!   mit manchen Treibern (getestet: AMD, KDE) nur ein schwarzes Fenster zeigt. Ist sie aus,
//!   schaltet `webkit_env` den DMABUF-Renderer ab; dann stimmt das Bild, aber das Zeichnen
//!   ist langsamer. Die Wahl liegt als Datei `hardware-acceleration` im Datenordner, weil sie
//!   vor dem ersten Fenster gebraucht wird, und gilt nach einem Neustart.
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

/// Hardwarebeschleunigung: die gemerkte Wahl (`0`) und der Stand beim Start (`1`). Fenster
/// bekommen immer den Stand beim Start, denn unter Linux hängt davon der DMABUF-Renderer ab
/// (`webkit_env`), der sich nur vor dem ersten Fenster festlegen lässt. Eine Änderung gilt
/// deshalb wie unter Windows erst nach einem Neustart.
#[derive(Default)]
pub struct Gpu(AtomicBool, bool);

/// Ohne gemerkte Wahl überall an: Die Oberfläche läuft damit flüssig, und WebKitGTK zeigt
/// ohne Beschleunigung unter Wayland mit manchen Treibern nur ein schwarzes Fenster. Wer sie
/// ausschaltet (etwa um unter Windows den GPU-Prozess zu sparen), bekommt keine Animationen.
const DEFAULT_ON: bool = true;

/// Inhalt der Datei `hardware-acceleration` auswerten.
fn parse(content: Option<&str>) -> bool {
    match content.map(str::trim) {
        Some("on") => true,
        Some("off") => false,
        _ => DEFAULT_ON,
    }
}

const FILE: &str = "hardware-acceleration";

/// Variablen, mit denen jemand die Darstellung von WebKitGTK schon selbst festgelegt hat.
#[cfg(any(target_os = "linux", test))]
const WEBKIT_VARS: [&str; 4] =
    ["WEBKIT_DISABLE_DMABUF_RENDERER", "WEBKIT_DISABLE_COMPOSITING_MODE", "WEBKIT_DMABUF_RENDERER_FORCE_SHM", "__NV_DISABLE_EXPLICIT_SYNC"];

/// Soll der DMABUF-Renderer von WebKitGTK aus bleiben? Ja, solange die Hardwarebeschleunigung
/// aus ist und niemand eine der Variablen selbst gesetzt hat. Mit manchen Grafiktreibern
/// (vor allem NVIDIA) bleibt das Fenster sonst schwarz oder weiß.
#[cfg(any(target_os = "linux", test))]
fn dmabuf_off(gpu_on: bool, is_set: impl Fn(&str) -> bool) -> bool {
    !gpu_on && !WEBKIT_VARS.iter().any(|v| is_set(v))
}

/// Linux: vor dem ersten Fenster und vor allen weiteren Threads aufrufen. Liest die gemerkte
/// Wahl direkt aus dem Datenordner, weil es noch kein `AppHandle` gibt.
pub fn webkit_env() {
    #[cfg(target_os = "linux")]
    {
        let dir = crate::paths::portable_dir().or_else(|| {
            let base = std::env::var_os("XDG_DATA_HOME")
                .filter(|d| !d.is_empty())
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".local/share")))?;
            Some(base.join(crate::paths::IDENTIFIER))
        });
        let gpu_on = parse(dir.and_then(|d| std::fs::read_to_string(d.join(FILE)).ok()).as_deref());
        if dmabuf_off(gpu_on, |v| std::env::var_os(v).is_some()) {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
}

/// Gemerkte Wahl lesen (fehlt die Datei, gilt `DEFAULT_ON`).
pub fn load(app: &AppHandle) -> bool {
    parse(crate::paths::data_dir(app).ok().and_then(|d| std::fs::read_to_string(d.join(FILE)).ok()).as_deref())
}

pub fn init(app: &AppHandle) {
    let on = load(app);
    app.manage(Gpu(AtomicBool::new(on), on));
}

/// Stand beim Start, gilt für alle Fenster dieses Laufs.
fn enabled(app: &AppHandle) -> bool {
    app.try_state::<Gpu>().map_or(DEFAULT_ON, |g| g.1)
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

/// Läuft dieser Start mit Hardwarebeschleunigung? Ohne sie schaltet die Oberfläche alle
/// Animationen ab, weil sonst der Prozessor jedes Zwischenbild zeichnen müsste.
#[tauri::command]
pub fn gpu_active(app: AppHandle) -> bool {
    !cfg!(any(target_os = "linux", windows)) || enabled(&app)
}

#[tauri::command]
pub fn set_hardware_acceleration(app: AppHandle, gpu: State<'_, Gpu>, enabled: bool) -> Result<(), String> {
    gpu.0.store(enabled, Ordering::Relaxed);
    let dir = crate::paths::data_dir(&app)?;
    std::fs::write(dir.join(FILE), if enabled { "on" } else { "off" }).map_err(|e| e.to_string())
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

#[cfg(test)]
mod webkit_tests {
    use super::dmabuf_off;

    #[test]
    fn ohne_datei_unter_linux_an() {
        assert!(super::parse(None));
        assert!(super::parse(Some("kaputt")));
        assert!(super::parse(Some("on\n")));
        assert!(!super::parse(Some("off")));
    }

    #[test]
    fn dmabuf_aus_ohne_beschleunigung() {
        assert!(dmabuf_off(false, |_| false));
    }

    #[test]
    fn mit_beschleunigung_bleibt_dmabuf_an() {
        assert!(!dmabuf_off(true, |_| false));
    }

    #[test]
    fn eigene_variablen_haben_vorrang() {
        assert!(!dmabuf_off(false, |v| v == "WEBKIT_DISABLE_COMPOSITING_MODE"));
        assert!(!dmabuf_off(false, |v| v == "__NV_DISABLE_EXPLICIT_SYNC"));
    }
}
