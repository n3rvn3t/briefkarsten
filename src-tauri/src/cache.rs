//! Verschlüsselte Zwischenspeicher: eine Datei je Konto mit eigenem Schlüssel,
//! dazu eine Datei für Lokales (Kontakte, Kalender).
//!
//! Jeder Schlüssel ist zufällig (256 Bit) und liegt im Schlüsselbund bzw. Tresor.
//! Wird ein Konto entfernt, verschwinden seine Datei und sein Schlüssel ganz.

use mail_auth::secrets::{self, SecretStore};
use mail_store::{Store, StoreError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type R<T> = std::result::Result<T, String>;

pub struct Stores {
    dir: PathBuf,
    profile: String,
    secrets: Arc<dyn SecretStore>,
    /// Kontakte und Kalender.
    pub local: Mutex<Store>,
    accounts: Mutex<HashMap<String, Arc<Mutex<Store>>>>,
}

/// Name im Schlüsselbund (über `secrets::cache_key`, das „cache-key:“ voranstellt).
pub fn account_key_name(profile: &str, account_id: &str) -> String {
    format!("{profile}:acct:{account_id}")
}

/// Nur Hex-Ziffern und Bindestriche im Dateinamen (IDs sind Hex), alles andere wird ersetzt.
fn file_safe(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
}

/// Dateiname eines Kontos im Ordner `cache`.
pub fn account_file(account_id: &str) -> String {
    format!("mail-{}.db", file_safe(account_id))
}

/// Endung einer beiseitegelegten Datei.
const ASIDE: &str = ".defekt";

/// Legt eine nicht lesbare Datei samt Journal unter „….defekt“ beiseite (eine ältere wird ersetzt).
fn set_aside(path: &Path) {
    let aside = PathBuf::from(format!("{}{ASIDE}", path.display()));
    remove_db_files(&aside);
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::rename(format!("{}{ext}", path.display()), format!("{}{ext}", aside.display()));
    }
    // Klappt das Umbenennen nicht, bleibt nur, wie bisher neu anzufangen.
    remove_db_files(path);
}

