//! Kontenliste in `accounts.json`. Enthält bewusst keine Geheimnisse.

use mail_core::Account;
use std::path::{Path, PathBuf};

pub struct AccountFile {
    path: PathBuf,
}

impl AccountFile {
    pub fn new(dir: &Path) -> Self {
        Self { path: dir.join("accounts.json") }
    }

    pub fn load(&self) -> Result<Vec<Account>, String> {
        match std::fs::read(&self.path) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("accounts.json ist beschädigt: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Schreibt atomar (temporäre Datei + Umbenennen).
    pub fn save(&self, accounts: &[Account]) -> Result<(), String> {
        let tmp = self.path.with_extension("json.tmp");
        let data = serde_json::to_vec_pretty(accounts).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}
