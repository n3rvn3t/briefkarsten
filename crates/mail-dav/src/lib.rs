//! CalDAV (RFC 4791) und CardDAV (RFC 6352): Kalender und Adressbücher
//! finden, Einträge laden, anlegen, ändern und löschen.
//!
//! Sicherheit: Zugangsdaten gehen nur über HTTPS hinaus (unverschlüsseltes
//! HTTP nur zu diesem Rechner selbst). Weiterleitungen folgt der Client selbst
//! und schickt das Passwort nur an denselben Anbieter (gleiche Domain).
//! Änderungen tragen immer das ETag mit, damit nie eine fremde Änderung
//! überschrieben wird; ein Konflikt kommt als [`Error::Conflict`] zurück.

pub mod ics;
pub mod text;
pub mod vcard;
mod xml;

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE, ETAG, IF_MATCH, IF_NONE_MATCH, LOCATION};
use reqwest::{Method, StatusCode};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Adresse ungültig: {0}")]
    Url(String),
    #[error("Unverschlüsselte Verbindung abgelehnt. Bitte eine https-Adresse verwenden.")]
    Insecure,
    #[error("Anmeldung abgelehnt. Benutzername oder Passwort (bzw. App-Passwort) prüfen.")]
    Auth,
    #[error("Der Eintrag wurde inzwischen auf dem Server geändert.")]
    Conflict,
    #[error("Auf diesem Server wurde kein {0} gefunden.")]
    NotFound(&'static str),
    #[error("Server meldet {0}")]
    Status(u16),
    #[error("Verbindung fehlgeschlagen: {0}")]
    Http(String),
    #[error("{0}")]
    Xml(String),
    #[error("Antwort des Servers ist zu groß.")]
    TooLarge,
}

pub type R<T> = Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Calendar,
    Contacts,
}

