//! Speicherorte. Unter Windows ist Briefkarsten immer portabel: Alle Daten
//! liegen in `data/` neben der EXE, eine `portable.txt` ist nicht mehr nötig.
//! Ausnahmen, damit installierte Versionen weiterlaufen: Der Ordner der EXE ist
//! nicht beschreibbar (z. B. „Programme“), daneben liegt der Deinstaller des
//! Setups, oder es gibt schon Daten einer installierten Version im
//! Benutzerprofil und noch keinen `data`-Ordner. Auf anderen Systemen gilt
//! weiterhin: `portable.txt` oder ein Ordner `data` schaltet den Modus ein.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::{AppHandle, Manager};

pub const IDENTIFIER: &str = "org.briefkarsten.neu";

/// Datenordner neben der EXE.
const DATA: &str = "data";
/// Zeiger neben der EXE auf einen anderswo gewählten Datenordner.
const LOCATION: &str = "data.location";
/// Beim nächsten Start auszuführender Umzug des Datenordners.
const MOVE: &str = "data.move";
/// EXE des bisherigen Briefkarsten in der portablen Version.
const OLD_EXE: &str = "Briefkarsten.exe";

/// Liegt der bisherige Briefkarsten im selben Ordner, gehören `data` und die Zeiger daneben ihm.
/// Diese Ausgabe nimmt dann eigene Namen (`data-neu`, `data-neu.location` …).
fn own(exe_dir: &Path, name: &str) -> PathBuf {
    if exe_dir.join(OLD_EXE).is_file() {
        exe_dir.join(name.replacen(DATA, "data-neu", 1))
    } else {
        exe_dir.join(name)
    }
}

/// Fehler eines Umzugs beim Start, für die Einstellungen.
static MOVE_ERROR: OnceLock<String> = OnceLock::new();

pub fn exe_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

pub fn portable_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let exe_dir = exe_dir()?;
        let default = decide(&exe_dir, cfg!(windows), profile_has_data())?;
        if let Err(e) = apply_move(&exe_dir, &default) {
            let _ = MOVE_ERROR.set(e);
        }
        Some(location(&exe_dir).unwrap_or(default))
    })
    .clone()
}

/// Hat eine installierte Version schon Daten im Benutzerprofil?
fn profile_has_data() -> bool {
    std::env::var_os("APPDATA")
        .map(|d| Path::new(&d).join(IDENTIFIER))
        .is_some_and(|d| d.is_dir())
}

fn decide(exe_dir: &Path, always: bool, profile_has_data: bool) -> Option<PathBuf> {
    let data = own(exe_dir, DATA);
    if exe_dir.join("portable.txt").exists() || own(exe_dir, LOCATION).exists() || data.is_dir() {
        return Some(data);
    }
    if !always || profile_has_data || exe_dir.join("uninstall.exe").exists() {
        return None;
    }
    // Beschreibbar? Dann gleich den Datenordner anlegen.
    std::fs::create_dir(&data).ok().map(|_| data)
}

/// Pfade im Ordner der EXE werden relativ gespeichert, damit ein USB-Stick
/// mit anderem Laufwerksbuchstaben weiter funktioniert.
fn resolve(exe_dir: &Path, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw.trim());
    if p.is_relative() { exe_dir.join(p) } else { p }
}

fn location(exe_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(own(exe_dir, LOCATION)).ok()?;
    let p = resolve(exe_dir, &raw);
    std::fs::create_dir_all(&p).ok()?;
    Some(p)
}

/// Prüft ein Umzugsziel: leer, noch nicht vorhanden oder schon ein
/// Briefkarsten-Datenordner (dann wird nur umgeschaltet).
pub fn check_target(from: &Path, to: &Path) -> Result<(), String> {
    if to.starts_with(from) || from.starts_with(to) {
        return Err("Der neue Ordner darf nicht im alten liegen (und umgekehrt).".into());
    }
    if to.join("profile.id").exists() {
        return Ok(());
    }
    if std::fs::read_dir(to).is_ok_and(|mut it| it.next().is_some()) {
        return Err("Der Ordner ist nicht leer. Bitte einen leeren Ordner wählen.".into());
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), target)?;
        }
    }
    Ok(())
}

