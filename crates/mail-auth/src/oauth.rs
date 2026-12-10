//! OAuth2 für Google und Microsoft nach RFC 8252 (native Apps):
//! Authorization-Code mit PKCE (S256), Login im System-Browser und Redirect
//! auf einen zufälligen Port an 127.0.0.1. Das Zugriffstoken wird nur im
//! Speicher gehalten, das Refresh-Token im Schlüsselbund (siehe `secrets`).

use crate::{AuthError, TokenSet};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use mail_core::OAuthProvider;
use rustls_platform_verifier::BuilderVerifierExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Feste Daten eines Anbieters.
#[derive(Debug, Clone)]
pub struct OAuthConfig {
    pub provider: OAuthProvider,
    pub client_id: String,
    /// Google verlangt ihn auch bei Desktop-Apps; dort ist er laut Google nicht geheim.
    pub client_secret: Option<String>,
    pub authorize_url: String,
    pub token_url: String,
    pub scopes: Vec<String>,
    pub extra_params: Vec<(String, String)>,
}

/// Eigene Microsoft-App aus den Einstellungen (Datei `oauth.json` im Datenordner).
/// Die Client-ID einer öffentlichen Desktop-App ist kein Geheimnis; ein Schlüssel
/// wird hier nie gespeichert.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, Deserialize)]
pub struct MicrosoftApp {
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub tenant: String,
}

#[derive(Debug, Default, serde::Serialize, Deserialize)]
struct Overrides {
    #[serde(default)]
    microsoft: MicrosoftApp,
}

static OVERRIDE_FILE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Legt fest, wo die Einstellungen aus der Oberfläche liegen (einmal beim Start).
pub fn set_override_file(path: std::path::PathBuf) {
    let _ = OVERRIDE_FILE.set(path);
}

fn read_overrides() -> Overrides {
    OVERRIDE_FILE
        .get()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Die in den Einstellungen eingetragene Microsoft-App (leer, wenn keine).
pub fn microsoft_app() -> MicrosoftApp {
    read_overrides().microsoft
}

/// Prüft und speichert die eigene Microsoft-App. Leere Client-ID entfernt sie.
pub fn save_microsoft_app(app: &MicrosoftApp) -> Result<(), AuthError> {
    let client_id = app.client_id.trim();
    let tenant = app.tenant.trim();
    if !client_id.is_empty() && !is_guid(client_id) {
        return Err(AuthError::Invalid("Die Client-ID hat das Format 00000000-0000-0000-0000-000000000000".into()));
    }
    if !valid_tenant(tenant) {
        return Err(AuthError::Invalid("Mandant: nur Buchstaben, Ziffern, Punkt und Bindestrich".into()));
    }
    let path = OVERRIDE_FILE.get().ok_or_else(|| AuthError::Invalid("Kein Datenordner".into()))?;
    let mut all = read_overrides();
    all.microsoft = MicrosoftApp { client_id: client_id.to_ascii_lowercase(), tenant: tenant.into() };
    let json = serde_json::to_string_pretty(&all).map_err(|e| AuthError::Invalid(e.to_string()))?;
    std::fs::write(path, json).map_err(|e| AuthError::Invalid(format!("{}: {e}", path.display())))
}

fn is_guid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12]) && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn valid_tenant(t: &str) -> bool {
    t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
}

/// Client-IDs werden beim Bauen über Umgebungsvariablen eingebettet und können
/// zur Laufzeit mit denselben Variablen überschrieben werden.
fn setting(name: &str, built_in: Option<&'static str>) -> Option<String> {
    std::env::var(name).ok().or(built_in.map(str::to_string)).filter(|s| !s.trim().is_empty())
}

impl OAuthConfig {
    pub fn google() -> Result<Self, AuthError> {
        let client_id = setting("BRIEFKARSTEN_GOOGLE_CLIENT_ID", option_env!("BRIEFKARSTEN_GOOGLE_CLIENT_ID"))
            .ok_or_else(|| AuthError::NotConfigured("Google".into()))?;
        Ok(Self {
            provider: OAuthProvider::Google,
            client_id,
            client_secret: setting("BRIEFKARSTEN_GOOGLE_CLIENT_SECRET", option_env!("BRIEFKARSTEN_GOOGLE_CLIENT_SECRET")),
            authorize_url: crate::google::AUTHORIZE_URL.into(),
            token_url: crate::google::TOKEN_URL.into(),
            scopes: crate::google::SCOPES.iter().map(|s| s.to_string()).collect(),
            // Nur mit `access_type=offline` und `prompt=consent` gibt Google ein Refresh-Token heraus.
            extra_params: vec![("access_type".into(), "offline".into()), ("prompt".into(), "consent".into())],
        })
    }

