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
/// Punkt für neue Mails: ruhiges Türkis mit dunklem Rand; Flieder ginge im Umschlag unter.
const DOT: [u8; 4] = [0x4f, 0xd9, 0xc2, 255];
const DOT_EDGE: [u8; 4] = [0x2a, 0x1f, 0x7a, 255];

#[derive(Default)]
pub struct TrayState {
    /// Schließen versteckt das Fenster, die App läuft im Infobereich weiter.
    background: AtomicBool,
    unread: AtomicU32,
    icon: Mutex<Option<Icon>>,
}

/// Das Symbol im Infobereich. Unter Linux ein eigenes StatusNotifierItem (siehe `sni`), weil
/// das AppIndicator-Symbol von Tauri Klicks nicht meldet und deshalb jeder Klick das Menü
/// öffnet. Gibt es keinen StatusNotifierWatcher, bleibt es beim Tauri-Symbol.
enum Icon {
    Tauri(TrayIcon),
    #[cfg(target_os = "linux")]
    Sni(ksni::Handle<sni::Sni>),
}

impl Icon {
    fn update(&self, unread: u32) {
        match self {
            Icon::Tauri(t) => {
                let _ = t.set_tooltip(Some(tooltip(unread)));
                let _ = t.set_icon(tray_image(unread));
            }
            #[cfg(target_os = "linux")]
            Icon::Sni(h) => {
                let h = h.clone();
                tauri::async_runtime::spawn(async move { h.update(|t| t.unread = unread).await });
            }
        }
    }

    fn remove(self, app: &AppHandle) {
        match self {
            Icon::Tauri(t) => {
                let _ = t.set_visible(false);
                app.remove_tray_by_id("main");
            }
            #[cfg(target_os = "linux")]
            Icon::Sni(h) => {
                tauri::async_runtime::spawn(async move { h.shutdown().await });
            }
        }
    }
}

/// Symbol anlegen: unter Linux zuerst als StatusNotifierItem, sonst über Tauri.
fn create(app: &AppHandle, unread: u32) -> Result<Icon, String> {
    #[cfg(target_os = "linux")]
    {
        use ksni::TrayMethods;
        let tray = sni::Sni { app: app.clone(), unread };
        match tauri::async_runtime::block_on(tray.spawn()) {
            Ok(h) => return Ok(Icon::Sni(h)),
            Err(e) => eprintln!("StatusNotifierItem nicht verfügbar ({e}), nutze AppIndicator"),
        }
    }
    build_tray(app, unread).map(Icon::Tauri).map_err(|e| e.to_string())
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

/// Eine Mail über die Benachrichtigung erledigt, während keine Oberfläche läuft.
pub fn one_read(app: &AppHandle) {
    let state = app.state::<TrayState>();
    let count = state.unread.load(Ordering::Relaxed).saturating_sub(1);
    set_unread(app.clone(), state, count);
}

/// Soll das Schließen des Fensters nur verstecken?
pub fn keep_running(app: &AppHandle) -> bool {
    app.state::<TrayState>().background.load(Ordering::Relaxed)
}

fn tooltip(unread: u32) -> String {
    match unread {
        0 => "Briefkarsten Neu".into(),
        1 => "Briefkarsten Neu · 1 neue Mail".into(),
        n => format!("Briefkarsten Neu · {n} neue Mails"),
    }
}

fn tray_image(unread: u32) -> Option<Image<'static>> {
    let img = Image::from_bytes(TRAY).ok()?;
    Some(if unread > 0 { with_dot(&img) } else { img })
}

fn build_tray(app: &AppHandle, unread: u32) -> tauri::Result<TrayIcon> {
    let open = MenuItem::with_id(app, "open", "Briefkarsten Neu öffnen", true, None::<&str>)?;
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
        *icon = Some(create(&app, state.unread.load(Ordering::Relaxed))?);
    } else if !enabled {
        if let Some(t) = icon.take() {
            t.remove(&app);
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
        t.update(count);
    }
    let Some(w) = app.get_webview_window("main") else { return };
    // Windows: Zähler auf dem Taskleistensymbol, gleich in der Größe, in der Windows ihn zeigt.
    #[cfg(windows)]
    {
        let size = (16.0 * w.scale_factor().unwrap_or(1.0)).round() as u32;
        let badge = (count > 0).then(|| crate::notify_avatar::counter(count, size)).flatten();
        let _ = w.set_overlay_icon(badge.map(|b| Image::new_owned(b.into_raw(), size, size)));
    }
    // macOS: Zähler am Dock-Symbol.
    #[cfg(target_os = "macos")]
    let _ = w.set_badge_count(if count > 0 { Some(count as i64) } else { None });
    // Linux: Tauri setzt den Zähler nur über libunity, die es etwa unter Arch/KDE nicht gibt.
    // Deshalb das Signal selbst senden; KDE Plasma, Dash to Dock und Plank werten es aus.
    // Zusätzlich bekommt das Fenstersymbol einen Punkt (Taskleisten, die das Fenstersymbol zeigen).
    #[cfg(target_os = "linux")]
    {
        launcher::set_count(count);
        if let Some(icon) = app.default_window_icon() {
            let _ = w.set_icon(if count > 0 { with_dot(icon) } else { icon.clone() });
        }
    }
}