/// Führt einen vorgemerkten Umzug aus, bevor irgendetwas geöffnet ist. Der alte
/// Ordner bleibt stehen; löschen kann man ihn danach selbst.
fn apply_move(exe_dir: &Path, default: &Path) -> Result<(), String> {
    let Ok(raw) = std::fs::read_to_string(own(exe_dir, MOVE)) else {
        return Ok(());
    };
    let _ = std::fs::remove_file(own(exe_dir, MOVE));
    let from = location(exe_dir).unwrap_or_else(|| default.to_path_buf());
    let to = if raw.trim().is_empty() { default.to_path_buf() } else { resolve(exe_dir, &raw) };
    if to == from {
        return Ok(());
    }
    check_target(&from, &to)?;
    if !to.join("profile.id").exists() {
        // WebView-Profil und geöffnete Anhänge entstehen neu.
        std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
        for e in std::fs::read_dir(&from).map_err(|e| e.to_string())? {
            let e = e.map_err(|e| e.to_string())?;
            let name = e.file_name();
            if name == "webview" || name == "tmp" {
                continue;
            }
            let target = to.join(&name);
            let res = if e.file_type().map_err(|e| e.to_string())?.is_dir() {
                copy_dir(&e.path(), &target)
            } else {
                std::fs::copy(e.path(), &target).map(|_| ())
            };
            res.map_err(|err| format!("Kopieren nach {} fehlgeschlagen: {err}", to.display()))?;
        }
    }
    if to == default {
        let _ = std::fs::remove_file(own(exe_dir, LOCATION));
        return Ok(());
    }
    let stored = to.strip_prefix(exe_dir).map(Path::to_path_buf).unwrap_or(to.clone());
    std::fs::write(own(exe_dir, LOCATION), stored.to_string_lossy().as_bytes()).map_err(|e| e.to_string())
}

/// Für die Einstellungen: aktueller Ordner, ob er vom Standard abweicht, und
/// ob er sich ändern lässt (nur portabel).
pub struct Location {
    pub path: PathBuf,
    pub custom: bool,
    pub movable: bool,
    pub error: Option<String>,
}

pub fn current_location(app: &AppHandle) -> Result<Location, String> {
    let custom = exe_dir().is_some_and(|d| own(&d, LOCATION).exists());
    Ok(Location {
        path: data_dir(app)?,
        custom: portable_dir().is_some() && custom,
        movable: portable_dir().is_some(),
        error: MOVE_ERROR.get().cloned(),
    })
}

/// Merkt einen Umzug für den nächsten Start vor (`None`: zurück zum Standard).
pub fn schedule_move(app: &AppHandle, to: Option<&Path>) -> Result<(), String> {
    let exe_dir = exe_dir().ok_or("Programmordner unbekannt")?;
    if portable_dir().is_none() {
        return Err("Der Datenordner lässt sich nur in der portablen Version ändern.".into());
    }
    if let Some(to) = to {
        check_target(&data_dir(app)?, to)?;
    }
    let raw = to.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::write(own(&exe_dir, MOVE), raw).map_err(|e| format!("{}: {e}", exe_dir.display()))
}

pub fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = match portable_dir() {
        Some(d) => d,
        None => app.path().app_data_dir().map_err(|e| e.to_string())?,
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("Datenordner {}: {e}", dir.display()))?;
    Ok(dir)
}

/// Kennung des Datenprofils. Jeder Datenordner bekommt eine eigene, zufällige ID,
/// damit eine portable Kopie (z. B. auf einem USB-Stick) ihren eigenen
/// Cache-Schlüssel im Schlüsselbund nutzt und nicht mit einer installierten
/// Version oder einer zweiten Kopie kollidiert. Bewusst nicht vom Pfad
/// abgeleitet, weil sich der Laufwerksbuchstabe eines Sticks ändern kann.
pub fn profile_id(dir: &Path) -> Result<String, String> {
    if portable_dir().is_none() {
        return Ok("default".into());
    }
    let file = dir.join("profile.id");
    if let Ok(id) = std::fs::read_to_string(&file) {
        let id = id.trim();
        if !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(format!("portable-{id}"));
        }
    }
    let mut raw = [0u8; 8];
    getrandom::fill(&mut raw).map_err(|e| format!("Zufallsgenerator: {e}"))?;
    let id: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(&file, &id).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(format!("portable-{id}"))
}

/// Datenordner einer portablen Kopie des bisherigen Briefkarsten im Ordner `exe_dir`.
pub fn old_portable(exe_dir: &Path) -> PathBuf {
    match std::fs::read_to_string(exe_dir.join(LOCATION)) {
        Ok(raw) => resolve(exe_dir, &raw),
        Err(_) => exe_dir.join(DATA),
    }
}

/// Profil eines fremden Datenordners (siehe `profile_id`), ohne ihn zu verändern.
pub fn old_profile(dir: &Path) -> String {
    match std::fs::read_to_string(dir.join("profile.id")) {
        Ok(id) if !id.trim().is_empty() => format!("portable-{}", id.trim()),
        _ => "default".into(),
    }
}

/// WebView-Daten (Cookies, Cache, WebView2-Profil) im portablen Modus ebenfalls
/// in `data/`, damit auf dem Rechner nichts zurückbleibt.
pub fn webview_dir() -> Option<PathBuf> {
    portable_dir().map(|d| d.join("webview"))
}

/// Tresor mit Master-Passwort (nur portabel).
pub fn vault_file(dir: &Path) -> PathBuf {
    dir.join("vault.json")
}