    pub fn microsoft() -> Result<Self, AuthError> {
        // Vorrang: Umgebungsvariable, dann Einstellungen, dann eingebaute ID.
        let own = microsoft_app();
        let own_id = Some(own.client_id).filter(|s| !s.is_empty());
        let client_id = std::env::var("BRIEFKARSTEN_MICROSOFT_CLIENT_ID")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or(own_id.clone())
            .or_else(|| setting("BRIEFKARSTEN_MICROSOFT_CLIENT_ID", option_env!("BRIEFKARSTEN_MICROSOFT_CLIENT_ID")))
            .ok_or_else(|| AuthError::NotConfigured("Microsoft".into()))?;
        let own_tenant = own_id.and(Some(own.tenant)).filter(|s| !s.is_empty());
        let tenant = std::env::var("BRIEFKARSTEN_MICROSOFT_TENANT")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or(own_tenant)
            .or_else(|| setting("BRIEFKARSTEN_MICROSOFT_TENANT", option_env!("BRIEFKARSTEN_MICROSOFT_TENANT")))
            .filter(|t| valid_tenant(t))
            .unwrap_or_else(|| crate::microsoft::DEFAULT_TENANT.into());
        Ok(Self {
            provider: OAuthProvider::Microsoft,
            client_id,
            client_secret: None,
            authorize_url: crate::microsoft::authorize_url(&tenant),
            token_url: crate::microsoft::token_url(&tenant),
            scopes: crate::microsoft::SCOPES.iter().map(|s| s.to_string()).collect(),
            extra_params: vec![("prompt".into(), "select_account".into())],
        })
    }

    pub fn for_provider(p: OAuthProvider) -> Result<Self, AuthError> {
        match p {
            OAuthProvider::Google => Self::google(),
            OAuthProvider::Microsoft => Self::microsoft(),
        }
    }
}

/// Ergebnis eines erfolgreichen Logins.
#[derive(Debug, Clone)]
pub struct LoginResult {
    pub tokens: TokenSet,
    /// E-Mail-Adresse laut ID-Token, falls der Anbieter eine liefert.
    pub email: Option<String>,
    pub name: Option<String>,
}

/// Ein begonnener Login: Die App öffnet `authorize_url` im Browser und wartet
/// dann mit [`PendingLogin::finish`] auf den Redirect.
pub struct PendingLogin {
    listener: TcpListener,
    verifier: String,
    state: String,
    redirect_uri: String,
    pub authorize_url: String,
}

