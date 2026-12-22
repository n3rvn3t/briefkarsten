//! Geheimnisse ausschließlich im Schlüsselbund des Betriebssystems.

use crate::AuthError;
use std::collections::HashMap;
use std::sync::Mutex;

const SERVICE: &str = "Briefkarsten";
/// Eintrag der Testausgabe „Briefkarsten Neu“ (0.4.0-neu1 bis neu5). Er wird nur gelesen.
const TEST_SERVICE: &str = "Briefkarsten Neu";
pub const CACHE_KEY_LEN: usize = 32;

/// Abstraktion, damit Tests ohne echten Schlüsselbund laufen.
pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError>;
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError>;
    fn delete(&self, name: &str) -> Result<(), AuthError>;
}

/// Echter Schlüsselbund über das Crate `keyring`. Lange Werte liegen darin in mehreren
/// Einträgen, siehe `set_chunked`.
pub struct OsKeyring;

impl SecretStore for OsKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        get_chunked(&RawKeyring(SERVICE), name)
    }
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        set_chunked(&RawKeyring(SERVICE), name, value)
    }
    fn delete(&self, name: &str) -> Result<(), AuthError> {
        delete_chunked(&RawKeyring(SERVICE), name)
    }
}

/// Schlüsselbund eines anderen Briefkarsten, nur zum Lesen.
pub struct ForeignKeyring(&'static str);

impl ForeignKeyring {
    /// Eine andere Kopie dieses Programms.
    pub const SAME: Self = Self(SERVICE);
    /// Die Testausgabe „Briefkarsten Neu“.
    pub const TEST: Self = Self(TEST_SERVICE);
}

impl SecretStore for ForeignKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        get_chunked(&RawKeyring(self.0), name)
    }
    fn set(&self, _: &str, _: &str) -> Result<(), AuthError> {
        Err(AuthError::Keyring("Einträge eines anderen Briefkarsten werden nicht verändert".into()))
    }
    fn delete(&self, name: &str) -> Result<(), AuthError> {
        self.set(name, "")
    }
}

/// Ein Wert, ein Eintrag: so, wie das Betriebssystem ihn ablegt.
struct RawKeyring(&'static str);

impl RawKeyring {
    fn entry(&self, name: &str) -> Result<keyring::Entry, AuthError> {
        keyring::Entry::new(self.0, name).map_err(|e| AuthError::Keyring(e.to_string()))
    }
}

impl SecretStore for RawKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        match self.entry(name)?.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(AuthError::Keyring(e.to_string())),
        }
    }

    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        self.entry(name)?.set_password(value).map_err(|e| AuthError::Keyring(e.to_string()))
    }

    fn delete(&self, name: &str) -> Result<(), AuthError> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(AuthError::Keyring(e.to_string())),
        }
    }
}

/// Höchstlänge je Eintrag in UTF-16-Einheiten. Die Windows-Anmeldeinformationsverwaltung nimmt
/// höchstens 2560 Byte in UTF-16 an, und manche Refresh-Tokens von Microsoft (z. B. nach einer
/// Anmeldung mit Passkey) sind länger. 1000 Einheiten (2000 Byte) bleiben sicher darunter.
const CHUNK_UNITS: usize = 1000;
/// Inhalt des Haupteintrags, wenn der Wert in Teilen liegt: `bk-chunks:<Anzahl>`. Die Teile heißen
/// `name#part0`, `name#part1` …
const CHUNK_MARK: &str = "bk-chunks:";
/// Format von 0.4.0-neu2: Kennung, Satz („a“ oder „b“) und Anzahl; Teile `name#a1`, `name#a2` …
/// Wird nur noch gelesen und beim nächsten Speichern ersetzt.
const OLD_MARK: &str = "briefkarsten-teile:";

/// Namen der Teile, auf die ein Haupteintrag verweist; leer, wenn er den Wert selbst enthält.
fn chunk_names(name: &str, main: &str) -> Vec<String> {
    if let Some(n) = main.strip_prefix(CHUNK_MARK).and_then(|n| n.parse::<usize>().ok()) {
        return (0..n).map(|i| format!("{name}#part{i}")).collect();
    }
    let old = main.strip_prefix(OLD_MARK).and_then(|m| m.split_once(':'));
    match old.and_then(|(set, n)| Some((set, n.parse::<usize>().ok()?))) {
        Some((set, n)) => (1..=n).map(|i| format!("{name}#{set}{i}")).collect(),
        None => Vec::new(),
    }
}

fn split_value(value: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut units = 0;
    for c in value.chars() {
        if units + c.len_utf16() > CHUNK_UNITS {
            parts.push(String::new());
            units = 0;
        }
        units += c.len_utf16();
        parts.last_mut().unwrap().push(c);
    }
    parts
}

