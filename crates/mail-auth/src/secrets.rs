//! Geheimnisse ausschließlich im Schlüsselbund des Betriebssystems.

use crate::AuthError;
use std::collections::HashMap;
use std::sync::Mutex;

/// Eigener Eintrag im Schlüsselbund, getrennt vom bisherigen Briefkarsten: Beide Programme
/// laufen nebeneinander und dürfen sich weder Zugangsdaten noch Cache-Schlüssel teilen.
const SERVICE: &str = "Briefkarsten Neu";
pub const CACHE_KEY_LEN: usize = 32;

/// Abstraktion, damit Tests ohne echten Schlüsselbund laufen.
pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError>;
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError>;
    fn delete(&self, name: &str) -> Result<(), AuthError>;
}

/// Echter Schlüsselbund über das Crate `keyring`. Lange Werte liegen darin in mehreren
/// Einträgen, siehe `set_split`.
pub struct OsKeyring;

impl SecretStore for OsKeyring {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        get_split(&RawKeyring, name)
    }
    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        set_split(&RawKeyring, name, value)
    }
    fn delete(&self, name: &str) -> Result<(), AuthError> {
        delete_split(&RawKeyring, name)
    }
}

/// Ein Wert, ein Eintrag: so, wie das Betriebssystem ihn ablegt.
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

/// Die Windows-Anmeldeinformationsverwaltung nimmt je Eintrag höchstens 2560 Byte an, und
/// zwar in UTF-16. Manche Refresh-Tokens von Microsoft (z. B. nach einer Anmeldung mit
/// Passkey) sind länger. Ein Teil bleibt mit 1200 UTF-16-Einheiten (2400 Byte) darunter.
const PART_UNITS: usize = 1200;
/// Steht statt des Werts im Haupteintrag, wenn er aufgeteilt ist: Kennung, Satz, Anzahl.
const PARTS_MARK: &str = "briefkarsten-teile:";

fn part_name(name: &str, set: &str, i: usize) -> String {
    format!("{name}#{set}{i}")
}

/// Satz („a“ oder „b“) und Anzahl der Teile, wenn der Haupteintrag auf Teile verweist.
fn parts_of(main: &str) -> Option<(&str, usize)> {
    let (set, n) = main.strip_prefix(PARTS_MARK)?.split_once(':')?;
    Some((set, n.parse().ok()?))
}

fn split_value(value: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut units = 0;
    for c in value.chars() {
        if units + c.len_utf16() > PART_UNITS {
            parts.push(String::new());
            units = 0;
        }
        units += c.len_utf16();
        parts.last_mut().unwrap().push(c);
    }
    parts
}

fn get_split(raw: &dyn SecretStore, name: &str) -> Result<Option<String>, AuthError> {
    let Some(main) = raw.get(name)? else { return Ok(None) };
    let Some((set, n)) = parts_of(&main) else { return Ok(Some(main)) };
    let mut out = String::new();
    for i in 1..=n {
        // Fehlt ein Teil, ist der Wert unbrauchbar: wie „nicht vorhanden“ behandeln, dann
        // verlangt die App eine neue Anmeldung.
        let Some(part) = raw.get(&part_name(name, set, i))? else { return Ok(None) };
        out.push_str(&part);
    }
    Ok(Some(out))
}

/// Legt einen Wert ab, lange Werte in mehreren Einträgen. Die neuen Teile kommen neben die
/// alten, und erst danach zeigt der Haupteintrag auf sie. Bricht das Schreiben ab, bleibt
/// deshalb der alte Wert lesbar.
fn set_split(raw: &dyn SecretStore, name: &str, value: &str) -> Result<(), AuthError> {
    let before = raw.get(name)?;
    let old = before.as_deref().and_then(parts_of);
    let parts = split_value(value);
    if parts.len() == 1 {
        raw.set(name, value)?;
    } else {
        let set = if old.is_some_and(|(s, _)| s == "a") { "b" } else { "a" };
        for (i, part) in parts.iter().enumerate() {
            raw.set(&part_name(name, set, i + 1), part)?;
        }
        raw.set(name, &format!("{PARTS_MARK}{set}:{}", parts.len()))?;
    }
    delete_parts(raw, name, old)
}

fn delete_split(raw: &dyn SecretStore, name: &str) -> Result<(), AuthError> {
    // Lässt sich der Haupteintrag nicht lesen, wenigstens ihn löschen.
    let before = raw.get(name).ok().flatten();
    raw.delete(name)?;
    delete_parts(raw, name, before.as_deref().and_then(parts_of))
}

fn delete_parts(raw: &dyn SecretStore, name: &str, parts: Option<(&str, usize)>) -> Result<(), AuthError> {
    if let Some((set, n)) = parts {
        for i in 1..=n {
            raw.delete(&part_name(name, set, i))?;
        }
    }
    Ok(())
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
        set_split(&s, "t", &first).unwrap();
        assert_eq!(get_split(&s, "t").unwrap().as_deref(), Some(first.as_str()));
        set_split(&s, "t", &second).unwrap();
        assert_eq!(get_split(&s, "t").unwrap().as_deref(), Some(second.as_str()));
        assert_eq!(count(&s), 1 + split_value(&second).len(), "alte Teile sind weg");
        // Kurzer Wert: wieder ein einziger Eintrag.
        set_split(&s, "t", "kurz").unwrap();
        assert_eq!(get_split(&s, "t").unwrap().as_deref(), Some("kurz"));
        assert_eq!(count(&s), 1);
        set_split(&s, "t", &first).unwrap();
        delete_split(&s, "t").unwrap();
        assert_eq!(count(&s), 0);
    }

    #[test]
    fn fehlender_teil_gilt_als_nicht_vorhanden() {
        let s = Limited::default();
        set_split(&s, "t", &"a".repeat(3000)).unwrap();
        s.delete("t#a2").unwrap();
        assert_eq!(get_split(&s, "t").unwrap(), None);
    }
}