fn random_b64(len: usize) -> Result<String, AuthError> {
    let mut b = vec![0u8; len];
    getrandom::fill(&mut b).map_err(|e| AuthError::OAuth(format!("Zufallsgenerator: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}

pub fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub async fn start_login(cfg: &OAuthConfig, login_hint: Option<&str>) -> Result<PendingLogin, AuthError> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.map_err(|e| AuthError::OAuth(format!("Lokaler Port: {e}")))?;
    let port = listener.local_addr().map_err(|e| AuthError::OAuth(e.to_string()))?.port();
    let redirect_uri = format!("http://127.0.0.1:{port}/");
    let verifier = random_b64(48)?;
    let state = random_b64(24)?;

    let mut url = url::Url::parse(&cfg.authorize_url).map_err(|e| AuthError::OAuth(e.to_string()))?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("response_type", "code")
            .append_pair("client_id", &cfg.client_id)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("scope", &cfg.scopes.join(" "))
            .append_pair("state", &state)
            .append_pair("code_challenge", &pkce_challenge(&verifier))
            .append_pair("code_challenge_method", "S256");
        for (k, v) in &cfg.extra_params {
            q.append_pair(k, v);
        }
        if let Some(h) = login_hint.filter(|h| !h.is_empty()) {
            q.append_pair("login_hint", h);
        }
    }
    Ok(PendingLogin { listener, verifier, state, redirect_uri, authorize_url: url.into() })
}

const PAGE_OK: &str = "<!doctype html><meta charset=utf-8><title>Briefkarsten</title>\
<body style=\"font-family:system-ui,sans-serif;padding:3em;text-align:center\">\
<h2>Anmeldung erfolgreich</h2><p>Sie können dieses Fenster schließen und zu Briefkarsten zurückkehren.</p>";
const PAGE_ERR: &str = "<!doctype html><meta charset=utf-8><title>Briefkarsten</title>\
<body style=\"font-family:system-ui,sans-serif;padding:3em;text-align:center\">\
<h2>Anmeldung abgebrochen</h2><p>Bitte in Briefkarsten erneut versuchen.</p>";

impl PendingLogin {
    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }

    /// Wartet auf den Redirect des Browsers (höchstens `timeout`) und tauscht den Code gegen Tokens.
    pub async fn finish(self, cfg: &OAuthConfig, timeout: Duration) -> Result<LoginResult, AuthError> {
        let code = tokio::time::timeout(timeout, self.wait_for_code())
            .await
            .map_err(|_| AuthError::OAuth("Zeitüberschreitung: Die Anmeldung im Browser wurde nicht abgeschlossen".into()))??;
        let form = vec![
            ("grant_type", "authorization_code".to_string()),
            ("code", code),
            ("redirect_uri", self.redirect_uri.clone()),
            ("code_verifier", self.verifier.clone()),
        ];
        let resp = token_request(cfg, form).await?;
        let (email, name) = resp.id_token.as_deref().map(id_token_claims).unwrap_or_default();
        let refresh = resp.refresh_token.clone();
        Ok(LoginResult { tokens: resp.into_tokens(refresh), email, name })
    }

    async fn wait_for_code(&self) -> Result<String, AuthError> {
        loop {
            let (mut sock, _) = self.listener.accept().await.map_err(|e| AuthError::OAuth(e.to_string()))?;
            let mut buf = vec![0u8; 8192];
            let n = match tokio::time::timeout(Duration::from_secs(10), sock.read(&mut buf)).await {
                Ok(Ok(n)) => n,
                _ => continue,
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let target = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
            let url = url::Url::parse(&format!("http://127.0.0.1{target}")).map_err(|e| AuthError::OAuth(e.to_string()))?;
            let get = |k: &str| url.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());

            // Anfragen ohne OAuth-Parameter (z. B. /favicon.ico) ignorieren.
            if get("code").is_none() && get("error").is_none() {
                let _ = sock.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
                continue;
            }
            let ok = get("state").as_deref() == Some(self.state.as_str()) && get("code").is_some();
            let page = if ok { PAGE_OK } else { PAGE_ERR };
            let _ = sock
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
                        page.len()
                    )
                    .as_bytes(),
                )
                .await;
            if let Some(err) = get("error") {
                let desc = get("error_description").unwrap_or_default();
                return Err(AuthError::OAuth(format!("Der Anbieter meldet „{err}“ {desc}").trim().to_string()));
            }
            if get("state").as_deref() != Some(self.state.as_str()) {
                // Schutz vor untergeschobenen Redirects (CSRF).
                return Err(AuthError::OAuth("Ungültige Antwort im Browser (state passt nicht)".into()));
            }
            return Ok(get("code").unwrap_or_default());
        }
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    id_token: Option<String>,
}

impl TokenResponse {
    fn into_tokens(self, refresh: Option<String>) -> TokenSet {
        TokenSet { access_token: self.access_token, refresh_token: refresh, expires_at: now() + self.expires_in.unwrap_or(3600) }
    }
}

