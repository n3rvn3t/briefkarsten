//! Tresor mit Master-Passwort für die portable Version.
//!
//! Alle Geheimnisse (Passwörter, Refresh-Tokens, Cache-Schlüssel) liegen
//! verschlüsselt in einer Datei im Datenordner. Der Schlüssel wird mit
//! Argon2id aus dem Master-Passwort abgeleitet, verschlüsselt wird mit
//! XChaCha20-Poly1305. Die Kopfdaten (Version, KDF-Parameter, Salt) sind als
//! zusätzliche authentifizierte Daten an den Geheimtext gebunden, damit sie
//! sich nicht unbemerkt austauschen lassen. Jeder Schreibvorgang nutzt eine
//! neue Zufalls-Nonce und ersetzt die Datei atomar.

use crate::secrets::SecretStore;
use crate::AuthError;
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use zeroize::{Zeroize, Zeroizing};

pub const MIN_PASSWORD_LEN: usize = 8;

/// Argon2id-Parameter: 64 MiB Speicher, 3 Durchläufe (OWASP-Empfehlung).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self { m_kib: 64 * 1024, t: 3, p: 1 }
    }
}

#[derive(Serialize, Deserialize)]
struct Header {
    version: u32,
    kdf: String,
    params: KdfParams,
    salt: String,
}

#[derive(Serialize, Deserialize)]
struct VaultFile {
    #[serde(flatten)]
    header: Header,
    nonce: String,
    ciphertext: String,
}

struct Inner {
    key: Zeroizing<[u8; 32]>,
    salt: [u8; 16],
    params: KdfParams,
    entries: HashMap<String, String>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        for v in self.entries.values_mut() {
            v.zeroize();
        }
    }
}

pub struct Vault {
    path: PathBuf,
    inner: Mutex<Inner>,
}

fn verr(e: impl std::fmt::Display) -> AuthError {
    AuthError::Vault(e.to_string())
}

fn random<const N: usize>() -> Result<[u8; N], AuthError> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| verr(format!("Zufallsgenerator: {e}")))?;
    Ok(b)
}

fn derive(password: &str, salt: &[u8], p: KdfParams) -> Result<Zeroizing<[u8; 32]>, AuthError> {
    let params = Params::new(p.m_kib, p.t, p.p, Some(32)).map_err(verr)?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .map_err(verr)?;
    Ok(key)
}

fn cipher(key: &[u8; 32]) -> Result<XChaCha20Poly1305, AuthError> {
    XChaCha20Poly1305::new_from_slice(key).map_err(verr)
}

fn header(salt: &[u8], params: KdfParams) -> Header {
    Header { version: 1, kdf: "argon2id".into(), params, salt: B64.encode(salt) }
}

impl Vault {
    pub fn exists(path: &Path) -> bool {
        path.is_file()
    }

    /// Legt einen neuen, leeren Tresor an. Eine vorhandene Datei wird nicht überschrieben.
    pub fn create(path: &Path, password: &str) -> Result<Self, AuthError> {
        Self::create_with(path, password, KdfParams::default())
    }

    pub fn create_with(path: &Path, password: &str, params: KdfParams) -> Result<Self, AuthError> {
        if password.chars().count() < MIN_PASSWORD_LEN {
            return Err(verr(format!("Das Master-Passwort muss mindestens {MIN_PASSWORD_LEN} Zeichen haben")));
        }
        if path.exists() {
            return Err(verr("Es gibt bereits einen Tresor"));
        }
        let salt = random::<16>()?;
        let key = derive(password, &salt, params)?;
        let vault = Self { path: path.into(), inner: Mutex::new(Inner { key, salt, params, entries: HashMap::new() }) };
        vault.save(&vault.inner.lock().unwrap())?;
        Ok(vault)
    }

    /// Öffnet einen Tresor. Ein falsches Passwort ergibt `AuthError::WrongPassword`.
    pub fn unlock(path: &Path, password: &str) -> Result<Self, AuthError> {
        let raw = std::fs::read(path).map_err(verr)?;
        let file: VaultFile = serde_json::from_slice(&raw).map_err(verr)?;
        if file.header.version != 1 || file.header.kdf != "argon2id" {
            return Err(verr("Unbekanntes Tresor-Format"));
        }
        let salt: [u8; 16] = B64.decode(&file.header.salt).ok().and_then(|s| s.try_into().ok()).ok_or_else(|| verr("Salt beschädigt"))?;
        let nonce: [u8; 24] = B64.decode(&file.nonce).ok().and_then(|s| s.try_into().ok()).ok_or_else(|| verr("Nonce beschädigt"))?;
        let ct = B64.decode(&file.ciphertext).map_err(verr)?;
        let key = derive(password, &salt, file.header.params)?;
        let aad = serde_json::to_vec(&file.header).map_err(verr)?;
        let plain = Zeroizing::new(
            cipher(&key)?
                .decrypt(&XNonce::from(nonce), Payload { msg: &ct, aad: &aad })
                .map_err(|_| AuthError::WrongPassword)?,
        );
        let entries: HashMap<String, String> = serde_json::from_slice(&plain).map_err(verr)?;
        Ok(Self { path: path.into(), inner: Mutex::new(Inner { key, salt, params: file.header.params, entries }) })
    }

