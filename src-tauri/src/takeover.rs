//! Findet den bisherigen Briefkarsten auf diesem Rechner und übernimmt seine Daten beim ersten
//! Start (siehe `engine/takeover.rs`). Dort wird nichts geändert: Dateien und Schlüsselbund werden
//! nur gelesen, was SQLite oder LevelDB beschreiben müssten, wird vorher kopiert.

use crate::engine::takeover::{Report, Source};
use crate::{blocking, paths, AppState, Events};
use mail_auth::secrets::OldKeyring;
use mail_auth::vault::Vault;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};

/// Kennung des bisherigen Briefkarsten.
const OLD_IDENTIFIER: &str = "org.briefkarsten.app";
/// Schlüssel der Einstellungen im `localStorage` (in beiden Programmen gleich).
const SETTINGS_KEY: &str = "briefkarsten.settings";
/// Merker im eigenen Datenordner: Die automatische Übernahme ist erledigt.
const DONE: &str = "takeover.done";

/// Enthält der Ordner Konten?
fn has_accounts(dir: &Path) -> bool {
    crate::accounts::AccountFile::new(dir).load().is_ok_and(|a| !a.is_empty())
}

/// Aus einem gewählten Ordner den Datenordner machen: er selbst oder der Programmordner darüber.
fn data_in(dir: &Path) -> Option<PathBuf> {
    [dir.to_path_buf(), paths::old_portable(dir)].into_iter().find(|d| has_accounts(d))
}

/// Der bisherige Briefkarsten trägt unter Windows bei jedem Start sein Symbol für
/// Benachrichtigungen ein. Es liegt in seinem Datenordner und verrät so auch den einer
/// portablen Kopie.
#[cfg(windows)]
fn registered() -> Option<PathBuf> {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(format!(r"Software\Classes\AppUserModelId\{OLD_IDENTIFIER}"))
        .ok()?;
    let icon: String = key.get_value("IconUri").ok()?;
    Some(Path::new(&icon).parent()?.to_path_buf())
}

#[cfg(not(windows))]
fn registered() -> Option<PathBuf> {
    None
}

/// Benutzerordner für Programmdaten: Windows `%APPDATA%`, Linux `~/.local/share`.
fn profile_dirs() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        ["APPDATA", "LOCALAPPDATA"].into_iter().filter_map(var).collect()
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share"))).into_iter().collect()
    }
}

/// Ordner im selben Ordner wie diese EXE und direkt daneben, falls die alte Kopie dort liegt.
fn neighbours(exe_dir: &Path) -> Vec<PathBuf> {
    let children = |d: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()
    };
    let mut all = vec![exe_dir.to_path_buf()];
    all.extend(children(exe_dir));
    all.extend(exe_dir.parent().map(children).unwrap_or_default());
    // Nur Ordner, in denen wirklich das alte Programm liegt.
    all.retain(|d| d.join("Briefkarsten.exe").is_file());
    all.iter().map(|d| paths::old_portable(d)).collect()
}

