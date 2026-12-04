//! Kleine HTTPS-Abrufe (z. B. Website-Symbole), mit demselben TLS wie die Anmeldung.

use std::time::Duration;

/// Antwort eines erfolgreichen Abrufs: Inhaltstyp und Bytes.
pub type Fetched = (String, Vec<u8>);

/// Lädt `url` (nur HTTPS) mit höchstens `max` Bytes und `secs` Sekunden Zeit.
/// `Ok(None)`: Der Server hat geantwortet, aber nichts Brauchbares (Fehlerstatus, zu groß).
/// `Err`: keine Verbindung, etwa offline.
pub async fn get_small(url: &str, max: usize, secs: u64) -> Result<Option<Fetched>, String> {
    if !url.starts_with("https://") {
        return Ok(None);
    }
    let client = crate::oauth::http().map_err(|e| e.to_string())?;
    let mut resp = client
        .get(url)
        .timeout(Duration::from_secs(secs))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Ok(None);
    }
    let mime = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
        .unwrap_or_default();
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if body.len() + chunk.len() > max {
            return Ok(None);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(Some((mime, body)))
}
