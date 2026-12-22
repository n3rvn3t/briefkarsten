//! Geheimnisse ausschließlich im Schlüsselbund des Betriebssystems.

use crate::AuthError;
use std::collections::HashMap;
use std::sync::Mutex;

const SERVICE: &str = "Briefkarsten";
pub const CACHE_KEY_LEN: usize = 32;

/// Abstraktion, damit Tests ohne echten Schlüsselbund laufen.
pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError>;
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError>;
    fn delete(&self, name: &str) -> Result<(), AuthError>;
}

/// Echter Schlüsselbund über das Crate `keyring`. Lange Werte werden in Teile zerlegt
/// (siehe [`set_chunked`]), weil die Windows-Anmeldeinformationsverwaltung nur 2560 Bytes
/// je Eintrag annimmt und Refresh-Tokens von Microsoft länger sein können.
pub struct OsKeyring;

/// Einzelne Einträge im Schlüsselbund, ohne Zerlegen.
struct RawKeyring;

impl RawKeyring {
    fn entry(name: &str) -> Result<keyring::Entry, AuthError> {
        keyring::Entry::new(SERVICE, name).map_err(|e| AuthError::Keyring(e.to_string()))
    }
}

impl SecretStore for RawKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        match Self::entry(name)?.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(AuthError::Keyring(e.to_string())),
        }
    }

    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        Self::entry(name)?.set_password(value).map_err(|e| AuthError::Keyring(e.to_string()))
    }

    fn delete(&self, name: &str) -> Result<(), AuthError> {
        match Self::entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(AuthError::Keyring(e.to_string())),
        }
    }
}

impl SecretStore for OsKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        get_chunked(&RawKeyring, name)
    }
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        set_chunked(&RawKeyring, name, value)
    }
    fn delete(&self, name: &str) -> Result<(), AuthError> {
        delete_chunked(&RawKeyring, name)
    }
}

/// Höchstzahl Zeichen je Eintrag. Windows speichert UTF-16 und erlaubt 2560 Bytes, also
/// 1280 Zeichen; mit Abstand darunter bleiben auch Werte mit Sonderzeichen sicher.
const CHUNK_CHARS: usize = 1000;
/// Inhalt des Haupteintrags, wenn der Wert in Teilen liegt: `bk-chunks:<Anzahl>`.
const CHUNK_MARK: &str = "bk-chunks:";

fn chunk_name(name: &str, i: usize) -> String {
    format!("{name}#part{i}")
}

fn chunk_count(main: Option<&str>) -> usize {
    main.and_then(|v| v.strip_prefix(CHUNK_MARK)).and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Speichert einen Wert; ist er länger als [`CHUNK_CHARS`], in mehreren Einträgen
/// `name#part0`, `name#part1` … und im Haupteintrag nur die Anzahl der Teile.
fn set_chunked(raw: &dyn SecretStore, name: &str, value: &str) -> Result<(), AuthError> {
    let old = chunk_count(raw.get(name).ok().flatten().as_deref());
    let chars: Vec<char> = value.chars().collect();
    let parts: Vec<String> = if chars.len() > CHUNK_CHARS && !value.starts_with(CHUNK_MARK) {
        chars.chunks(CHUNK_CHARS).map(|c| c.iter().collect()).collect()
    } else {
        Vec::new()
    };
    for (i, part) in parts.iter().enumerate() {
        raw.set(&chunk_name(name, i), part)?;
    }
    if parts.is_empty() {
        raw.set(name, value)?;
    } else {
        raw.set(name, &format!("{CHUNK_MARK}{}", parts.len()))?;
    }
    // Übrige Teile eines früheren, längeren Werts aufräumen.
    for i in parts.len()..old {
        raw.delete(&chunk_name(name, i))?;
    }
    Ok(())
}

fn get_chunked(raw: &dyn SecretStore, name: &str) -> Result<Option<String>, AuthError> {
    let Some(main) = raw.get(name)? else { return Ok(None) };
    let n = chunk_count(Some(&main));
    if n == 0 {
        return Ok(Some(main));
    }
    let mut value = String::new();
    for i in 0..n {
        match raw.get(&chunk_name(name, i))? {
            Some(part) => value.push_str(&part),
            None => return Err(AuthError::Keyring(format!("Teil {} von {n} fehlt im Schlüsselbund", i + 1))),
        }
    }
    Ok(Some(value))
}

fn delete_chunked(raw: &dyn SecretStore, name: &str) -> Result<(), AuthError> {
    let n = chunk_count(raw.get(name).ok().flatten().as_deref());
    for i in 0..n {
        raw.delete(&chunk_name(name, i))?;
    }
    raw.delete(name)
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
    let name = format!("cache-key:{profile}");
    let mut key = [0u8; CACHE_KEY_LEN];
    getrandom::fill(&mut key).map_err(|e| AuthError::Keyring(format!("Zufallsgenerator: {e}")))?;
    s.set(&name, &key.iter().map(|b| format!("{b:02x}")).collect::<String>())?;
    Ok(key)
}

/// Vorhandener Cache-Schlüssel, ohne einen neuen anzulegen.
pub fn existing_cache_key(s: &dyn SecretStore, profile: &str) -> Result<Option<[u8; CACHE_KEY_LEN]>, AuthError> {
    match s.get(&format!("cache-key:{profile}"))? {
        Some(hex) => parse_hex(&hex).map(Some).ok_or_else(|| AuthError::Keyring("Cache-Schlüssel im Schlüsselbund ist beschädigt".into())),
        None => Ok(None),
    }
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

    /// Speicher, der wie Windows zu lange Einträge ablehnt.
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
    fn long_values_are_split_and_cleaned_up() {
        let raw = Limited::default();
        let long: String = (0..3500).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
        set_chunked(&raw, "t", &long).unwrap();
        assert_eq!(raw.get("t").unwrap().as_deref(), Some("bk-chunks:4"));
        assert_eq!(get_chunked(&raw, "t").unwrap().as_deref(), Some(long.as_str()));

        // Kürzerer Wert danach: alte Teile verschwinden.
        set_chunked(&raw, "t", "kurz").unwrap();
        assert_eq!(get_chunked(&raw, "t").unwrap().as_deref(), Some("kurz"));
        assert_eq!(raw.get("t#part0").unwrap(), None);
        assert_eq!(raw.get("t#part3").unwrap(), None);

        set_chunked(&raw, "t", &long).unwrap();
        delete_chunked(&raw, "t").unwrap();
        assert_eq!(get_chunked(&raw, "t").unwrap(), None);
        assert_eq!(raw.get("t#part1").unwrap(), None);
    }

    #[test]
    fn short_values_stay_in_one_entry() {
        let raw = Limited::default();
        set_chunked(&raw, "p", "geheim").unwrap();
        assert_eq!(raw.get("p").unwrap().as_deref(), Some("geheim"));
        assert_eq!(raw.get("p#part0").unwrap(), None);
    }
}