fn get_chunked(raw: &dyn SecretStore, name: &str) -> Result<Option<String>, AuthError> {
    let Some(main) = raw.get(name)? else { return Ok(None) };
    let names = chunk_names(name, &main);
    if names.is_empty() {
        return Ok(Some(main));
    }
    let mut value = String::new();
    for n in names {
        // Fehlt ein Teil, ist der Wert unbrauchbar: wie „nicht vorhanden“ behandeln, dann
        // verlangt die App eine neue Anmeldung.
        let Some(part) = raw.get(&n)? else { return Ok(None) };
        value.push_str(&part);
    }
    Ok(Some(value))
}

/// Speichert einen Wert, lange Werte in mehreren Einträgen. Teile eines früheren Werts, die
/// der neue nicht mehr braucht, verschwinden danach.
fn set_chunked(raw: &dyn SecretStore, name: &str, value: &str) -> Result<(), AuthError> {
    let old = raw.get(name).ok().flatten().map(|m| chunk_names(name, &m)).unwrap_or_default();
    let parts = split_value(value);
    let mut kept = Vec::new();
    if parts.len() == 1 {
        raw.set(name, value)?;
    } else {
        let main = format!("{CHUNK_MARK}{}", parts.len());
        kept = chunk_names(name, &main);
        for (n, part) in kept.iter().zip(&parts) {
            raw.set(n, part)?;
        }
        raw.set(name, &main)?;
    }
    for n in old.iter().filter(|n| !kept.contains(n)) {
        raw.delete(n)?;
    }
    Ok(())
}

fn delete_chunked(raw: &dyn SecretStore, name: &str) -> Result<(), AuthError> {
    // Lässt sich der Haupteintrag nicht lesen, wenigstens ihn löschen.
    let names = raw.get(name).ok().flatten().map(|m| chunk_names(name, &m)).unwrap_or_default();
    raw.delete(name)?;
    names.iter().try_for_each(|n| raw.delete(n))
}

/// Flüchtiger Speicher für Tests.
#[derive(Default)]
pub struct MemoryStore(Mutex<HashMap<String, String>>);

impl SecretStore for MemoryStore {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        Ok(self.0.lock().unwrap().get(name).cloned())
    }
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        self.0.lock().unwrap().insert(name.into(), value.into());
        Ok(())
    }
    fn delete(&self, name: &str) -> Result<(), AuthError> {
        self.0.lock().unwrap().remove(name);
        Ok(())
    }
}

fn password_name(account_id: &str) -> String {
    format!("account:{account_id}:password")
}

fn refresh_token_name(account_id: &str) -> String {
    format!("account:{account_id}:refresh-token")
}

pub fn store_password(s: &dyn SecretStore, account_id: &str, password: &str) -> Result<(), AuthError> {
    s.set(&password_name(account_id), password)
}

pub fn load_password(s: &dyn SecretStore, account_id: &str) -> Result<Option<String>, AuthError> {
    s.get(&password_name(account_id))
}

pub fn store_refresh_token(s: &dyn SecretStore, account_id: &str, token: &str) -> Result<(), AuthError> {
    s.set(&refresh_token_name(account_id), token)
}

pub fn load_refresh_token(s: &dyn SecretStore, account_id: &str) -> Result<Option<String>, AuthError> {
    s.get(&refresh_token_name(account_id))
}

/// Löscht alle Geheimnisse eines Kontos.
pub fn forget_account(s: &dyn SecretStore, account_id: &str) -> Result<(), AuthError> {
    s.delete(&password_name(account_id))?;
    s.delete(&refresh_token_name(account_id))
}

/// Liefert den Schlüssel für den verschlüsselten Cache; erzeugt ihn beim ersten Mal
/// mit dem Zufallsgenerator des Betriebssystems.
pub fn cache_key(s: &dyn SecretStore, profile: &str) -> Result<[u8; CACHE_KEY_LEN], AuthError> {
    if let Some(key) = existing_cache_key(s, profile)? {
        return Ok(key);
    }
    let mut key = [0u8; CACHE_KEY_LEN];
    getrandom::fill(&mut key).map_err(|e| AuthError::Keyring(format!("Zufallsgenerator: {e}")))?;
    store_cache_key(s, profile, &key)?;
    Ok(key)
}

/// Vorhandener Cache-Schlüssel, ohne einen neuen anzulegen.
pub fn existing_cache_key(s: &dyn SecretStore, profile: &str) -> Result<Option<[u8; CACHE_KEY_LEN]>, AuthError> {
    match s.get(&format!("cache-key:{profile}"))? {
        Some(hex) => parse_hex(&hex).map(Some).ok_or_else(|| AuthError::Keyring("Cache-Schlüssel im Schlüsselbund ist beschädigt".into())),
        None => Ok(None),
    }
}