fn find(own: &Path) -> Option<PathBuf> {
    let mut all: Vec<PathBuf> = registered().into_iter().collect();
    all.extend(profile_dirs().iter().map(|d| d.join(OLD_IDENTIFIER)));
    all.extend(paths::exe_dir().map(|d| neighbours(&d)).unwrap_or_default());
    all.into_iter().find(|d| !same_dir(d, own) && has_accounts(d))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Einstellungen der Oberfläche aus dem WebView-Profil des bisherigen Briefkarsten.
fn read_settings(dir: &Path, tmp: &Path) -> Option<String> {
    let mut roots = vec![dir.join("webview")];
    if paths::old_profile(dir) == "default" {
        roots.push(dir.to_path_buf());
        roots.extend(profile_dirs().iter().map(|d| d.join(OLD_IDENTIFIER)));
    }
    let raw = roots.iter().find_map(|r| platform_settings(r, tmp))?;
    // Nur weitergeben, was die Oberfläche auch lesen kann.
    serde_json::from_str::<serde_json::Value>(&raw).ok().filter(|v| v.is_object()).map(|_| raw)
}

#[cfg(not(windows))]
fn platform_settings(root: &Path, _tmp: &Path) -> Option<String> {
    webkit_settings(root)
}

#[cfg(windows)]
fn platform_settings(root: &Path, tmp: &Path) -> Option<String> {
    chromium_settings(&root.join("EBWebView/Default/Local Storage/leveldb"), tmp)
}

/// WebKitGTK legt je Herkunft eine SQLite-Datei ab, je nach Version unter `localstorage/` oder
/// tiefer unter `storage/`.
#[cfg(not(windows))]
fn webkit_settings(root: &Path) -> Option<String> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let (path, name) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
            if path.is_dir() {
                if depth > 0 {
                    walk(&path, depth - 1, out);
                }
            } else if name.ends_with(".localstorage") || name == "localstorage.sqlite3" {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for sub in ["localstorage", "storage"] {
        walk(&root.join(sub), 4, &mut files);
    }
    files.iter().find_map(|f| mail_store::web_storage_value(f, SETTINGS_KEY).ok().flatten())
}

/// WebView2 nutzt wie Chromium eine LevelDB. Schon das Öffnen schreibt darin, deshalb eine Kopie.
#[cfg(any(windows, test))]
fn chromium_settings(leveldb: &Path, tmp: &Path) -> Option<String> {
    let copy = tmp.join("uebernahme-leveldb");
    let _ = std::fs::remove_dir_all(&copy);
    std::fs::create_dir_all(&copy).ok()?;
    for e in std::fs::read_dir(leveldb).ok()?.flatten() {
        // Die Sperrdatei hält ein laufendes Programm; sie hat keinen Inhalt.
        if e.file_name() != "LOCK" {
            let _ = std::fs::copy(e.path(), copy.join(e.file_name()));
        }
    }
    let value = read_leveldb(&copy);
    let _ = std::fs::remove_dir_all(&copy);
    value
}

/// Schlüssel: `_<Herkunft>\0` und der Name, beide Texte mit einem Byte für die Kodierung davor.
#[cfg(any(windows, test))]
fn read_leveldb(dir: &Path) -> Option<String> {
    use rusty_leveldb::LdbIterator;
    let options = rusty_leveldb::Options { create_if_missing: false, ..Default::default() };
    let mut db = rusty_leveldb::DB::open(dir, options).ok()?;
    let mut iter = db.new_iter().ok()?;
    let wanted = [b"\0\x01", SETTINGS_KEY.as_bytes()].concat();
    let mut found = None;
    while let Some((key, value)) = iter.next() {
        if key.starts_with(b"_") && key.ends_with(&wanted) {
            found = chromium_text(&value);
        }
    }
    found
}

/// Chromium speichert Texte als `0` + UTF-16 oder `1` + Latin-1.
#[cfg(any(windows, test))]
fn chromium_text(raw: &[u8]) -> Option<String> {
    let (kind, text) = raw.split_first()?;
    match kind {
        0 => String::from_utf16(&text.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).ok(),
        1 => Some(text.iter().map(|b| *b as char).collect()),
        _ => None,
    }
}

/// Übernimmt Konten und Einstellungen aus dem bisherigen Briefkarsten. Ohne `again` nur, solange
/// das noch nicht erledigt ist; `None`, wenn es nichts zu tun gibt. Braucht der alte Tresor sein
/// Master-Passwort, kommt ein Bericht mit `locked` zurück. `dir`: von Hand gewählter Ordner.
#[tauri::command]
pub async fn take_over(app: AppHandle, state: State<'_, AppState>, again: bool, dir: Option<String>, password: Option<String>) -> Result<Option<Report>, String> {
    let engine = state.engine()?;
    let own = paths::data_dir(&app)?;
    if !again && own.join(DONE).exists() {
        return Ok(None);
    }
    let old = match dir {
        Some(d) => Some(data_in(Path::new(&d)).filter(|d| !same_dir(d, &own)).ok_or("In diesem Ordner liegen keine Konten eines Briefkarsten")?),
        None => find(&own),
    };
    let Some(old) = old else { return Ok(None) };
    let vault = paths::vault_file(&old);
    let secrets: Box<dyn mail_auth::secrets::SecretStore> = if Vault::exists(&vault) {
        let Some(password) = password else {
            return Ok(Some(Report { path: old.display().to_string(), locked: true, ..Default::default() }));
        };
        Box::new(blocking(move || Vault::unlock(&vault, &password)).await?)
    } else {
        Box::new(OldKeyring)
    };
    let tmp = paths::temp_dir(&app)?;
    let worker = engine.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        // Eigene Microsoft-App zuerst: Ohne sie gelten die übernommenen Anmeldungen nicht.
        let oauth = own.join("oauth.json");
        if !oauth.exists() && old.join("oauth.json").is_file() {
            std::fs::copy(old.join("oauth.json"), &oauth).map_err(|e| e.to_string())?;
        }
        let source = Source { profile: paths::old_profile(&old), dir: old, secrets };
        let mut report = worker.take_over(&source)?;
        report.settings = read_settings(&source.dir, &tmp);
        Ok::<_, String>(report)
    })
    .await
    .map_err(|e| e.to_string())??;
    for id in report.accounts.iter().map(|a| a.id.clone()) {
        let (engine, notify) = (engine.clone(), Events(app.clone()));
        tauri::async_runtime::spawn(async move {
            if let Err(e) = engine.sync_account(&id, &notify).await {
                crate::engine::Notify::error(&notify, &id, &e);
            }
        });
    }
    Ok(Some(report))
}

