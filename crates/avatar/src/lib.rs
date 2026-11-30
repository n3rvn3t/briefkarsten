//! Absender-Avatare.
//!
//! Für Firmen-Domains wird das Favicon (bzw. später das BIMI-Logo) der Domain
//! gezeigt, für Freemailer und als Fallback Initialen auf einer Farbe, die aus
//! der Adresse abgeleitet und damit für denselben Absender immer gleich ist.

use serde::Serialize;

/// Domains, bei denen ein Favicon nichts über den Absender aussagt.
const FREEMAIL: &[&str] = &[
    "gmail.com", "googlemail.com", "outlook.com", "outlook.de", "hotmail.com", "hotmail.de",
    "live.com", "live.de", "msn.com", "yahoo.com", "yahoo.de", "icloud.com", "me.com", "mac.com",
    "aol.com", "aol.de", "gmx.de", "gmx.net", "gmx.at", "gmx.ch", "web.de", "t-online.de",
    "freenet.de", "posteo.de", "mailbox.org", "proton.me", "protonmail.com", "gmx.com", "mail.de",
    "yandex.com", "mail.ru", "zoho.com", "tutanota.com", "tuta.io",
];

/// Ruhige Farbpalette, gut lesbar mit weißer Schrift.
const PALETTE: &[&str] = &[
    "#0f6cbd", "#c239b3", "#038387", "#8764b8", "#ca5010", "#498205",
    "#4f6bed", "#986f0b", "#b4009e", "#00727a", "#a4262c", "#5c2e91",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Avatar {
    /// Favicon der Domain; `candidates` werden nacheinander probiert.
    Favicon { domain: String, candidates: Vec<String>, fallback: Initials },
    Initials(Initials),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Initials {
    pub text: String,
    pub color: String,
}

pub fn is_freemail(domain: &str) -> bool {
    FREEMAIL.contains(&domain)
}

/// Bis zu zwei Initialen aus dem Anzeigenamen, sonst aus dem Local-Part der Adresse.
pub fn initials(name: Option<&str>, email: &str) -> String {
    let source = name.map(str::trim).filter(|n| !n.is_empty() && !n.contains('@'));
    let words: Vec<&str> = match source {
        Some(n) => n.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect(),
        None => email.split('@').next().unwrap_or("").split(['.', '_', '-']).filter(|w| !w.is_empty()).collect(),
    };
    let first = |w: &str| w.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string());
    let mut out = String::new();
    if let Some(w) = words.first() {
        out.extend(first(w));
    }
    if words.len() > 1 {
        out.extend(first(words[words.len() - 1]));
    }
    if out.is_empty() { "?".into() } else { out }
}

/// Stabile Farbe je Adresse (FNV-1a-Hash, unabhängig von Groß-/Kleinschreibung).
pub fn color_for(email: &str) -> &'static str {
    let mut h: u32 = 0x811c9dc5;
    for b in email.to_ascii_lowercase().bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    PALETTE[(h as usize) % PALETTE.len()]
}

/// Registrierbare Domain grob bestimmen: `news.shop.example.de` → `example.de`.
/// Reicht für Favicons; eine vollständige Public-Suffix-Liste folgt später.
pub fn base_domain(domain: &str) -> String {
    let parts: Vec<&str> = domain.split('.').filter(|p| !p.is_empty()).collect();
    let two_level = ["co.uk", "com.au", "co.at", "or.at", "co.jp", "com.br"];
    let keep = if parts.len() >= 3 && two_level.contains(&parts[parts.len() - 2..].join(".").as_str()) { 3 } else { 2 };
    parts[parts.len().saturating_sub(keep)..].join(".")
}

pub fn avatar_for(name: Option<&str>, email: &str) -> Avatar {
    let fallback = Initials { text: initials(name, email), color: color_for(email).to_string() };
    let domain = match email.rsplit_once('@') {
        Some((_, d)) if !d.is_empty() => d.trim().to_ascii_lowercase(),
        _ => return Avatar::Initials(fallback),
    };
    if is_freemail(&domain) {
        return Avatar::Initials(fallback);
    }
    let base = base_domain(&domain);
    let mut candidates = vec![format!("https://{domain}/favicon.ico")];
    if base != domain {
        candidates.push(format!("https://{base}/favicon.ico"));
    }
    Avatar::Favicon { domain: base, candidates, fallback }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_from_name_and_email() {
        assert_eq!(initials(Some("Anna Müller"), "x@y.de"), "AM");
        assert_eq!(initials(Some("Müller, Anna"), "x@y.de"), "MA");
        assert_eq!(initials(None, "max.mustermann@firma.de"), "MM");
        assert_eq!(initials(Some(""), "info@firma.de"), "I");
        assert_eq!(initials(None, "@x"), "?");
    }

    #[test]
    fn color_is_stable() {
        assert_eq!(color_for("A@B.de"), color_for("a@b.de"));
    }

    #[test]
    fn freemail_gets_initials() {
        assert!(matches!(avatar_for(Some("Tom"), "tom@gmail.com"), Avatar::Initials(_)));
    }

    #[test]
    fn company_gets_favicon_with_base_domain() {
        match avatar_for(None, "newsletter@news.github.com") {
            Avatar::Favicon { domain, candidates, .. } => {
                assert_eq!(domain, "github.com");
                assert_eq!(candidates, vec![
                    "https://news.github.com/favicon.ico".to_string(),
                    "https://github.com/favicon.ico".to_string(),
                ]);
            }
            other => panic!("unerwartet: {other:?}"),
        }
        assert_eq!(base_domain("shop.example.co.uk"), "example.co.uk");
    }
}
