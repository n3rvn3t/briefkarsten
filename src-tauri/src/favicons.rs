//! Absenderbilder (Website-Symbole) der Absender-Domains: einmal laden, dann aus dem
//! verschlüsselten lokalen Speicher. Gefundene Symbole werden nach 30 Tagen neu
//! geholt, „keins gefunden“ nach 7 Tagen. Offline bleibt das alte Symbol.
//!
//! Abgefragt wird nur die registrierbare Hauptdomain (Public Suffix List, siehe
//! `avatar::logo_domain`), nie eine Subdomain aus der Absenderadresse. So kann ein
//! Absender nicht über eine eigene Subdomain je Empfänger mitlesen, wann seine Mail
//! geöffnet wurde. Domains unter Plattformen wie `github.io` bekommen gar keinen Abruf.
//!
//! Reihenfolge: das Apple-Touch-Symbol (meist 180 Pixel), dann das größte Symbol, das
//! die Startseite angibt, dann `/favicon.ico`. Bilder unter 32 Pixeln gelten als
//! „keins“, dann zeigt die Oberfläche Initialen statt eines verwaschenen Mini-Logos.

use crate::AppState;
use base64::Engine as _;
use tauri::State;

/// Gefundenes Symbol: so lange gilt es (Sekunden).
const FRESH_FOUND: i64 = 30 * 24 * 3600;
/// Kein Symbol gefunden: so lange wird nicht neu gefragt.
const FRESH_NONE: i64 = 7 * 24 * 3600;
/// Größer ist kein Website-Symbol.
const MAX_BYTES: usize = 200 * 1024;
/// So viel der Startseite wird nach `<link rel="icon">` durchsucht.
const PAGE_BYTES: usize = 256 * 1024;
/// Kleinere Symbole sehen im Kreis verwaschen aus: lieber Initialen.
const MIN_PX: u32 = 32;
/// Höchstens so viele Bildabrufe je Domain.
const MAX_TRIES: usize = 5;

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

/// Ein Symbol aus dem Kopf der Startseite.
#[derive(Debug, Clone, PartialEq)]
pub struct IconLink {
    pub url: String,
    /// Apple-Touch-Symbol (groß, für Startbildschirme gedacht).
    pub touch: bool,
    /// Größte angegebene Kantenlänge; SVG und „any“ zählen als sehr groß.
    pub size: u32,
}

/// Wert eines Attributs aus einem einzelnen Tag (`<link rel="icon" href="…">`).
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(pos) = lower[from..].find(name) {
        let at = from + pos;
        from = at + name.len();
        // Nur ein ganzes Attribut, nicht etwa „data-href“.
        let before = lower[..at].chars().last();
        if !matches!(before, Some(c) if c.is_whitespace()) {
            continue;
        }
        let rest = lower[from..].trim_start();
        if !rest.starts_with('=') {
            continue;
        }
        let skip = tag.len() - lower[from..].len() + (lower[from..].len() - rest.len()) + 1;
        let value = tag[skip..].trim_start();
        let (q, body) = match value.chars().next() {
            Some(c @ ('"' | '\'')) => (Some(c), &value[1..]),
            _ => (None, value),
        };
        let end = match q {
            Some(c) => body.find(c).unwrap_or(body.len()),
            None => body.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(body.len()),
        };
        return Some(body[..end].replace("&amp;", "&"));
    }
    None
}

/// Symbole aus `<link rel="…icon…">` im Kopf der Seite, mit `base` als Ausgangsadresse.
pub fn icon_links(html: &str, base: &str) -> Vec<IconLink> {
    let Ok(base) = url::Url::parse(base) else { return Vec::new() };
    let lower = html.to_ascii_lowercase();
    let end = lower.find("</head").unwrap_or(lower.len());
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(pos) = lower[from..end].find("<link") {
        let start = from + pos;
        let stop = lower[start..end].find('>').map(|e| start + e).unwrap_or(end);
        from = stop.max(start + 5);
        let tag = &html[start..stop];
        let Some(rel) = attr(tag, "rel") else { continue };
        let rel = rel.to_ascii_lowercase();
        let words: Vec<&str> = rel.split_whitespace().collect();
        let touch = words.iter().any(|w| w.starts_with("apple-touch-icon"));
        if !touch && !words.contains(&"icon") {
            continue;
        }
        let Some(href) = attr(tag, "href") else { continue };
        let Ok(u) = base.join(href.trim()) else { continue };
        if !fetchable(&u) {
            continue;
        }
        let ty = attr(tag, "type").unwrap_or_default().to_ascii_lowercase();
        let sizes = attr(tag, "sizes").unwrap_or_default().to_ascii_lowercase();
        let size = if ty.contains("svg") || u.path().to_ascii_lowercase().ends_with(".svg") || sizes.contains("any") {
            1024
        } else {
            sizes
                .split_whitespace()
                .filter_map(|s| s.split_once('x').and_then(|(w, h)| Some(w.parse::<u32>().ok()?.max(h.parse().ok()?))))
                .max()
                .unwrap_or(if touch { 180 } else { 0 })
        };
        out.push(IconLink { url: u.to_string(), touch, size });
    }
    out
}

/// Nur HTTPS ohne Port und Zugangsdaten, kein Rechner im eigenen Netz (keine IP-Adresse,
/// kein Name ohne Punkt wie `localhost`). So kann eine Startseite die App nicht auf
/// Geräte im Heimnetz lenken.
pub fn fetchable(u: &url::Url) -> bool {
    let host = match u.host() {
        Some(url::Host::Domain(d)) => d.to_ascii_lowercase(),
        _ => return false,
    };
    u.scheme() == "https"
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && host.contains('.')
        && !host.ends_with(".local")
        && !host.ends_with(".localhost")
}

