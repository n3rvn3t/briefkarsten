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
    /// Logo der Domain. Welche Adressen dafür abgefragt werden, entscheidet allein das
    /// Backend (`favicons.rs`), und zwar nur auf der registrierbaren Hauptdomain.
    Favicon { domain: String, fallback: Initials },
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

/// Domain, deren Logo abgefragt werden darf: die registrierbare Hauptdomain laut
/// Public Suffix List (`news.shop.example.co.uk` → `example.co.uk`).
///
/// `None`, wenn kein Logo geholt werden soll:
/// - Die Endung steht nicht in der Liste (etwa interne Namen wie `firma.intern`).
/// - Die Domain liegt unter einer Plattform, auf der jeder eigene Subdomains anlegen
///   kann (privater Teil der Liste, etwa `github.io`, `netlify.app`). Dort könnte ein
///   Absender je Empfänger eine eigene Subdomain nutzen und am Abruf des Logos sehen,
///   wer die Mail wann geöffnet hat.
pub fn logo_domain(domain: &str) -> Option<String> {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if domain.is_empty() || domain.parse::<std::net::IpAddr>().is_ok() {
        return None;
    }
    let suffix = psl::suffix(domain.as_bytes())?;
    if suffix.typ() != Some(psl::Type::Icann) {
        return None;
    }
    let base = psl::domain_str(&domain)?;
    Some(base.to_string())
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
    match logo_domain(&domain) {
        Some(base) if !is_freemail(&base) => Avatar::Favicon { domain: base, fallback },
        _ => Avatar::Initials(fallback),
    }
}

/// Nur Initialen, etwa wenn der Absender nicht per DMARC bestätigt ist.
pub fn initials_only(avatar: Avatar) -> Avatar {
    match avatar {
        Avatar::Favicon { fallback, .. } => Avatar::Initials(fallback),
        a => a,
    }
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
    fn company_gets_favicon_of_main_domain() {
        match avatar_for(None, "newsletter@news.github.com") {
            Avatar::Favicon { domain, .. } => assert_eq!(domain, "github.com"),
            other => panic!("unerwartet: {other:?}"),
        }
        assert_eq!(logo_domain("shop.example.co.uk").as_deref(), Some("example.co.uk"));
        assert_eq!(logo_domain("a.b.c.example.de").as_deref(), Some("example.de"));
        assert_eq!(logo_domain("Mail.Example.COM.").as_deref(), Some("example.com"));
    }

    #[test]
    fn keine_logos_von_plattformen_und_unbekannten_endungen() {
        // Jeder kann sich hier Subdomains anlegen: kein Abruf.
        assert_eq!(logo_domain("tracker123.github.io"), None);
        assert_eq!(logo_domain("x.netlify.app"), None);
        assert_eq!(logo_domain("github.io"), None);
        assert_eq!(logo_domain("server.firma.intern"), None);
        assert_eq!(logo_domain("192.168.1.1"), None);
        assert_eq!(logo_domain("co.uk"), None);
        assert!(matches!(avatar_for(None, "a@user42.github.io"), Avatar::Initials(_)));
        // Freemail auch über Subdomain nicht.
        assert!(matches!(avatar_for(None, "a@mx.gmail.com"), Avatar::Initials(_)));
    }

    #[test]
    fn nur_initialen() {
        assert!(matches!(initials_only(avatar_for(None, "a@github.com")), Avatar::Initials(_)));
    }
}