/// Legt einen mitgebrachten Cache-Schlüssel ab (Übernahme einer vorhandenen Datei).
pub fn store_cache_key(s: &dyn SecretStore, profile: &str, key: &[u8; CACHE_KEY_LEN]) -> Result<(), AuthError> {
    s.set(&format!("cache-key:{profile}"), &key.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// Entfernt einen Cache-Schlüssel (die zugehörige Datei ist danach nicht mehr lesbar).
pub fn forget_cache_key(s: &dyn SecretStore, profile: &str) -> Result<(), AuthError> {
    s.delete(&format!("cache-key:{profile}"))
}

fn parse_hex(s: &str) -> Option<[u8; CACHE_KEY_LEN]> {
    if s.len() != CACHE_KEY_LEN * 2 {
        return None;
    }
    let mut out = [0u8; CACHE_KEY_LEN];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_is_random_and_stable() {
        let s = MemoryStore::default();
        let a = cache_key(&s, "default").unwrap();
        assert_eq!(a, cache_key(&s, "default").unwrap());
        assert_ne!(a, cache_key(&s, "other").unwrap());
        assert_ne!(a, [0u8; CACHE_KEY_LEN]);
    }

    #[test]
    fn passwords_roundtrip_and_forget() {
        let s = MemoryStore::default();
        store_password(&s, "a1", "geheim").unwrap();
        assert_eq!(load_password(&s, "a1").unwrap().as_deref(), Some("geheim"));
        forget_account(&s, "a1").unwrap();
        assert_eq!(load_password(&s, "a1").unwrap(), None);
    }

    /// Wie die Windows-Anmeldeinformationsverwaltung: höchstens 2560 Byte in UTF-16.
    #[derive(Default)]
    struct Limited(MemoryStore);

    impl SecretStore for Limited {
        fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
            self.0.get(name)
        }
        fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
            if value.encode_utf16().count() * 2 > 2560 {
                return Err(AuthError::Keyring("zu lang".into()));
            }
            self.0.set(name, value)
        }
        fn delete(&self, name: &str) -> Result<(), AuthError> {
            self.0.delete(name)
        }
    }

    #[test]
    fn lange_werte_werden_aufgeteilt() {
        let s = Limited::default();
        let count = |s: &Limited| s.0 .0.lock().unwrap().len();
        // Langes Token, danach ein noch längeres (mit Zeichen aus zwei UTF-16-Einheiten).
        let first = "x1Y.".repeat(1000);
        let second = "ä🔑z".repeat(1500);
        assert!(s.set("t", &first).is_err());
        set_chunked(&s, "t", &first).unwrap();
        assert_eq!(get_chunked(&s, "t").unwrap().as_deref(), Some(first.as_str()));
        set_chunked(&s, "t", &second).unwrap();
        assert_eq!(get_chunked(&s, "t").unwrap().as_deref(), Some(second.as_str()));
        assert_eq!(count(&s), 1 + split_value(&second).len(), "alte Teile sind weg");
        // Kurzer Wert: wieder ein einziger Eintrag.
        set_chunked(&s, "t", "kurz").unwrap();
        assert_eq!(get_chunked(&s, "t").unwrap().as_deref(), Some("kurz"));
        assert_eq!(count(&s), 1);
        set_chunked(&s, "t", &first).unwrap();
        delete_chunked(&s, "t").unwrap();
        assert_eq!(count(&s), 0);
    }

    #[test]
    fn fehlender_teil_gilt_als_nicht_vorhanden() {
        let s = Limited::default();
        set_chunked(&s, "t", &"a".repeat(3000)).unwrap();
        s.delete("t#part1").unwrap();
        assert_eq!(get_chunked(&s, "t").unwrap(), None);
    }

    #[test]
    fn format_aus_neu2_bleibt_lesbar() {
        let s = Limited::default();
        s.set("t", "briefkarsten-teile:b:2").unwrap();
        s.set("t#b1", "eins ").unwrap();
        s.set("t#b2", "zwei").unwrap();
        assert_eq!(get_chunked(&s, "t").unwrap().as_deref(), Some("eins zwei"));
        // Beim nächsten Speichern entsteht das neue Format, die alten Teile verschwinden.
        let long = "x".repeat(2500);
        set_chunked(&s, "t", &long).unwrap();
        assert_eq!(s.get("t").unwrap().as_deref(), Some("bk-chunks:3"));
        assert_eq!(s.get("t#b1").unwrap(), None);
        assert_eq!(get_chunked(&s, "t").unwrap().as_deref(), Some(long.as_str()));
    }
}
