//! Kleine HTTPS-Abrufe (z. B. Website-Symbole), mit demselben TLS wie die Anmeldung.

use std::time::Duration;

/// Antwort eines erfolgreichen Abrufs: Inhaltstyp und Bytes.
pub type Fetched = (String, Vec<u8>);

/// Lädt `url` (nur HTTPS) mit höchstens `max` Bytes und `secs` Sekunden Zeit.
/// `Ok(None)`: Der Server hat geantwortet, aber nichts Brauchbares (Fehlerstatus, zu groß).
/// `Err`: keine Verbindung, etwa offline.
pub async fn get_small(url: &str, max: usize, secs: u64) -> Result<Option<Fetched>, String> {
    Ok(get_page(url, max, secs, false).await?.map(|(_, mime, body)| (mime, body)))
}

/// Wie [`get_small`], liefert aber zusätzlich die Adresse nach allen Weiterleitungen
/// (etwa von `example.de` auf `www.example.de`), damit relative Links auflösbar sind.
/// Endet eine Weiterleitung ohne HTTPS, gilt das als „nichts Brauchbares“.
/// `cut`: Bei mehr als `max` Bytes nur den Anfang liefern (für den Kopf einer Webseite).
pub async fn get_page(url: &str, max: usize, secs: u64, cut: bool) -> Result<Option<(String, String, Vec<u8>)>, String> {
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
    if !resp.status().is_success() || resp.url().scheme() != "https" {
        return Ok(None);
    }
    let final_url = resp.url().to_string();
    let mime = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
        .unwrap_or_default();
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        if body.len() + chunk.len() > max {
            if !cut {
                return Ok(None);
            }
            body.extend_from_slice(&chunk[..max - body.len()]);
            break;
        }
        body.extend_from_slice(&chunk);
    }
    Ok(Some((final_url, mime, body)))
}

/// Abbestellen per Ein-Klick nach RFC 8058: POST mit `List-Unsubscribe=One-Click` an die
/// HTTPS-Adresse aus `List-Unsubscribe`. Ohne Cookies und ohne Weiterleitung auf http.
pub async fn unsubscribe_one_click(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Nur HTTPS-Adressen werden aufgerufen".into());
    }
    let client = crate::oauth::http().map_err(|e| e.to_string())?;
    let resp = client
        .post(url)
        .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body("List-Unsubscribe=One-Click")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(format!("Der Absender hat mit Fehler {} geantwortet", resp.status().as_u16()))
    }
}