/// Merker, dass die portable Kopie den Schlüsselbund des Systems nutzt.
pub fn mode_file(dir: &Path) -> PathBuf {
    dir.join("secrets.mode")
}

/// Ordner für geöffnete Anhänge; wird bei jedem Start geleert.
pub fn temp_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = data_dir(app)?.join("tmp");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

pub fn clear_temp(app: &AppHandle) {
    if let Ok(dir) = data_dir(app) {
        let _ = std::fs::remove_dir_all(dir.join("tmp"));
    }
}

#[cfg(test)]
mod tests {
    use super::decide;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bk-paths-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn immer_portabel_ohne_portable_txt() {
        let d = tmp("always");
        assert_eq!(decide(&d, true, false), Some(d.join("data")));
        assert!(d.join("data").is_dir());
    }

    #[test]
    fn installierte_version_bleibt_im_profil() {
        let d = tmp("profile");
        assert_eq!(decide(&d, true, true), None);
        std::fs::write(d.join("uninstall.exe"), b"").unwrap();
        assert_eq!(decide(&d, true, false), None);
        assert!(!d.join("data").exists());
    }

    #[test]
    fn vorhandener_datenordner_gewinnt() {
        let d = tmp("data");
        std::fs::create_dir(d.join("data")).unwrap();
        assert_eq!(decide(&d, true, true), Some(d.join("data")));
        assert_eq!(decide(&d, false, false), Some(d.join("data")));
    }

    #[test]
    fn eigener_ordner_neben_dem_alten_programm() {
        let d = tmp("beide");
        std::fs::create_dir(d.join("data")).unwrap();
        std::fs::write(d.join("data.location"), "woanders").unwrap();
        std::fs::write(d.join("Briefkarsten.exe"), b"").unwrap();
        assert_eq!(decide(&d, true, false), Some(d.join("data-neu")));
        assert!(d.join("data-neu").is_dir());
        assert_eq!(super::location(&d), None, "der Zeiger gehört dem alten Programm");
        assert_eq!(super::old_portable(&d), d.join("woanders"));
    }

    #[test]
    fn andere_systeme_nur_mit_schalter() {
        let d = tmp("other");
        assert_eq!(decide(&d, false, false), None);
        std::fs::write(d.join("portable.txt"), b"").unwrap();
        assert_eq!(decide(&d, false, false), Some(d.join("data")));
    }

    #[cfg(unix)]
    #[test]
    fn schreibgeschuetzt_faellt_zurueck() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmp("ro");
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
        let writable = std::fs::create_dir(d.join("probe")).is_ok();
        if !writable {
            assert_eq!(decide(&d, true, false), None);
        }
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bk-move-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn umzug_kopiert_und_merkt_ort() {
        let exe = tmp("exe");
        let default = exe.join("data");
        std::fs::create_dir_all(default.join("webview")).unwrap();
        std::fs::write(default.join("profile.id"), "ab").unwrap();
        std::fs::create_dir_all(default.join("cache")).unwrap();
        std::fs::write(default.join("cache/a.db"), "x").unwrap();
        let to = tmp("ziel").join("neu");
        std::fs::write(exe.join(MOVE), to.to_string_lossy().as_bytes()).unwrap();
        apply_move(&exe, &default).unwrap();
        assert_eq!(std::fs::read_to_string(to.join("cache/a.db")).unwrap(), "x");
        assert!(!to.join("webview").exists());
        assert!(default.join("profile.id").exists(), "alter Ordner bleibt");
        assert_eq!(location(&exe), Some(to.clone()));
        assert!(!exe.join(MOVE).exists());

        // Zurück zum Standard: Daten des Standards sind schon da, nur umschalten.
        std::fs::write(exe.join(MOVE), "").unwrap();
        apply_move(&exe, &default).unwrap();
        assert_eq!(location(&exe), None);
    }

    #[test]
    fn unterordner_im_exe_ordner_relativ() {
        let exe = tmp("rel");
        let default = exe.join("data");
        std::fs::create_dir_all(&default).unwrap();
        std::fs::write(exe.join(MOVE), exe.join("mails").to_string_lossy().as_bytes()).unwrap();
        apply_move(&exe, &default).unwrap();
        assert_eq!(std::fs::read_to_string(exe.join(LOCATION)).unwrap(), "mails");
    }

    #[test]
    fn ziel_muss_leer_sein() {
        let from = tmp("voll-a");
        let to = tmp("voll-b");
        std::fs::write(to.join("fremd.txt"), "").unwrap();
        assert!(check_target(&from, &to).is_err());
        assert!(check_target(&from, &from.join("sub")).is_err());
        std::fs::write(to.join("profile.id"), "ab").unwrap();
        assert!(check_target(&from, &to).is_ok());
    }
}
