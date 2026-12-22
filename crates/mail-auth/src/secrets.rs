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

/// Echter Schlüsselbund über das Crate `keyring`.
pub struct OsKeyring;

impl OsKeyring {
    fn entry(name: &str) -> Result<keyring::Entry, AuthError> {
        keyring::Entry::new(SERVICE, name).map_err(|e| AuthError::Keyring(e.to_string()))
    }
}

impl SecretStore for OsKeyring {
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
}