impl Kind {
    fn well_known(self) -> &'static str {
        match self {
            Kind::Calendar => "/.well-known/caldav",
            Kind::Contacts => "/.well-known/carddav",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Kind::Calendar => "Kalender",
            Kind::Contacts => "Adressbuch",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    pub url: String,
    pub name: String,
    pub color: Option<String>,
    pub ctag: Option<String>,
    pub can_write: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub url: String,
    pub etag: String,
    pub data: String,
}

const MAX_BODY: usize = 64 * 1024 * 1024;

pub struct Client {
    http: reqwest::Client,
    auth: HeaderValue,
}

fn http() -> R<reqwest::Client> {
    use rustls_platform_verifier::BuilderVerifierExt;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .and_then(|b| b.with_platform_verifier())
        .map_err(|e| Error::Http(format!("TLS: {e}")))?
        .with_no_client_auth();
    reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("Briefkarsten/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| Error::Http(e.to_string()))
}

fn loopback(u: &Url) -> bool {
    match u.host() {
        Some(url::Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

/// Prüft eine Adresse: nur https (http nur zu diesem Rechner).
pub fn server_url(input: &str) -> R<Url> {
    let s = input.trim();
    let s = if s.contains("://") { s.to_string() } else { format!("https://{s}") };
    let u = Url::parse(&s).map_err(|e| Error::Url(e.to_string()))?;
    match u.scheme() {
        "https" => Ok(u),
        "http" if loopback(&u) => Ok(u),
        "http" => Err(Error::Insecure),
        o => Err(Error::Url(format!("Schema {o} nicht unterstützt"))),
    }
}

/// Letzte zwei Namensteile („cloud.example.de“ → „example.de“).
fn site(u: &Url) -> String {
    let h = u.host_str().unwrap_or("").to_ascii_lowercase();
    let parts: Vec<&str> = h.split('.').collect();
    parts[parts.len().saturating_sub(2)..].join(".")
}

fn ok(s: StatusCode) -> bool {
    s.is_success()
}

impl Client {
    pub fn new(user: &str, password: &str) -> R<Self> {
        use base64::Engine;
        let token = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
        let mut auth = HeaderValue::from_str(&format!("Basic {token}"))
            .map_err(|_| Error::Url("Zugangsdaten enthalten ungültige Zeichen".into()))?;
        auth.set_sensitive(true);
        Ok(Client { http: http()?, auth })
    }

    /// Eine Anfrage; folgt Weiterleitungen (höchstens fünf) mit derselben Methode.
    async fn send(&self, method: &str, url: &Url, depth: Option<&str>, body: Option<&str>, extra: HeaderMap) -> R<(StatusCode, HeaderMap, String, Url)> {
        let method = Method::from_bytes(method.as_bytes()).map_err(|e| Error::Http(e.to_string()))?;
        let origin = site(url);
        let mut url = url.clone();
        for _ in 0..6 {
            if url.scheme() != "https" && !loopback(&url) {
                return Err(Error::Insecure);
            }
            let mut req = self.http.request(method.clone(), url.clone()).headers(extra.clone());
            // Passwort nur an denselben Anbieter.
            if site(&url) == origin {
                req = req.header(AUTHORIZATION, self.auth.clone());
            }
            if let Some(d) = depth {
                req = req.header("Depth", d);
            }
            if let Some(b) = body {
                if !extra.contains_key(CONTENT_TYPE) {
                    req = req.header(CONTENT_TYPE, "application/xml; charset=utf-8");
                }
                req = req.body(b.to_string());
            }
            let mut resp = req.send().await.map_err(|e| Error::Http(e.to_string()))?;
            let status = resp.status();
            if status.is_redirection() {
                let next = resp.headers().get(LOCATION).and_then(|l| l.to_str().ok()).and_then(|l| url.join(l).ok());
                match next {
                    Some(n) => {
                        url = n;
                        continue;
                    }
                    None => return Err(Error::Status(status.as_u16())),
                }
            }
            if status == StatusCode::UNAUTHORIZED {
                return Err(Error::Auth);
            }
            if resp.content_length().is_some_and(|n| n as usize > MAX_BODY) {
                return Err(Error::TooLarge);
            }
            let headers = resp.headers().clone();
            let mut buf = Vec::new();
            while let Some(chunk) = resp.chunk().await.map_err(|e| Error::Http(e.to_string()))? {
                buf.extend_from_slice(&chunk);
                if buf.len() > MAX_BODY {
                    return Err(Error::TooLarge);
                }
            }
            return Ok((status, headers, String::from_utf8_lossy(&buf).into_owned(), url));
        }
        Err(Error::Http("zu viele Weiterleitungen".into()))
    }

    async fn propfind(&self, url: &Url, depth: &str, props: &str) -> R<(Vec<xml::Resp>, Url)> {
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav" xmlns:cs="http://calendarserver.org/ns/" xmlns:x="http://apple.com/ns/ical/"><d:prop>{props}</d:prop></d:propfind>"#
        );
        let (status, _, text, at) = self.send("PROPFIND", url, Some(depth), Some(&body), HeaderMap::new()).await?;
        if status.as_u16() != 207 {
            return Err(Error::Status(status.as_u16()));
        }
        Ok((xml::multistatus(&text).map_err(Error::Xml)?.0, at))
    }

    /// Findet alle Kalender oder Adressbücher des Kontos. `server` darf die
    /// Startseite des Anbieters, die Server-Adresse oder direkt eine Sammlung sein.
    pub async fn discover(&self, server: &str, kind: Kind) -> R<Vec<Collection>> {
        let start = server_url(server)?;
        let home_prop = match kind {
            Kind::Calendar => "c:calendar-home-set",
            Kind::Contacts => "card:addressbook-home-set",
        };
        let first = format!("<d:current-user-principal/><d:resourcetype/><{home_prop}/>");
        let mut candidates = vec![start.clone()];
        if let Ok(w) = start.join(kind.well_known()) {
            candidates.push(w);
        }
        let mut home: Option<Url> = None;
        for c in candidates {
            let (resp, at) = match self.propfind(&c, "0", &first).await {
                Ok(r) => r,
                Err(e @ (Error::Auth | Error::Insecure)) => return Err(e),
                // Nicht jede Adresse spricht WebDAV: nächste versuchen.
                Err(_) => continue,
            };
            let Some(r) = resp.first() else { continue };
            let is_coll = match kind {
                Kind::Calendar => r.types.iter().any(|t| t == "calendar"),
                Kind::Contacts => r.types.iter().any(|t| t == "addressbook"),
            };
            if is_coll {
                // Direkt eine Sammlung angegeben.
                return self.collections(&at, kind, "0").await;
            }
            let own_home = match kind {
                Kind::Calendar => r.calendar_home.clone(),
                Kind::Contacts => r.addressbook_home.clone(),
            };
            if let Some(h) = own_home.and_then(|h| at.join(&h).ok()) {
                home = Some(h);
                break;
            }
            if let Some(p) = r.principal.as_ref().and_then(|p| at.join(p).ok()) {
                let (pr, pat) = self.propfind(&p, "0", &format!("<{home_prop}/>")).await?;
                let h = pr.first().and_then(|r| match kind {
                    Kind::Calendar => r.calendar_home.clone(),
                    Kind::Contacts => r.addressbook_home.clone(),
                });
                if let Some(h) = h.and_then(|h| pat.join(&h).ok()) {
                    home = Some(h);
                    break;
                }
            }
        }
        let home = home.ok_or(Error::NotFound(kind.label()))?;
        let found = self.collections(&home, kind, "1").await?;
        if found.is_empty() {
            return Err(Error::NotFound(kind.label()));
        }
        Ok(found)
    }

    async fn collections(&self, url: &Url, kind: Kind, depth: &str) -> R<Vec<Collection>> {
        let props = "<d:resourcetype/><d:displayname/><cs:getctag/><d:sync-token/><x:calendar-color/><c:supported-calendar-component-set/><d:current-user-privilege-set/>";
        let (resp, at) = self.propfind(url, depth, props).await?;
        Ok(resp
            .into_iter()
            .filter(|r| match kind {
                Kind::Calendar => r.types.iter().any(|t| t == "calendar") && (r.comps.is_empty() || r.comps.iter().any(|c| c == "VEVENT")),
                Kind::Contacts => r.types.iter().any(|t| t == "addressbook"),
            })
            .filter_map(|r| {
                let u = at.join(&r.href).ok()?;
                let fallback = u.path_segments().and_then(|mut s| s.rfind(|x| !x.is_empty()).map(str::to_string)).unwrap_or_default();
                Some(Collection {
                    url: u.to_string(),
                    name: r.name.unwrap_or(fallback),
                    color: r.color.map(|c| c.chars().take(7).collect()),
                    ctag: r.ctag.or(r.sync_token),
                    // Ohne Rechteangabe: Schreiben erlauben, der Server lehnt sonst ab.
                    can_write: r.can_write || !r.privileges_known,
                })
            })
            .collect())
    }

    /// Aktueller Stand (ctag) einer Sammlung; ändert sich bei jeder Änderung.
    pub async fn ctag(&self, collection: &str) -> R<Option<String>> {
        let u = server_url(collection)?;
        let (resp, _) = self.propfind(&u, "0", "<cs:getctag/><d:sync-token/>").await?;
        Ok(resp.into_iter().next().and_then(|r| r.ctag.or(r.sync_token)))
    }

    /// Alle Termine bzw. Kontakte einer Sammlung.
    pub async fn items(&self, collection: &str, kind: Kind) -> R<Vec<Item>> {
        let u = server_url(collection)?;
        let body = match kind {
            Kind::Calendar => r#"<?xml version="1.0" encoding="utf-8"?><c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"/></c:comp-filter></c:filter></c:calendar-query>"#,
            Kind::Contacts => r#"<?xml version="1.0" encoding="utf-8"?><card:addressbook-query xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><d:getetag/><card:address-data/></d:prop></card:addressbook-query>"#,
        };
        let (status, _, text, at) = self.send("REPORT", &u, Some("1"), Some(body), HeaderMap::new()).await?;
        if status.as_u16() != 207 {
            return Err(Error::Status(status.as_u16()));
        }
        let (resp, _) = xml::multistatus(&text).map_err(Error::Xml)?;
        Ok(resp
            .into_iter()
            .filter_map(|r| {
                let url = at.join(&r.href).ok()?.to_string();
                Some(Item { url, etag: r.etag?, data: r.data.filter(|d| !d.trim().is_empty())? })
            })
            .collect())
    }

    /// Legt an (`etag` = None, nur wenn noch nicht vorhanden) oder ändert
    /// (nur wenn das ETag noch stimmt). Gibt das neue ETag zurück, falls der
    /// Server es mitteilt.
    pub async fn put(&self, url: &str, data: &str, etag: Option<&str>) -> R<Option<String>> {
        let u = server_url(url)?;
        let mut h = HeaderMap::new();
        match etag {
            Some(e) => h.insert(IF_MATCH, HeaderValue::from_str(e).map_err(|_| Error::Conflict)?),
            None => h.insert(IF_NONE_MATCH, HeaderValue::from_static("*")),
        };
        let ct = if data.contains("BEGIN:VCARD") { "text/vcard; charset=utf-8" } else { "text/calendar; charset=utf-8" };
        h.insert(CONTENT_TYPE, HeaderValue::from_static(ct));
        let (status, headers, _, _) = self.send("PUT", &u, None, Some(data), h).await?;
        match status {
            StatusCode::PRECONDITION_FAILED => Err(Error::Conflict),
            s if ok(s) => Ok(headers.get(ETAG).and_then(|v| v.to_str().ok()).map(str::to_string)),
            s => Err(Error::Status(s.as_u16())),
        }
    }

    /// Löscht nur, wenn das ETag noch stimmt. Schon gelöscht zählt als Erfolg.
    pub async fn delete(&self, url: &str, etag: &str) -> R<()> {
        let u = server_url(url)?;
        let mut h = HeaderMap::new();
        h.insert(IF_MATCH, HeaderValue::from_str(etag).map_err(|_| Error::Conflict)?);
        let (status, _, _, _) = self.send("DELETE", &u, None, None, h).await?;
        match status {
            StatusCode::PRECONDITION_FAILED => Err(Error::Conflict),
            StatusCode::NOT_FOUND | StatusCode::GONE => Ok(()),
            s if ok(s) => Ok(()),
            s => Err(Error::Status(s.as_u16())),
        }
    }
}