/// Kopie des Symbols mit einem Punkt oben rechts und weicher Kante.
fn with_dot(icon: &Image<'_>) -> Image<'static> {
    let (w, h) = (icon.width() as usize, icon.height() as usize);
    let mut px = icon.rgba().to_vec();
    let r = (w.min(h) as f64 * 0.22).max(3.0);
    let edge = (r * 0.28).max(1.0);
    let (cx, cy) = (w as f64 - r - edge, r + edge);
    for y in 0..h {
        for x in 0..w {
            let d = ((x as f64 + 0.5 - cx).powi(2) + (y as f64 + 0.5 - cy).powi(2)).sqrt();
            let p = &mut px[(y * w + x) * 4..][..4];
            blend(p, DOT_EDGE, r + edge - d + 0.5);
            blend(p, DOT, r - d + 0.5);
        }
    }
    Image::new_owned(px, w as u32, h as u32)
}

/// Deckende Farbe mit Anteil `a` (0 bis 1) über ein Pixel legen.
fn blend(p: &mut [u8], c: [u8; 4], a: f64) {
    let a = a.clamp(0.0, 1.0);
    let below = p[3] as f64 / 255.0 * (1.0 - a);
    let out = a + below;
    if out <= 0.0 { return; }
    for i in 0..3 { p[i] = ((c[i] as f64 * a + p[i] as f64 * below) / out).round() as u8; }
    p[3] = (out * 255.0).round() as u8;
}

#[cfg(target_os = "linux")]
mod sni {
    //! Tray-Symbol als StatusNotifierItem (KDE Plasma, GNOME mit AppIndicator-Erweiterung,
    //! Cinnamon, Xfce u. a.). Anders als AppIndicator meldet es den Linksklick (`Activate`)
    //! getrennt: Linksklick öffnet Briefkarsten, Rechtsklick zeigt das Menü.
    use super::{tooltip, tray_image};
    use std::sync::LazyLock;
    use tauri::image::Image;
    use tauri::AppHandle;

    pub struct Sni {
        pub app: AppHandle,
        pub unread: u32,
    }

    /// Bild als ARGB32 in Netzwerk-Bytereihenfolge, wie es die Spezifikation verlangt.
    fn argb(img: Option<Image<'_>>) -> ksni::Icon {
        let img = img.expect("Tray-Symbol");
        let mut data = img.rgba().to_vec();
        for px in data.chunks_exact_mut(4) {
            px.rotate_right(1);
        }
        ksni::Icon { width: img.width() as i32, height: img.height() as i32, data }
    }

    static PLAIN: LazyLock<ksni::Icon> = LazyLock::new(|| argb(tray_image(0)));
    static NEW: LazyLock<ksni::Icon> = LazyLock::new(|| argb(tray_image(1)));

    /// Fensteraktionen auf dem Hauptthread ausführen; die Rückrufe kommen aus dem D-Bus-Dienst.
    fn on_main(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || f(&a));
    }

    impl ksni::Tray for Sni {
        fn id(&self) -> String {
            "briefkarsten-neu".into()
        }
        fn title(&self) -> String {
            "Briefkarsten Neu".into()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            vec![if self.unread > 0 { NEW.clone() } else { PLAIN.clone() }]
        }
        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip { title: tooltip(self.unread), ..Default::default() }
        }
        fn activate(&mut self, _x: i32, _y: i32) {
            on_main(&self.app, super::show_main);
        }
        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::StandardItem;
            vec![
                StandardItem {
                    label: "Briefkarsten Neu öffnen".into(),
                    activate: Box::new(|t: &mut Sni| on_main(&t.app, super::show_main)),
                    ..Default::default()
                }
                .into(),
                ksni::MenuItem::Separator,
                StandardItem {
                    label: "Beenden".into(),
                    // Beenden mit Rückfrage, falls Mails im Postausgang liegen oder Editoren offen sind.
                    activate: Box::new(|t: &mut Sni| on_main(&t.app, crate::request_quit)),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn symbol_als_argb() {
            let icon = super::argb(super::tray_image(0));
            assert_eq!(icon.data.len(), (icon.width * icon.height * 4) as usize);
            // Erstes Byte ist jetzt Alpha: Ein voll deckendes Pixel beginnt mit 255.
            assert!(icon.data.chunks_exact(4).any(|p| p[0] == 255));
        }
    }
}

#[cfg(target_os = "linux")]
mod launcher {
    //! Zähler am Starter per D-Bus-Signal `com.canonical.Unity.LauncherEntry.Update`.
    use std::collections::HashMap;
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    use zbus::zvariant::Value;

    /// Je nach Paket heißt die Desktop-Datei anders (Arch, .deb/AppImage, Flatpak-Stil).
    const NAMES: [&str; 3] = ["briefkarsten-neu.desktop", "Briefkarsten Neu.desktop", "org.briefkarsten.neu.desktop"];

    /// Ordner mit Desktop-Dateien nach der XDG-Spezifikation (eigener zuerst).
    fn app_dirs() -> Vec<std::path::PathBuf> {
        let mut dirs = Vec::new();
        match std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
            Some(d) => dirs.push(std::path::PathBuf::from(d)),
            None => dirs.extend(std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".local/share"))),
        }
        let system = std::env::var("XDG_DATA_DIRS").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        dirs.extend(system.split(':').filter(|d| !d.is_empty()).map(std::path::PathBuf::from));
        dirs.into_iter().map(|d| d.join("applications")).collect()
    }

    /// Nur an Desktop-Dateien senden, die es gibt. Sonst meldet KDE Plasma bei jedem Start
    /// „Failed to find service for Unity Launcher“ für die anderen Namen. Wird keine gefunden
    /// (etwa ein AppImage ohne Einbindung), gehen alle Namen raus.
    pub(super) fn uris(exists: impl Fn(&std::path::Path) -> bool, dirs: &[std::path::PathBuf]) -> Vec<String> {
        let found: Vec<&str> = NAMES.iter().copied().filter(|n| dirs.iter().any(|d| exists(&d.join(n)))).collect();
        let names = if found.is_empty() { NAMES.to_vec() } else { found };
        names.into_iter().map(|n| format!("application://{n}")).collect()
    }

    /// Ein eigener Thread sendet die Signale der Reihe nach, damit der Aufrufer nie auf D-Bus wartet.
    static TX: OnceLock<Mutex<Sender<u32>>> = OnceLock::new();

    pub fn set_count(count: u32) {
        let tx = TX.get_or_init(|| {
            let (tx, rx) = channel::<u32>();
            std::thread::spawn(move || {
                let Ok(conn) = zbus::blocking::Connection::session() else { return };
                let uris = uris(|p| p.is_file(), &app_dirs());
                while let Ok(mut n) = rx.recv() {
                    // Nur den neuesten Stand senden.
                    while let Ok(m) = rx.try_recv() {
                        n = m;
                    }
                    let mut props: HashMap<&str, Value> = HashMap::new();
                    props.insert("count", Value::I64(n as i64));
                    props.insert("count-visible", Value::Bool(n > 0));
                    for uri in &uris {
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
        assert_eq!(at(22, 9), &DOT);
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

    #[cfg(target_os = "linux")]
    #[test]
    fn zaehler_nur_an_vorhandene_desktop_dateien() {
        let dirs = vec![std::path::PathBuf::from("/a"), std::path::PathBuf::from("/b")];
        let only_arch = launcher::uris(|p| p == std::path::Path::new("/b/briefkarsten-neu.desktop"), &dirs);
        assert_eq!(only_arch, ["application://briefkarsten-neu.desktop"]);
        assert_eq!(launcher::uris(|_| false, &dirs).len(), 3);
    }

    #[test]
    fn tooltip_nennt_die_anzahl() {
        assert_eq!(tooltip(0), "Briefkarsten Neu");
        assert_eq!(tooltip(1), "Briefkarsten Neu · 1 neue Mail");
        assert_eq!(tooltip(7), "Briefkarsten Neu · 7 neue Mails");
    }

    #[test]
    fn symbole_lassen_sich_laden() {
        // Zum Ansehen: BK_SYMBOLE=/tmp/x cargo test -p briefkarsten symbole
        if let Ok(dir) = std::env::var("BK_SYMBOLE") {
            let img = tray_image(1).unwrap();
            image::RgbaImage::from_raw(img.width(), img.height(), img.rgba().to_vec()).unwrap().save(format!("{dir}/tray.png")).unwrap();
            for n in [3, 27, 120] {
                for s in [16, 32] { crate::notify_avatar::counter(n, s).unwrap().save(format!("{dir}/z{n}-{s}.png")).unwrap(); }
            }
        }
        assert!(tray_image(0).is_some());
        assert!(tray_image(3).is_some());
    }

    /// zbus darf nicht mit seiner Tokio-Variante gebaut sein: Dann startet jeder blockierende
    /// D-Bus-Aufruf (Schlüsselbund, Benachrichtigungen) eine eigene Laufzeit und bricht auf
    /// einem Tokio-Worker ab. So stürzte 0.3.5-RC2 und RC3 unter Linux beim Start ab.
    #[cfg(target_os = "linux")]
    #[test]
    fn blockierendes_dbus_auf_tokio_worker_stuerzt_nicht_ab() {
        let r = tauri::async_runtime::block_on(tauri::async_runtime::spawn(async {
            // Ob es einen Session-Bus gibt, ist egal; es darf nur nicht abbrechen.
            let _ = zbus::blocking::Connection::session();
        }));
        assert!(r.is_ok(), "blockierender D-Bus-Aufruf auf einem Tokio-Worker brach ab");
    }
}