    /// Neues Master-Passwort; der Inhalt wird mit neuem Salt neu verschlüsselt.
    pub fn change_password(&self, new_password: &str) -> Result<(), AuthError> {
        if new_password.chars().count() < MIN_PASSWORD_LEN {
            return Err(verr(format!("Das Master-Passwort muss mindestens {MIN_PASSWORD_LEN} Zeichen haben")));
        }
        let mut inner = self.inner.lock().unwrap();
        let salt = random::<16>()?;
        inner.key = derive(new_password, &salt, inner.params)?;
        inner.salt = salt;
        self.save(&inner)
    }

    fn save(&self, inner: &Inner) -> Result<(), AuthError> {
        let header = header(&inner.salt, inner.params);
        let aad = serde_json::to_vec(&header).map_err(verr)?;
        let nonce = random::<24>()?;
        let plain = Zeroizing::new(serde_json::to_vec(&inner.entries).map_err(verr)?);
        let ct = cipher(&inner.key)?
            .encrypt(&XNonce::from(nonce), Payload { msg: &plain, aad: &aad })
            .map_err(verr)?;
        let file = VaultFile { header, nonce: B64.encode(nonce), ciphertext: B64.encode(ct) };
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&file).map_err(verr)?).map_err(verr)?;
        std::fs::rename(&tmp, &self.path).map_err(verr)
    }
}

impl SecretStore for Vault {
    fn get(&self, name: &str) -> Result<Option<String>, AuthError> {
        Ok(self.inner.lock().unwrap().entries.get(name).cloned())
    }

    fn set(&self, name: &str, value: &str) -> Result<(), AuthError> {
        let mut inner = self.inner.lock().unwrap();
        if inner.entries.get(name).map(String::as_str) == Some(value) {
            return Ok(());
        }
        if let Some(mut old) = inner.entries.insert(name.into(), value.into()) {
            old.zeroize();
        }
        self.save(&inner)
    }

    fn delete(&self, name: &str) -> Result<(), AuthError> {
        let mut inner = self.inner.lock().unwrap();
        match inner.entries.remove(name) {
            Some(mut old) => {
                old.zeroize();
                self.save(&inner)
            }
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets;

    // Kleine Parameter, damit die Tests schnell laufen.
    const FAST: KdfParams = KdfParams { m_kib: 256, t: 1, p: 1 };

    #[test]
    fn roundtrip_wrong_password_and_no_plaintext() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.json");
        let v = Vault::create_with(&path, "richtig-lang", FAST).unwrap();
        secrets::store_password(&v, "a1", "streng-geheim-123").unwrap();
        let key = secrets::cache_key(&v, "p").unwrap();
        drop(v);

        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("streng-geheim"));
        assert!(!raw.contains("account:"));

        assert!(matches!(Vault::unlock(&path, "falsch-falsch"), Err(AuthError::WrongPassword)));
        let v = Vault::unlock(&path, "richtig-lang").unwrap();
        assert_eq!(secrets::load_password(&v, "a1").unwrap().as_deref(), Some("streng-geheim-123"));
        assert_eq!(secrets::cache_key(&v, "p").unwrap(), key);
    }

    #[test]
    fn tampered_header_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.json");
        Vault::create_with(&path, "richtig-lang", FAST).unwrap();
        let mut f: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        f["params"]["t"] = 2.into();
        std::fs::write(&path, f.to_string()).unwrap();
        assert!(Vault::unlock(&path, "richtig-lang").is_err());
    }

    #[test]
    fn change_password_and_rules() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.json");
        assert!(Vault::create_with(&path, "kurz", FAST).is_err());
        let v = Vault::create_with(&path, "erstes-passwort", FAST).unwrap();
        assert!(Vault::create_with(&path, "erstes-passwort", FAST).is_err(), "nicht überschreiben");
        v.set("x", "1").unwrap();
        v.change_password("zweites-passwort").unwrap();
        assert!(matches!(Vault::unlock(&path, "erstes-passwort"), Err(AuthError::WrongPassword)));
        assert_eq!(Vault::unlock(&path, "zweites-passwort").unwrap().get("x").unwrap().as_deref(), Some("1"));
    }

    /// Tresore, die mit Briefkarsten 0.3.0 (argon2 0.5, chacha20poly1305 0.10)
    /// angelegt wurden, müssen sich nach jedem Modul-Update weiter öffnen lassen.
    #[test]
    fn opens_vaults_from_0_3() {
        let dir = tempfile::tempdir().unwrap();
        for (name, raw) in [
            ("fast", include_str!("../fixtures/vault-v1-fast.json")),
            ("default", include_str!("../fixtures/vault-v1-default.json")),
        ] {
            let path = dir.path().join(name);
            std::fs::write(&path, raw).unwrap();
            assert!(matches!(Vault::unlock(&path, "falsches-passwort"), Err(AuthError::WrongPassword)), "{name}");
            let v = Vault::unlock(&path, "altes-passwort-0.3").unwrap();
            assert_eq!(v.get("account:a1").unwrap().as_deref(), Some("Passwört mit Ümlaut €"), "{name}");
            assert_eq!(v.get("cache:p").unwrap().as_deref(), Some("00112233445566778899aabbccddeeff"), "{name}");
        }
    }
}
