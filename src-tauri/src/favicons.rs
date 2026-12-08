//! Website-Symbole (Favicons) der Absender-Domains: einmal laden, dann aus dem
//! verschlüsselten lokalen Speicher. Gefundene Symbole werden nach 30 Tagen neu
//! geholt, „keins gefunden“ nach 7 Tagen. Offline bleibt das alte Symbol.

use crate::AppState;
use base64::Engine as _;
use tauri::State;

/// Gefundenes Symbol: so lange gilt es (Sekunden).
const FRESH_FOUND: i64 = 30 * 24 * 3600;
/// Kein Symbol gefunden: so lange wird nicht neu gefragt.
const FRESH_NONE: i64 = 7 * 24 * 3600;
/// Größer ist kein Website-Symbol.
const MAX_BYTES: usize = 200 * 1024;

/// Bildtyp anhand der ersten Bytes; HTML-Fehlerseiten mit Status 200 fallen so heraus.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if bytes.starts_with(&[0, 0, 1, 0]) {
        Some("image/x-icon")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
        (head.contains("<svg") && !head.contains("<html")).then_some("image/svg+xml")
    }
}

/// Nur `https://<domain oder Subdomain>/favicon.ico` wird abgerufen.
pub fn allowed(domain: &str, candidate: &str) -> bool {
    let Ok(u) = url::Url::parse(candidate) else { return false };
    let Some(host) = u.host_str() else { return false };
    let host = host.to_ascii_lowercase();
    let domain = domain.to_ascii_lowercase();
    u.scheme() == "https"
        && u.port().is_none()
        && u.path() == "/favicon.ico"
        && u.query().is_none()
        && !domain.is_empty()
        && (host == domain || host.ends_with(&format!(".{domain}")))
}

/// Muss neu geladen werden?
pub fn stale(entry: Option<&mail_store::CachedFavicon>, now: i64) -> bool {
    match entry {
        None => true,
        Some(e) => now - e.fetched > if e.image.is_some() { FRESH_FOUND } else { FRESH_NONE },
    }
}

fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// Liefert das Symbol als data:-URL oder `None` (dann zeigt die Oberfläche Initialen).
#[tauri::command]
pub async fn favicon(state: State<'_, AppState>, domain: String, candidates: Vec<String>) -> Result<Option<String>, String> {
    let engine = state.engine()?;
    Ok(load(&engine, &domain, &candidates).await?.map(|(m, b)| data_url(&m, &b)))
}

/// Symbol aus dem Speicher oder (wenn veraltet) frisch aus dem Netz: Bildtyp und Bytes.
pub async fn load(engine: &crate::engine::Engine, domain: &str, candidates: &[String]) -> Result<Option<(String, Vec<u8>)>, String> {
    let domain = domain.to_ascii_lowercase();
    let now = mail_auth::oauth::now();
    let cached = engine.cached_favicon(&domain)?;
    if !stale(cached.as_ref(), now) {
        return Ok(cached.and_then(|c| c.image));
    }
    let mut offline = false;
    for url in candidates.iter().filter(|c| allowed(&domain, c)) {
        match mail_auth::web::get_small(url, MAX_BYTES, 10).await {
            Ok(Some((_, bytes))) => {
                if let Some(mime) = sniff(&bytes) {
                    engine.put_favicon(&domain, now, Some((mime, &bytes)))?;
                    return Ok(Some((mime.to_string(), bytes)));
                }
            }
            Ok(None) => {}
            Err(_) => offline = true,
        }
    }
    if offline {
        // Keine Verbindung: Altes behalten und später nochmal versuchen.
        return Ok(cached.and_then(|c| c.image));
    }
    engine.put_favicon(&domain, now, None)?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_store::CachedFavicon;

    #[test]
    fn erkennt_bildtypen() {
        assert_eq!(sniff(b"\x89PNG\r\n"), Some("image/png"));
        assert_eq!(sniff(&[0, 0, 1, 0, 1]), Some("image/x-icon"));
        assert_eq!(sniff(b"<?xml version=\"1.0\"?><svg xmlns=\"x\"/>"), Some("image/svg+xml"));
        assert_eq!(sniff(b"<!DOCTYPE html><html><body>404</body></html>"), None);
    }

    #[test]
    fn nur_favicon_der_domain() {
        assert!(allowed("github.com", "https://github.com/favicon.ico"));
        assert!(allowed("github.com", "https://news.github.com/favicon.ico"));
        assert!(!allowed("github.com", "http://github.com/favicon.ico"));
        assert!(!allowed("github.com", "https://evilgithub.com/favicon.ico"));
        assert!(!allowed("github.com", "https://github.com/x.png"));
        assert!(!allowed("github.com", "https://github.com:8443/favicon.ico"));
        assert!(!allowed("", "https://github.com/favicon.ico"));
    }

    #[test]
    fn frische() {
        let found = CachedFavicon { fetched: 0, image: Some(("image/png".into(), vec![1])) };
        let none = CachedFavicon { fetched: 0, image: None };
        assert!(stale(None, 0));
        assert!(!stale(Some(&found), FRESH_NONE + 1));
        assert!(stale(Some(&found), FRESH_FOUND + 1));
        assert!(stale(Some(&none), FRESH_NONE + 1));
    }
}