/// Die Oberfläche hat den Bericht verarbeitet: beim nächsten Start nicht noch einmal.
#[tauri::command]
pub fn take_over_done(app: AppHandle) -> Result<(), String> {
    std::fs::write(paths::data_dir(&app)?.join(DONE), "").map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bk-uebernahme-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn texte_aus_chromium() {
        assert_eq!(chromium_text(b"\x01{\"a\":\"\xfc\"}").as_deref(), Some("{\"a\":\"ü\"}"));
        assert_eq!(chromium_text(b"\x00\xac\x20").as_deref(), Some("€"));
        assert_eq!(chromium_text(b""), None);
    }

    #[test]
    fn einstellungen_aus_leveldb_ohne_sie_zu_aendern() {
        let dir = tmp("leveldb");
        let db_dir = dir.join("alt");
        let mut db = rusty_leveldb::DB::open(&db_dir, rusty_leveldb::Options::default()).unwrap();
        db.put(b"_http://tauri.localhost\0\x01briefkarsten.settings", b"\x01{\"theme\":\"light\"}").unwrap();
        db.put(b"_http://tauri.localhost\0\x01briefkarsten.settings", b"\x01{\"theme\":\"dark\"}").unwrap();
        db.put(b"_http://tauri.localhost\0\x01anderes", b"\x01x").unwrap();
        db.close().unwrap();
        drop(db);
        let files = || -> Vec<(std::ffi::OsString, Vec<u8>)> {
            let mut f: Vec<_> = std::fs::read_dir(&db_dir).unwrap().flatten().map(|e| (e.file_name(), std::fs::read(e.path()).unwrap())).collect();
            f.sort();
            f
        };
        let before = files();
        assert_eq!(chromium_settings(&db_dir, &dir).as_deref(), Some("{\"theme\":\"dark\"}"));
        assert_eq!(files(), before);
        assert!(!dir.join("uebernahme-leveldb").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn findet_das_alte_programm_nebenan() {
        let root = tmp("nebenan");
        let (own, old) = (root.join("Neu"), root.join("Alt"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(old.join("mails")).unwrap();
        assert!(neighbours(&own).is_empty());
        std::fs::write(old.join("Briefkarsten.exe"), "").unwrap();
        std::fs::write(old.join("data.location"), "mails").unwrap();
        assert_eq!(neighbours(&own), vec![old.join("mails")]);
        assert_eq!(data_in(&old), None, "ohne Konten nichts zu übernehmen");
        std::fs::write(old.join("mails/accounts.json"), "[]").unwrap();
        assert_eq!(data_in(&old), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