/// Abrufliste für eine Hauptdomain: Touch-Symbole und große Symbole der Startseite
/// zuerst, dann die üblichen festen Adressen. Ohne Doppelte.
pub fn candidates(domain: &str, page: &[IconLink]) -> Vec<String> {
    let mut links = page.to_vec();
    // Touch-Symbole vor allen anderen, sonst das größte zuerst.
    links.sort_by_key(|l| (std::cmp::Reverse(l.touch), std::cmp::Reverse(l.size)));
    let mut out: Vec<String> = Vec::new();
    let fixed = [format!("https://{domain}/apple-touch-icon.png"), format!("https://{domain}/favicon.ico")];
    for u in links.into_iter().map(|l| l.url).chain(fixed) {
        if !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

/// Kantenlänge eines Bildes (die größere Seite); SVG ist beliebig groß.
pub fn pixels(mime: &str, bytes: &[u8]) -> Option<u32> {
    if mime == "image/svg+xml" {
        return Some(u32::MAX);
    }
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    Some(w.max(h))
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
/// `domain` darf eine beliebige Absender-Domain sein; abgefragt wird nur ihre Hauptdomain.
#[tauri::command]
pub async fn favicon(state: State<'_, AppState>, domain: String) -> Result<Option<String>, String> {
    let engine = state.engine()?;
    Ok(load(&engine, &domain).await?.map(|(m, b)| data_url(&m, &b)))
}

/// Symbol aus dem Speicher oder (wenn veraltet) frisch aus dem Netz: Bildtyp und Bytes.
pub async fn load(engine: &crate::engine::Engine, domain: &str) -> Result<Option<(String, Vec<u8>)>, String> {
    let Some(domain) = avatar::logo_domain(domain) else { return Ok(None) };
    if avatar::is_freemail(&domain) {
        return Ok(None);
    }
    let now = mail_auth::oauth::now();
    let cached = engine.cached_favicon(&domain)?;
    if !stale(cached.as_ref(), now) {
        return Ok(cached.and_then(|c| c.image));
    }
    // Startseite: Weiterleitungen (etwa auf www.) sind erlaubt, Symbole von dort auch.
    let (page, offline) = match mail_auth::web::get_page(&format!("https://{domain}/"), PAGE_BYTES, 10, true).await {
        Ok(Some((final_url, _, body))) => (icon_links(&String::from_utf8_lossy(&body), &final_url), false),
        Ok(None) => (Vec::new(), false),
        Err(_) => (Vec::new(), true),
    };
    let mut offline = offline;
    for url in candidates(&domain, &page).iter().take(MAX_TRIES) {
        match mail_auth::web::get_small(url, MAX_BYTES, 10).await {
            Ok(Some((_, bytes))) => {
                offline = false;
                let Some(mime) = sniff(&bytes) else { continue };
                if pixels(mime, &bytes).is_some_and(|px| px >= MIN_PX) {
                    engine.put_favicon(&domain, now, Some((mime, &bytes)))?;
                    return Ok(Some((mime.to_string(), bytes)));
                }
            }
            Ok(None) => offline = false,
            Err(_) => {}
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
    fn liest_symbole_aus_der_startseite() {
        let html = r#"<html><head>
            <link rel="stylesheet" href="/a.css">
            <link rel="icon" href="/f-16.png" sizes="16x16">
            <LINK REL="shortcut icon" HREF='/f-64.png' sizes="64x64">
            <link rel="apple-touch-icon" href="https://cdn.example.com/t.png">
            <link rel="icon" type="image/svg+xml" href="logo.svg">
            <link rel="icon" href="http://example.com/unsicher.png">
            <link rel="icon" href="https://192.168.1.1/x.png">
            <link data-href="/x.png" rel="icon" href="/echt.png">
            </head><body><link rel="icon" href="/body.png"></body>"#;
        let l = icon_links(html, "https://www.example.com/start/");
        let urls: Vec<&str> = l.iter().map(|i| i.url.as_str()).collect();
        assert_eq!(urls, vec![
            "https://www.example.com/f-16.png",
            "https://www.example.com/f-64.png",
            "https://cdn.example.com/t.png",
            "https://www.example.com/start/logo.svg",
            "https://www.example.com/echt.png",
        ]);
        let c = candidates("example.com", &l);
        assert_eq!(c[0], "https://cdn.example.com/t.png");
        assert_eq!(c[1], "https://www.example.com/start/logo.svg");
        assert_eq!(c[2], "https://www.example.com/f-64.png");
        assert_eq!(c[c.len() - 2], "https://example.com/apple-touch-icon.png");
        assert_eq!(c[c.len() - 1], "https://example.com/favicon.ico");
    }

    #[test]
    fn nur_sichere_adressen() {
        let ok = |s: &str| fetchable(&url::Url::parse(s).unwrap());
        assert!(ok("https://github.com/favicon.ico"));
        assert!(!ok("http://github.com/favicon.ico"));
        assert!(!ok("https://github.com:8443/favicon.ico"));
        assert!(!ok("https://user:pw@github.com/favicon.ico"));
        assert!(!ok("https://localhost/favicon.ico"));
        assert!(!ok("https://10.0.0.1/favicon.ico"));
        assert!(!ok("https://[::1]/favicon.ico"));
        assert!(!ok("https://drucker.local/favicon.ico"));
    }

    #[test]
    fn kleine_bilder_zaehlen_nicht() {
        let png = |w: u32| {
            let img = image::RgbaImage::new(w, w);
            let mut out = Vec::new();
            img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
            out
        };
        assert_eq!(pixels("image/png", &png(16)), Some(16));
        assert_eq!(pixels("image/png", &png(180)), Some(180));
        assert_eq!(pixels("image/svg+xml", b"<svg/>"), Some(u32::MAX));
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