fn remove_db_files(path: &Path) {
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

/// Öffnet die Datei; passt der Schlüssel nicht (etwa portable Kopie auf anderem
/// Rechner) oder ist sie beschädigt, wird sie neu angelegt. Die alte bleibt daneben liegen:
/// Kontakte, Termine, Regeln und Postausgang gibt es nur hier. Andere Fehler (Datei gesperrt,
/// Platte voll) werden gemeldet und verändern nichts.
fn open_or_reset(path: &Path, key: &[u8; secrets::CACHE_KEY_LEN]) -> R<Store> {
    match Store::open(path, key) {
        Err(StoreError::WrongKey) => {
            set_aside(path);
            Store::open(path, key)
        }
        other => other,
    }
    .map_err(|e| e.to_string())
}

/// Datei, die beim Verlassen des Blocks gelöscht wird.
pub struct TempDb(pub PathBuf);

impl Drop for TempDb {
    fn drop(&mut self) {
        remove_db_files(&self.0);
    }
}

impl Stores {
    /// `dir` ist der Datenordner. Die Konten liegen in `dir/cache/`.
    pub fn open(dir: &Path, profile: &str, secrets_store: Arc<dyn SecretStore>) -> R<Self> {
        let cache_dir = dir.join("cache");
        std::fs::create_dir_all(&cache_dir).map_err(|e| format!("Cache-Ordner: {e}"))?;
        let key = secrets::cache_key(secrets_store.as_ref(), &format!("{profile}:local")).map_err(|e| e.to_string())?;
        let local = open_or_reset(&cache_dir.join("local.db"), &key)?;
        let stores = Self { dir: cache_dir, profile: profile.into(), secrets: secrets_store, local: Mutex::new(local), accounts: Mutex::default() };
        stores.migrate_legacy(dir);
        Ok(stores)
    }

    fn account_path(&self, account_id: &str) -> PathBuf {
        self.dir.join(account_file(account_id))
    }

    /// Übernimmt die Datei eines Kontos aus einem anderen Datenordner samt Schlüssel. Nur für
    /// Konten, die es hier noch nicht gibt; ein Rest aus einem abgebrochenen Versuch wird ersetzt.
    pub fn adopt(&self, account_id: &str, source: &Path, key: &[u8; secrets::CACHE_KEY_LEN]) -> R<()> {
        let path = self.account_path(account_id);
        self.accounts.lock().unwrap().remove(account_id);
        remove_db_files(&path);
        if let Err(e) = mail_store::snapshot(source, key, &path) {
            remove_db_files(&path);
            return Err(e.to_string());
        }
        secrets::store_cache_key(self.secrets.as_ref(), &account_key_name(&self.profile, account_id), key).map_err(|e| e.to_string())
    }

    /// Speicher des Kontos; wird beim ersten Zugriff geöffnet oder angelegt.
    pub fn account(&self, account_id: &str) -> R<Arc<Mutex<Store>>> {
        let mut map = self.accounts.lock().unwrap();
        if let Some(s) = map.get(account_id) {
            return Ok(s.clone());
        }
        let key = secrets::cache_key(self.secrets.as_ref(), &account_key_name(&self.profile, account_id)).map_err(|e| e.to_string())?;
        let store = Arc::new(Mutex::new(open_or_reset(&self.account_path(account_id), &key)?));
        map.insert(account_id.to_string(), store.clone());
        Ok(store)
    }

    /// Vorübergehende Kopie einer fremden Datei; verschwindet mit dem Rückgabewert.
    pub fn temp_copy(&self, source: &Path, key: &[u8; secrets::CACHE_KEY_LEN]) -> R<TempDb> {
        let copy = TempDb(self.dir.join("uebernahme.db"));
        remove_db_files(&copy.0);
        mail_store::snapshot(source, key, &copy.0).map_err(|e| e.to_string())?;
        Ok(copy)
    }

    /// Größe der Cache-Datei des Kontos auf der Platte (samt Write-Ahead-Log).
    pub fn file_size(&self, account_id: &str) -> u64 {
        let path = self.account_path(account_id);
        ["", "-wal"].iter().filter_map(|ext| std::fs::metadata(format!("{}{ext}", path.display())).ok()).map(|m| m.len()).sum()
    }

    /// Entfernt Datei und Schlüssel des Kontos.
    pub fn remove(&self, account_id: &str) -> R<()> {
        // Verbindung zur Datei schließen, bevor sie gelöscht wird.
        if let Some(store) = self.accounts.lock().unwrap().remove(account_id) {
            // Läuft gerade noch ein Zugriff, wartet `lock` darauf; danach wird geleert.
            let _ = store.lock().unwrap().remove_account(account_id);
            drop(store);
        }
        let path = self.account_path(account_id);
        remove_db_files(&path);
        remove_db_files(Path::new(&format!("{}{ASIDE}", path.display())));
        secrets::forget_cache_key(self.secrets.as_ref(), &account_key_name(&self.profile, account_id)).map_err(|e| e.to_string())
    }

    /// Dateien von Konten, die es nicht mehr gibt (etwa wenn das Löschen unter Windows
    /// an einer noch offenen Datei scheiterte), beim Start entfernen.
    pub fn remove_orphans(&self, account_ids: &[String]) {
        let keep: std::collections::HashSet<String> = account_ids.iter().map(|id| account_file(id)).collect();
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let base = name.trim_end_matches("-wal").trim_end_matches("-shm").trim_end_matches(ASIDE);
            if base.starts_with("mail-") && base.ends_with(".db") && !keep.contains(base) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }

    /// Früher lag alles in einer gemeinsamen `cache.db`. Kontakte und Kalender werden
    /// übernommen, die Mails lädt der Abgleich je Konto neu. Danach verschwinden die
    /// alte Datei und ihr Schlüssel.
    fn migrate_legacy(&self, data_dir: &Path) {
        let legacy = data_dir.join("cache.db");
        if !legacy.exists() {
            return;
        }
        let old_key = secrets::existing_cache_key(self.secrets.as_ref(), &self.profile).ok().flatten();
        if let Some(key) = old_key {
            if let Err(e) = self.local.lock().unwrap().import_local(&legacy, &key) {
                // Alte Datei behalten, damit beim nächsten Start ein neuer Versuch möglich ist.
                eprintln!("Kontakte/Kalender aus dem alten Cache nicht übernommen: {e}");
                return;
            }
        }
        remove_db_files(&legacy);
        let _ = secrets::forget_cache_key(self.secrets.as_ref(), &self.profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_auth::secrets::MemoryStore;

    fn tmp() -> PathBuf {
        let mut b = [0u8; 6];
        getrandom::fill(&mut b).unwrap();
        let d = std::env::temp_dir().join(format!("bk-cache-{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn je_konto_eigene_datei_und_schluessel() {
        let dir = tmp();
        let secrets: Arc<dyn SecretStore> = Arc::new(MemoryStore::default());
        let s = Stores::open(&dir, "p", secrets.clone()).unwrap();
        s.account("aa11").unwrap();
        s.account("bb22").unwrap();
        assert!(dir.join("cache/mail-aa11.db").exists());
        assert!(dir.join("cache/mail-bb22.db").exists());
        let ka = secrets.get("cache-key:p:acct:aa11").unwrap().unwrap();
        let kb = secrets.get("cache-key:p:acct:bb22").unwrap().unwrap();
        assert_ne!(ka, kb, "jedes Konto braucht einen eigenen Schlüssel");
        s.remove("aa11").unwrap();
        std::fs::write(dir.join("cache/mail-alt.db"), b"x").unwrap();
        s.remove_orphans(&["bb22".into()]);
        assert!(!dir.join("cache/mail-alt.db").exists());
        assert!(!dir.join("cache/mail-aa11.db").exists());
        assert!(secrets.get("cache-key:p:acct:aa11").unwrap().is_none());
        assert!(dir.join("cache/mail-bb22.db").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unlesbare_datei_bleibt_erhalten() {
        let dir = tmp();
        let path = dir.join("local.db");
        let contact = mail_core::Contact { id: 0, name: "Anna".into(), email: "anna@x.de".into(), phone: String::new(), note: String::new() };
        open_or_reset(&path, &[1; 32]).unwrap().save_contact(&contact).unwrap();
        assert!(open_or_reset(&path, &[2; 32]).unwrap().contacts().unwrap().is_empty());
        let aside = Store::open(&dir.join("local.db.defekt"), &[1; 32]).unwrap();
        assert_eq!(aside.contacts().unwrap().len(), 1, "mit dem alten Schlüssel noch lesbar");
        drop(aside);
        // Kein falscher Schlüssel, sondern ein Zugriffsfehler: Es darf nichts verändert werden.
        std::fs::create_dir(dir.join("ordner.db")).unwrap();
        assert!(open_or_reset(&dir.join("ordner.db"), &[1; 32]).is_err());
        assert!(dir.join("ordner.db").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn alter_cache_kontakte_und_termine_uebernommen() {
        let dir = tmp();
        let secrets: Arc<dyn SecretStore> = Arc::new(MemoryStore::default());
        let old_key = secrets::cache_key(secrets.as_ref(), "p").unwrap();
        {
            let mut old = Store::open(&dir.join("cache.db"), &old_key).unwrap();
            old.save_contact(&mail_core::Contact { id: 0, name: "Anna".into(), email: "anna@x.de".into(), phone: String::new(), note: String::new() }).unwrap();
        }
        let s = Stores::open(&dir, "p", secrets.clone()).unwrap();
        let c = s.local.lock().unwrap().contacts().unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].email, "anna@x.de");
        assert!(!dir.join("cache.db").exists(), "alte Datei muss weg sein");
        assert!(secrets.get("cache-key:p").unwrap().is_none(), "alter Schlüssel muss weg sein");
        drop(s);
        // Zweiter Start: nichts doppelt.
        let s = Stores::open(&dir, "p", secrets).unwrap();
        assert_eq!(s.local.lock().unwrap().contacts().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
