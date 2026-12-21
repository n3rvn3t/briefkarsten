//! Online-Prüfung von Links über Google Safe Browsing v5 (`hashes.search`).
//!
//! Datenschutz: Die Adresse verlässt den Rechner nie. Aus ihr entstehen bis zu 30
//! Varianten (Host-Endungen mal Pfad-Anfänge, siehe [`expressions`]), von jeder wird der
//! SHA-256 gebildet und nur dessen erste 4 Bytes gehen an Google. Google antwortet mit
//! allen vollen Hashes bekannter Bedrohungen zu diesen Präfixen; verglichen wird lokal.
//! Antworten werden so lange zwischengespeichert, wie Google es vorgibt (`cacheDuration`).
//!
//! Regeln für Normalisierung und Varianten: <https://developers.google.com/safe-browsing/reference/URLs.and.Hashing>

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const ENDPOINT: &str = "https://safebrowsing.googleapis.com/v5/hashes:search";
/// Name des API-Schlüssels im Schlüsselbund bzw. Tresor.
pub const KEY_NAME: &str = "safebrowsing:api-key";

/// Bedrohungsarten, die Briefkarsten kennt. Andere Werte werden laut Google ignoriert.
const THREATS: &[&str] = &["MALWARE", "SOCIAL_ENGINEERING", "UNWANTED_SOFTWARE", "POTENTIALLY_HARMFUL_APPLICATION"];

/// Ergebnis für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Verdict {
    Clean,
    Threat { threats: Vec<String> },
}

// ---------------------------------------------------------------------------
// Normalisierung und Varianten
// ---------------------------------------------------------------------------

/// Wiederholt %XX auflösen, bis nichts mehr zu tun ist (Ergebnis darf ungültiges UTF-8 sein).
fn unescape_all(mut s: Vec<u8>) -> Vec<u8> {
    loop {
        let mut out = Vec::with_capacity(s.len());
        let mut i = 0;
        let mut changed = false;
        while i < s.len() {
            if s[i] == b'%' && i + 2 < s.len() {
                let hex = |b: u8| (b as char).to_digit(16);
                if let (Some(h), Some(l)) = (hex(s[i + 1]), hex(s[i + 2])) {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    changed = true;
                    continue;
                }
            }
            out.push(s[i]);
            i += 1;
        }
        s = out;
        if !changed {
            return s;
        }
    }
}

/// Zeichen ≤ 32, ≥ 127, „#“ und „%“ als %XX (Großbuchstaben) schreiben.
fn escape(s: &[u8]) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s {
        if b <= 32 || b >= 127 || b == b'#' || b == b'%' {
            out.push_str(&format!("%{b:02X}"));
        } else {
            out.push(b as char);
        }
    }
    out
}