#[derive(Debug, Deserialize)]
struct TokenError {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

pub(crate) fn http() -> Result<reqwest::Client, AuthError> {
    // ring bleibt der TLS-Anbieter (ohne C-Toolchain unter Windows). rustls 0.23.48 markiert
    // ihn als veraltet, weil er keine Post-Quanten-Verfahren kann; TLS selbst ist unverändert.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .and_then(|b| b.with_platform_verifier())
        .map_err(|e| AuthError::OAuth(format!("TLS: {e}")))?
        .with_no_client_auth();
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .timeout(Duration::from_secs(30))
        .user_agent(concat!("Briefkarsten/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| AuthError::OAuth(e.to_string()))
}

async fn token_request(cfg: &OAuthConfig, mut form: Vec<(&'static str, String)>) -> Result<TokenResponse, AuthError> {
    form.push(("client_id", cfg.client_id.clone()));
    if let Some(s) = &cfg.client_secret {
        form.push(("client_secret", s.clone()));
    }
    let resp = http()?
        .post(&cfg.token_url)
        .form(&form)
        .send()
        .await
        .map_err(|e| AuthError::OAuth(format!("Token-Anfrage: {e}")))?;
    let status = resp.status();
    let body = resp.bytes().await.map_err(|e| AuthError::OAuth(e.to_string()))?;
    if !status.is_success() {
        let msg = serde_json::from_slice::<TokenError>(&body)
            .map(|e| format!("{} {}", e.error, e.error_description.unwrap_or_default()))
            .unwrap_or_else(|_| format!("HTTP {status}"));
        return Err(if msg.starts_with("invalid_grant") {
            AuthError::Revoked(msg.trim().to_string())
        } else {
            AuthError::OAuth(msg.trim().to_string())
        });
    }
    serde_json::from_slice(&body).map_err(|e| AuthError::OAuth(format!("Antwort nicht lesbar: {e}")))
}

/// Holt ein neues Zugriffstoken. Manche Anbieter (Microsoft) rotieren dabei das
/// Refresh-Token; dann steht das neue in `refresh_token`.
pub async fn refresh(cfg: &OAuthConfig, refresh_token: &str) -> Result<TokenSet, AuthError> {
    let form = vec![("grant_type", "refresh_token".to_string()), ("refresh_token", refresh_token.to_string())];
    let resp = token_request(cfg, form).await?;
    let new_refresh = resp.refresh_token.clone().or_else(|| Some(refresh_token.to_string()));
    Ok(resp.into_tokens(new_refresh))
}

/// Liest E-Mail und Namen aus dem ID-Token. Die Signatur muss hier nicht geprüft
/// werden, weil das Token direkt per TLS vom Token-Endpunkt kommt (OpenID Connect 3.1.3.7).
fn id_token_claims(token: &str) -> (Option<String>, Option<String>) {
    let Some(payload) = token.split('.').nth(1) else { return (None, None) };
    let Ok(bytes) = URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')) else { return (None, None) };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) else { return (None, None) };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    (s("email").or_else(|| s("preferred_username")), s("name"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn guid_and_tenant_checks() {
        assert!(super::is_guid("0123abcd-0000-4f00-a000-0123456789AB"));
        assert!(!super::is_guid("0123abcd-0000-4f00-a000-0123456789"));
        assert!(!super::is_guid("xyz"));
        assert!(super::valid_tenant("consumers"));
        assert!(super::valid_tenant(""));
        assert!(!super::valid_tenant("a/b"));
    }

    use super::*;

    #[test]
    fn http_client_uses_our_tls_config() {
        // Passt die rustls-Version nicht zu reqwest, schlägt build() mit
        // „unknown TLS backend“ fehl.
        http().expect("HTTP-Client mit eigener TLS-Konfiguration");
    }

    #[test]
    fn pkce_matches_rfc7636_example() {
        // Beispiel aus RFC 7636, Anhang B.
        assert_eq!(pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn reads_email_from_id_token() {
        let payload = URL_SAFE_NO_PAD.encode(br#"{"email":"tobi@gmail.com","name":"Tobi"}"#);
        assert_eq!(id_token_claims(&format!("x.{payload}.y")), (Some("tobi@gmail.com".into()), Some("Tobi".into())));
        let ms = URL_SAFE_NO_PAD.encode(br#"{"preferred_username":"t@firma.de"}"#);
        assert_eq!(id_token_claims(&format!("x.{ms}.y")).0.as_deref(), Some("t@firma.de"));
    }

    #[tokio::test]
    async fn authorize_url_has_pkce_and_loopback() {
        let cfg = OAuthConfig {
            provider: OAuthProvider::Google,
            client_id: "cid".into(),
            client_secret: None,
            authorize_url: "https://auth.example/authorize".into(),
            token_url: "https://auth.example/token".into(),
            scopes: vec!["a".into(), "b".into()],
            extra_params: vec![("access_type".into(), "offline".into())],
        };
        let p = start_login(&cfg, Some("tobi@gmail.com")).await.unwrap();
        let u = url::Url::parse(&p.authorize_url).unwrap();
        let q: std::collections::HashMap<_, _> = u.query_pairs().into_owned().collect();
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["code_challenge"], pkce_challenge(&p.verifier));
        assert_eq!(q["scope"], "a b");
        assert_eq!(q["login_hint"], "tobi@gmail.com");
        assert!(q["redirect_uri"].starts_with("http://127.0.0.1:"));
        assert_eq!(q["access_type"], "offline");
    }
}

