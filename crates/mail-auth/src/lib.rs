//! Anmeldung: Passwort-Konten und Microsoft OAuth2.
//!
//! - `secrets`: Passwörter, Tokens und den Cache-Schlüssel im Schlüsselbund
//!   des Betriebssystems ablegen (Windows-Anmeldeinformationsverwaltung,
//!   Secret Service unter Linux, Schlüsselbund unter macOS).
//! - `oauth`: Login im System-Browser (Authorization-Code + PKCE,
//!   Loopback-Redirect), Token-Tausch und -Erneuerung für Google und Microsoft.

use serde::{Deserialize, Serialize};

pub mod oauth;
pub mod secrets;
pub mod vault;

pub mod google {
    pub const AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
    pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
    /// Voller IMAP/SMTP-Zugriff; Google verlangt dafür eine Prüfung der App.
    pub const SCOPES: &[&str] = &["https://mail.google.com/", "openid", "email"];
    pub const IMAP_HOST: &str = "imap.gmail.com";
    pub const SMTP_HOST: &str = "smtp.gmail.com";
}

pub mod microsoft {
    /// `common` erlaubt private (outlook.com) und Firmenkonten (Entra ID).
    pub const AUTHORITY: &str = "https://login.microsoftonline.com/common/oauth2/v2.0";
    pub const AUTHORIZE_URL: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/authorize";
    pub const TOKEN_URL: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/token";

    pub const SCOPES: &[&str] = &[
        "https://outlook.office.com/IMAP.AccessAsUser.All",
        "https://outlook.office.com/POP.AccessAsUser.All",
        "https://outlook.office.com/SMTP.Send",
        "offline_access",
        "openid",
        "email",
    ];

    pub const IMAP_HOST: &str = "outlook.office365.com";
    pub const POP3_HOST: &str = "outlook.office365.com";
    pub const SMTP_HOST: &str = "smtp.office365.com";
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: Option<String>,
    /// Ablaufzeitpunkt als Unix-Sekunden.
    pub expires_at: i64,
}

impl TokenSet {
    /// Gilt als abgelaufen, wenn weniger als 60 s Restlaufzeit bleiben.
    pub fn is_expired(&self, now_unix: i64) -> bool {
        self.expires_at - now_unix < 60
    }
}

/// Unkodierter SASL-XOAUTH2-String (`user=..^Aauth=Bearer ..^A^A`).
/// Die Protokoll-Clients kodieren ihn selbst in Base64.
pub fn xoauth2_string(user: &str, access_token: &str) -> String {
    format!("user={user}\x01auth=Bearer {access_token}\x01\x01")
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("OAuth2 fehlgeschlagen: {0}")]
    OAuth(String),
    #[error("Schlüsselbund nicht verfügbar: {0}")]
    Keyring(String),
    #[error("Für die Anmeldung mit {0} ist in diesem Build keine Client-ID hinterlegt")]
    NotConfigured(String),
    #[error("Die Anmeldung ist abgelaufen oder wurde widerrufen, bitte neu anmelden ({0})")]
    Revoked(String),
    #[error("Das Master-Passwort ist falsch")]
    WrongPassword,
    #[error("Tresor-Datei: {0}")]
    Vault(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xoauth2_format() {
        assert_eq!(
            xoauth2_string("a@b.de", "tok"),
            "user=a@b.de\u{1}auth=Bearer tok\u{1}\u{1}"
        );
    }

    #[test]
    fn expiry_margin() {
        let t = TokenSet { access_token: "x".into(), refresh_token: None, expires_at: 1000 };
        assert!(!t.is_expired(900));
        assert!(t.is_expired(950));
    }
}