/// „/./“ und „/../“ auflösen, mehrfache Schrägstriche zusammenfassen.
fn clean_path(p: &[u8]) -> Vec<u8> {
    let mut parts: Vec<&[u8]> = Vec::new();
    let segs: Vec<&[u8]> = p.split(|&b| b == b'/').collect();
    let trailing = p.ends_with(b"/") || matches!(segs.last(), Some(&b".") | Some(&b".."));
    for seg in segs {
        match seg {
            b"" | b"." => {}
            b".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    let mut out = Vec::from(&b"/"[..]);
    for (i, s) in parts.iter().enumerate() {
        if i > 0 {
            out.push(b'/');
        }
        out.extend_from_slice(s);
    }
    if trailing && !parts.is_empty() {
        out.push(b'/');
    }
    out
}

/// Normalisierte Adresse ohne Schema: (Host, Pfad, Abfrage). `None` bei anderen Schemata.
fn canonical(raw: &str) -> Option<(String, Vec<u8>, Option<Vec<u8>>, bool)> {
    // Tab, CR und LF entfernt der URL-Parser selbst; Fragment fällt weg.
    let url = url::Url::parse(raw.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let (host, is_ip) = match url.host()? {
        url::Host::Domain(d) => {
            // Punkte am Rand weg, mehrere Punkte zu einem.
            let d = d.trim_matches('.').to_ascii_lowercase();
            let mut h = String::with_capacity(d.len());
            for c in d.chars() {
                if !(c == '.' && h.ends_with('.')) {
                    h.push(c);
                }
            }
            if h.is_empty() {
                return None;
            }
            (h, false)
        }
        url::Host::Ipv4(a) => (a.to_string(), true),
        url::Host::Ipv6(a) => match IpAddr::V6(a).to_canonical() {
            IpAddr::V4(v4) => (v4.to_string(), true),
            IpAddr::V6(v6) => {
                // NAT64 (64:ff9b::/96) wie IPv4 behandeln.
                let s = v6.segments();
                if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
                    (Ipv4Addr::new((s[6] >> 8) as u8, s[6] as u8, (s[7] >> 8) as u8, s[7] as u8).to_string(), true)
                } else {
                    (format!("[{v6}]"), true)
                }
            }
        },
    };
    let path = clean_path(&unescape_all(url.path().as_bytes().to_vec()));
    let query = url.query().map(|q| unescape_all(q.as_bytes().to_vec()));
    Some((host, path, query, is_ip))
}

/// Host-Varianten: bis zu vier Endungen ab der registrierbaren Domain plus der volle Host.
fn host_variants(host: &str, is_ip: bool) -> Vec<String> {
    if is_ip {
        return vec![host.to_string()];
    }
    let mut out = Vec::new();
    if let Some(base) = psl::domain_str(host) {
        let labels: Vec<&str> = host.split('.').collect();
        let base_n = base.split('.').count();
        for n in base_n..labels.len() {
            if out.len() == 4 {
                break;
            }
            out.push(labels[labels.len() - n..].join("."));
        }
    }
    out.push(host.to_string());
    out.dedup();
    out
}

/// Pfad-Varianten: ganzer Pfad mit Abfrage, ohne Abfrage, dann bis zu vier Anfänge ab „/“.
fn path_variants(path: &[u8], query: Option<&[u8]>) -> Vec<String> {
    let mut out = Vec::new();
    let mut push = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    if let Some(q) = query {
        let mut full = path.to_vec();
        full.push(b'?');
        full.extend_from_slice(q);
        push(escape(&full));
    }
    push(escape(path));
    let dirs: Vec<&[u8]> = path.split(|&b| b == b'/').collect();
    // Letzter Teil ist der Dateiname (oder leer bei „/“ am Ende): kein Verzeichnis.
    let mut prefix = Vec::from(&b"/"[..]);
    let mut added = 0;
    push(escape(&prefix));
    added += 1;
    for d in dirs.iter().skip(1).take(dirs.len().saturating_sub(2)) {
        if added == 4 {
            break;
        }
        prefix.extend_from_slice(d);
        prefix.push(b'/');
        push(escape(&prefix));
        added += 1;
    }
    out
}

/// Alle Varianten einer Adresse (höchstens 30), wie Safe Browsing sie hasht.
pub fn expressions(url: &str) -> Option<Vec<String>> {
    let (host, path, query, is_ip) = canonical(url)?;
    let paths = path_variants(&path, query.as_deref());
    let mut out = Vec::new();
    for h in host_variants(&host, is_ip) {
        for p in &paths {
            out.push(format!("{h}{p}"));
        }
    }
    out.truncate(30);
    Some(out)
}

fn full_hash(expr: &str) -> [u8; 32] {
    Sha256::digest(expr.as_bytes()).into()
}

// ---------------------------------------------------------------------------
// Abfrage und Zwischenspeicher
// ---------------------------------------------------------------------------

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SearchResponse {
    #[serde(default)]
    full_hashes: Vec<FullHash>,
    cache_duration: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FullHash {
    full_hash: String,
    #[serde(default)]
    full_hash_details: Vec<Detail>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Detail {
    threat_type: String,
    #[serde(default)]
    attributes: Vec<String>,
}

/// Bekannte Bedrohungen je Präfix, bis zum Ablauf der von Google genannten Dauer.
type Cache = HashMap<[u8; 4], (Instant, Vec<([u8; 32], Vec<String>)>)>;
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// Wandelt eine Antwort in Einträge je Präfix um. Details mit Attributen (CANARY, FRAME_ONLY,
/// unbekannt) und unbekannte Bedrohungsarten gelten laut Google nicht als Warnung.
fn parse_response(resp: SearchResponse) -> (Duration, HashMap<[u8; 4], Vec<([u8; 32], Vec<String>)>>) {
    let secs = resp
        .cache_duration
        .as_deref()
        .and_then(|d| d.trim_end_matches('s').parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s >= 0.0)
        .unwrap_or(300.0)
        .min(24.0 * 3600.0);
    let mut map: HashMap<[u8; 4], Vec<([u8; 32], Vec<String>)>> = HashMap::new();
    for fh in resp.full_hashes {
        let Ok(bytes) = B64.decode(fh.full_hash.as_bytes()) else { continue };
        let Ok(hash) = <[u8; 32]>::try_from(bytes.as_slice()) else { continue };
        let threats: Vec<String> = fh
            .full_hash_details
            .into_iter()
            .filter(|d| d.attributes.is_empty() && THREATS.contains(&d.threat_type.as_str()))
            .map(|d| d.threat_type)
            .collect();
        if !threats.is_empty() {
            let prefix: [u8; 4] = hash[..4].try_into().unwrap();
            map.entry(prefix).or_default().push((hash, threats));
        }
    }
    (Duration::from_secs_f64(secs), map)
}

/// Vergleicht die vollen Hashes der Adresse mit den bekannten Einträgen.
fn match_hashes(hashes: &[[u8; 32]], known: &[([u8; 32], Vec<String>)]) -> Verdict {
    let mut threats: Vec<String> = Vec::new();
    for (h, t) in known {
        if hashes.contains(h) {
            for x in t {
                if !threats.contains(x) {
                    threats.push(x.clone());
                }
            }
        }
    }
    if threats.is_empty() {
        Verdict::Clean
    } else {
        Verdict::Threat { threats }
    }
}

/// Adresse der Abfrage. `alt=json`: Ohne antwortet v5 im Binärformat Protobuf.
fn search_url(key: &str, prefixes: &[[u8; 4]]) -> Result<url::Url, String> {
    let mut params: Vec<(&str, String)> = vec![("key", key.to_string())];
    for p in prefixes {
        params.push(("hashPrefixes", B64.encode(p)));
    }
    params.push(("alt", "json".into()));
    url::Url::parse_with_params(ENDPOINT, &params).map_err(|e| e.to_string())
}

async fn search(key: &str, prefixes: &[[u8; 4]]) -> Result<SearchResponse, String> {
    let url = search_url(key, prefixes)?;
    let client = crate::oauth::http().map_err(|e| e.to_string())?;
    let resp = client
        .get(url)
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .map_err(|_| "Keine Verbindung zu Google Safe Browsing".to_string())?;
    let status = resp.status().as_u16();
    match status {
        // Fehlertexte ohne Adresse: Sie enthält den API-Schlüssel.
        200 => resp.json::<SearchResponse>().await.map_err(|e| format!("Unerwartete Antwort von Google: {}", e.without_url())),
        400 => Err("Der API-Schlüssel ist ungültig".into()),
        403 => Err("Google lehnt den Schlüssel ab. Ist die „Safe Browsing API“ im Google-Cloud-Projekt aktiviert?".into()),
        429 => Err("Das Abfragekontingent für diesen Schlüssel ist erschöpft".into()),
        s => Err(format!("Google Safe Browsing antwortet mit Status {s}")),
    }
}

/// Prüft eine Adresse. Nicht prüfbare Adressen (kein http/https) gelten als unauffällig.
pub async fn check(key: &str, url: &str) -> Result<Verdict, String> {
    let Some(exprs) = expressions(url) else { return Ok(Verdict::Clean) };
    let hashes: Vec<[u8; 32]> = exprs.iter().map(|e| full_hash(e)).collect();
    let mut prefixes: Vec<[u8; 4]> = hashes.iter().map(|h| h[..4].try_into().unwrap()).collect();
    prefixes.sort();
    prefixes.dedup();

    let now = Instant::now();
    let mut known: Vec<([u8; 32], Vec<String>)> = Vec::new();
    let mut missing: Vec<[u8; 4]> = Vec::new();
    {
        let mut guard = CACHE.lock().unwrap();
        let cache = guard.get_or_insert_with(HashMap::new);
        cache.retain(|_, (until, _)| *until > now);
        for p in &prefixes {
            match cache.get(p) {
                Some((_, entries)) => known.extend(entries.iter().cloned()),
                None => missing.push(*p),
            }
        }
    }
    if !missing.is_empty() {
        let (ttl, found) = parse_response(search(key, &missing).await?);
        let until = Instant::now() + ttl;
        let mut guard = CACHE.lock().unwrap();
        let cache = guard.get_or_insert_with(HashMap::new);
        for p in missing {
            let entries = found.get(&p).cloned().unwrap_or_default();
            known.extend(entries.iter().cloned());
            cache.insert(p, (until, entries));
        }
    }
    Ok(match_hashes(&hashes, &known))
}

/// Probeabfrage mit einem Schlüssel (Googles Testseite für Phishing), ohne Zwischenspeicher.
pub async fn test_key(key: &str) -> Result<(), String> {
    let exprs = expressions("https://testsafebrowsing.appspot.com/s/phishing.html").unwrap_or_default();
    let prefixes: Vec<[u8; 4]> = exprs.iter().map(|e| full_hash(e)[..4].try_into().unwrap()).collect();
    search(key, &prefixes).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ex(u: &str) -> Vec<String> {
        let mut v = expressions(u).unwrap();
        v.sort();
        v
    }

    fn sorted(v: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
        v.sort();
        v
    }

    #[test]
    fn beispiele_aus_der_doku() {
        assert_eq!(
            ex("http://a.b.com/1/2.html?param=1"),
            sorted(&[
                "a.b.com/1/2.html?param=1", "a.b.com/1/2.html", "a.b.com/", "a.b.com/1/",
                "b.com/1/2.html?param=1", "b.com/1/2.html", "b.com/", "b.com/1/",
            ])
        );
        assert_eq!(
            ex("http://a.b.c.d.e.f.com/1.html"),
            sorted(&[
                "a.b.c.d.e.f.com/1.html", "a.b.c.d.e.f.com/", "c.d.e.f.com/1.html", "c.d.e.f.com/",
                "d.e.f.com/1.html", "d.e.f.com/", "e.f.com/1.html", "e.f.com/", "f.com/1.html", "f.com/",
            ])
        );
        assert_eq!(ex("http://1.2.3.4/1/"), sorted(&["1.2.3.4/1/", "1.2.3.4/"]));
        assert_eq!(ex("http://example.co.uk/1"), sorted(&["example.co.uk/1", "example.co.uk/"]));
    }

    #[test]
    fn normalisierung() {
        // Fragment weg, Großbuchstaben im Host klein, Punkte am Rand und doppelt weg.
        assert!(ex("http://WWW.Google.com./a#frag").contains(&"www.google.com/a".to_string()));
        assert!(ex("http://www..google...com/").contains(&"www.google.com/".to_string()));
        // Mehrfach kodierte Zeichen werden aufgelöst und neu kodiert.
        assert!(ex("http://host.com/%25%32%35").contains(&"host.com/%25".to_string()));
        assert!(ex("http://host.com/%41%42").contains(&"host.com/AB".to_string()));
        // Punktsegmente und doppelte Schrägstriche.
        assert!(ex("http://www.google.com/blah/..").contains(&"www.google.com/".to_string()));
        assert!(ex("http://www.google.com/foo//bar").contains(&"www.google.com/foo/bar".to_string()));
        assert!(ex("http://www.google.com/q?r?s").contains(&"www.google.com/q?r?s".to_string()));
        // IPv4 in Kurz- und Hexform.
        assert!(ex("http://3279880203/blah").contains(&"195.127.0.11/blah".to_string()));
        assert!(ex("http://0x7f.1/").contains(&"127.0.0.1/".to_string()));
        // Leerzeichen im Pfad werden kodiert, Port und Schema fallen weg.
        assert!(ex("https://a.com:8443/a b").contains(&"a.com/a%20b".to_string()));
        assert_eq!(expressions("mailto:a@b.de"), None);
    }

    #[test]
    fn hoechstens_dreissig() {
        let v = expressions("http://a.b.c.d.e.f.g.com/1/2/3/4/5/6/7.html?x=1").unwrap();
        assert!(v.len() <= 30);
        assert_eq!(v.len(), 30);
    }

    #[test]
    fn antwort_auswerten() {
        let hash = full_hash("evil.example/");
        let other = full_hash("canary.example/");
        let json = serde_json::json!({
            "fullHashes": [
                { "fullHash": B64.encode(hash), "fullHashDetails": [ { "threatType": "SOCIAL_ENGINEERING" }, { "threatType": "SOMETHING_NEW" } ] },
                { "fullHash": B64.encode(other), "fullHashDetails": [ { "threatType": "MALWARE", "attributes": ["CANARY"] } ] }
            ],
            "cacheDuration": "300.5s"
        });
        let (ttl, map) = parse_response(serde_json::from_value(json).unwrap());
        assert_eq!(ttl, Duration::from_secs_f64(300.5));
        let known: Vec<_> = map.values().flatten().cloned().collect();
        assert_eq!(match_hashes(&[hash], &known), Verdict::Threat { threats: vec!["SOCIAL_ENGINEERING".into()] });
        // CANARY zählt nicht als Warnung.
        assert_eq!(match_hashes(&[other], &known), Verdict::Clean);
        // Nur gleiches Präfix reicht nicht: voller Hash muss passen.
        let mut near = hash;
        near[31] ^= 1;
        assert_eq!(match_hashes(&[near], &known), Verdict::Clean);
    }

    #[test]
    fn leere_antwort_hoechstens_ein_tag() {
        let (ttl, map) = parse_response(serde_json::from_value(serde_json::json!({ "cacheDuration": "999999s" })).unwrap());
        assert!(map.is_empty());
        assert_eq!(ttl, Duration::from_secs(24 * 3600));
    }

    #[test]
    fn abfrage_verlangt_json() {
        let u = search_url("SCHLUESSEL", &[[1, 2, 3, 4]]).unwrap();
        let q: Vec<(String, String)> = u.query_pairs().into_owned().collect();
        assert!(q.contains(&("alt".into(), "json".into())));
        assert!(q.contains(&("hashPrefixes".into(), B64.encode([1u8, 2, 3, 4]))));
        assert!(u.as_str().starts_with(ENDPOINT));
    }

    #[test]
    fn ergebnis_fuer_die_oberflaeche() {
        assert_eq!(serde_json::to_value(Verdict::Clean).unwrap(), serde_json::json!({ "state": "clean" }));
        assert_eq!(
            serde_json::to_value(Verdict::Threat { threats: vec!["MALWARE".into()] }).unwrap(),
            serde_json::json!({ "state": "threat", "threats": ["MALWARE"] })
        );
    }
}
