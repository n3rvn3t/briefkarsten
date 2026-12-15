//! Phishing-Hinweise: Passt der Anzeigename zur Absender-Domain, und hat der
//! eigene Mailserver die Absenderprüfung (SPF, DKIM, DMARC) bestanden?
//!
//! Bewusst zurückhaltend: Gewarnt wird nur bei klaren Anzeichen, etwa wenn sich
//! ein bekannter Absender („DHL“, „PayPal“, „Sparkasse“) als Name ausgibt, die
//! Adresse aber nicht von dessen Domain kommt, oder wenn DMARC fehlschlägt.

/// Bekannte, oft gefälschte Absender: Suchwort im Anzeigenamen und echte Domains.
const BRANDS: &[(&str, &[&str])] = &[
    ("dhl", &["dhl.de", "dhl.com", "deutschepost.de", "dpdhl.com"]),
    ("deutsche post", &["deutschepost.de", "dhl.de", "dpdhl.com"]),
    ("paypal", &["paypal.de", "paypal.com"]),
    ("amazon", &["amazon.de", "amazon.com", "amazon.co.uk", "amazonaws.com", "amazonses.com"]),
    ("sparkasse", &["sparkasse.de", "s-internetservice.de", "sparkassen-direkt.de", "dsgv.de"]),
    ("volksbank", &["vr.de", "volksbank.de", "atruvia.de", "bvr.de"]),
    ("commerzbank", &["commerzbank.de", "commerzbank.com"]),
    ("deutsche bank", &["db.com", "deutsche-bank.de"]),
    ("postbank", &["postbank.de"]),
    ("ing", &["ing.de", "ing.com"]),
    ("dkb", &["dkb.de"]),
    ("comdirect", &["comdirect.de"]),
    ("n26", &["n26.com"]),
    ("apple", &["apple.com", "icloud.com", "email.apple.com"]),
    ("microsoft", &[
        "microsoft.com", "office.com", "office365.com", "outlook.com", "live.com", "hotmail.com", "microsoftonline.com",
        "microsoft365.com", "sharepoint.com", "skype.com", "xbox.com", "bing.com", "azure.com", "microsoftstoreemail.com",
        "microsoftsupport.com", "windows.com",
    ]),
    ("google", &["google.com", "gmail.com", "googlemail.com", "youtube.com", "accounts.google.com"]),
    ("netflix", &["netflix.com"]),
    ("telekom", &["telekom.de", "t-online.de", "telekom.com"]),
    ("vodafone", &["vodafone.de", "vodafone.com"]),
    ("o2", &["o2online.de", "telefonica.de"]),
    ("1&1", &["1und1.de", "ionos.de"]),
    ("gmx", &["gmx.de", "gmx.net"]),
    ("web.de", &["web.de"]),
    ("ebay", &["ebay.de", "ebay.com"]),
    ("dpd", &["dpd.de", "dpd.com"]),
    ("hermes", &["myhermes.de", "hermesworld.com", "hermes-europe.eu"]),
    ("ups", &["ups.com"]),
    ("fedex", &["fedex.com"]),
    ("zoll", &["zoll.de"]),
    ("elster", &["elster.de"]),
];

/// Basis-Domain (letzte zwei Teile, bei „co.uk“ u. ä. drei).
pub fn base_domain(host: &str) -> String {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let parts: Vec<&str> = host.split('.').filter(|p| !p.is_empty()).collect();
    let n = parts.len();
    if n <= 2 {
        return parts.join(".");
    }
    let two = format!("{}.{}", parts[n - 2], parts[n - 1]);
    let take = if matches!(two.as_str(), "co.uk" | "com.au" | "co.at" | "or.at" | "gv.at" | "com.br" | "co.jp") { 3 } else { 2 };
    parts[n - take..].join(".")
}

fn domain_of(email: &str) -> String {
    email.rsplit_once('@').map(|(_, d)| d.trim().trim_end_matches('>').to_ascii_lowercase()).unwrap_or_default()
}

/// Steht `word` als eigenes Wort im Namen („DHL Paket“, nicht „Mandhla“)?
fn has_word(name: &str, word: &str) -> bool {
    let name = name.to_lowercase();
    let mut from = 0;
    while let Some(i) = name[from..].find(word) {
        let start = from + i;
        let end = start + word.len();
        let before = name[..start].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = name[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return true;
        }
        from = end;
    }
    false
}

/// Marken mit eigener Top-Level-Domain: Diese Endungen vergibt nur die Marke selbst
/// (etwa „teams.mail.microsoft“, „news.dhl“, „mail.google“).
const BRAND_TLDS: &[&str] = &["microsoft", "google", "amazon", "apple", "dhl", "ups", "fedex", "ebay", "netflix", "comcast", "bing", "office", "xbox", "skype", "youtube", "gmail", "teams", "outlook"];

fn official(host: &str, word: &str, domains: &[&str]) -> bool {
    let host = host.to_ascii_lowercase();
    if domains.iter().any(|d| host == *d || host.ends_with(&format!(".{d}"))) {
        return true;
    }
    let brand: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
    let tld = host.rsplit('.').next().unwrap_or_default();
    // Eigene Top-Level-Domain der Marke („.microsoft“): nur für die Marke selbst vergeben.
    if BRAND_TLDS.contains(&tld) && (tld == brand || domains.iter().any(|d| d.split('.').next() == Some(tld))) {
        return true;
    }
    // Länderdomain mit genau dem Markennamen („amazon.at“, „paypal.ch“, „google.fr“);
    // kurze Namen wie „ing“ oder „ups“ sind zu allgemein dafür.
    let base = base_domain(&host);
    let (label, rest) = base.split_once('.').unwrap_or_default();
    // Nur verbreitete Länderendungen, deren Markendomains die Marken selbst halten.
    let country = matches!(
        rest,
        "de" | "at" | "ch" | "fr" | "it" | "es" | "nl" | "be" | "lu" | "pl" | "se" | "dk" | "no" | "fi" | "ie" | "pt" | "cz" | "co.uk" | "ca" | "com.au" | "co.jp" | "com.br"
    );
    brand.len() >= 5 && country && label == brand && domains.iter().any(|d| d.split('.').next() == Some(label))
}

/// Genossenschaftsbanken und Sparkassen haben Hunderte regionale Domains
/// („vbkraichgau.de“, „volksbank-mittelhessen.de“, „ksk-reutlingen.de“). Für diese
/// Marken zählt eine deutsche oder österreichische Domain, deren Name mit einem der
/// üblichen Kürzel beginnt, als echt. Fällt die Absenderprüfung durch, warnt
/// [`auth_failure`] trotzdem.
const REGIONAL: &[(&str, &[&str])] = &[
    ("volksbank", &["volksbank", "vb", "vr", "voba", "vrbank", "raiba", "raiffeisen", "rvb", "bbbank"]),
    ("raiffeisenbank", &["raiffeisen", "raiba", "vr", "vb", "rvb"]),
    ("raiffeisen", &["raiffeisen", "raiba", "vr", "vb", "rvb"]),
    ("sparkasse", &["sparkasse", "spk", "ksk", "kreissparkasse", "stadtsparkasse", "kskwn", "sskm", "ssk", "haspa", "naspa", "taunussparkasse", "foerde-sparkasse"]),
];

fn regional(host: &str, word: &str) -> bool {
    let Some((_, prefixes)) = REGIONAL.iter().find(|(w, _)| *w == word) else { return false };
    let base = base_domain(host);
    let Some((label, tld)) = base.rsplit_once('.') else { return false };
    matches!(tld, "de" | "at") && prefixes.iter().any(|p| label.starts_with(p))
}

/// Grund, wenn der Anzeigename einen anderen Absender vorgibt, als die Adresse zeigt.
pub fn name_mismatch(name: Option<&str>, email: &str) -> Option<String> {
    let name = name?.trim();
    let domain = domain_of(email);
    if name.is_empty() || domain.is_empty() {
        return None;
    }
    // Eine Adresse oder Domain im Namen, die nicht zur echten passt („service@paypal.de“).
    for token in name.split(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '(' | ')' | '"' | '\'' | ',' | ';')) {
        let host = token.rsplit_once('@').map(|(_, d)| d).unwrap_or(token).trim_matches(|c: char| !c.is_alphanumeric());
        let looks_like_domain = host.contains('.') && host.rsplit('.').next().is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()));
        if looks_like_domain && base_domain(host) != base_domain(&domain) {
            return Some(format!("Der Name „{name}“ nennt {host}, die Mail kommt aber von {domain}."));
        }
    }
    for (word, domains) in BRANDS {
        if has_word(name, word) && !official(&domain, word, domains) && !regional(&domain, word) {
            return Some(format!("Der Name „{name}“ passt nicht zur Absenderadresse {domain}."));
        }
    }
    None
}

/// Ergebnis einer Prüfung aus „Authentication-Results“ (`pass`, `fail`, `none` …).
fn result_of(header: &str, method: &str) -> Option<String> {
    let lower = header.to_ascii_lowercase();
    let key = format!("{method}=");
    let mut from = 0;
    while let Some(i) = lower[from..].find(&key) {
        let start = from + i;
        let ok_before = lower[..start].chars().next_back().is_none_or(|c| c == ';' || c.is_whitespace());
        if ok_before {
            let rest = &lower[start + key.len()..];
            let value: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if !value.is_empty() {
                return Some(value);
            }
        }
        from = start + key.len();
    }
    None
}

fn german(v: Option<&str>) -> &'static str {
    match v {
        Some("pass") => "bestanden",
        Some("fail") | Some("hardfail") => "fehlgeschlagen",
        Some("softfail") => "zweifelhaft",
        Some("none") | None => "fehlt",
        Some("neutral") => "neutral",
        Some("temperror") | Some("permerror") => "Fehler",
        Some(_) => "unklar",
    }
}

/// Grund, wenn der eigene Mailserver die Absenderprüfung als fehlgeschlagen meldet.
/// Ausgewertet wird nur der oberste Kopf (den setzt der eigene Server; tiefere kann der Absender fälschen).
pub fn auth_failure(results: &[String]) -> Option<String> {
    let top = results.first()?;
    let spf = result_of(top, "spf");
    let dkim = result_of(top, "dkim");
    let dmarc = result_of(top, "dmarc");
    let failed = |v: &Option<String>| matches!(v.as_deref(), Some("fail") | Some("hardfail"));
    let warn = failed(&dmarc) || (failed(&spf) && dkim.as_deref() != Some("pass"));
    warn.then(|| {
        format!(
            "Die Absenderprüfung ist fehlgeschlagen (SPF: {}, DKIM: {}, DMARC: {}).",
            german(spf.as_deref()),
            german(dkim.as_deref()),
            german(dmarc.as_deref())
        )
    })
}

/// Hat der eigene Mailserver den Absender per DMARC bestätigt? Nur dann darf die Liste
/// das Logo der Absender-Domain zeigen, sonst trüge eine gefälschte Mail das echte Logo.
/// Gilt nur der oberste Kopf; nennt er `header.from`, muss das zur Absenderadresse passen.
pub fn sender_verified(results: &[String], from_email: &str) -> bool {
    let Some(top) = results.first() else { return false };
    if result_of(top, "dmarc").as_deref() != Some("pass") {
        return false;
    }
    let domain = from_email.rsplit_once('@').map(|(_, d)| d.trim().to_ascii_lowercase()).unwrap_or_default();
    let lower = top.to_ascii_lowercase();
    // Der Wert hinter dem dmarc=pass gehörenden header.from (bis zum nächsten Trenner).
    let after = &lower[lower.find("dmarc=pass").unwrap_or(0)..];
    let section = after.split(';').next().unwrap_or("");
    match section.find("header.from=") {
        Some(i) => {
            let v: String = section[i + 12..].chars().take_while(|c| !c.is_whitespace() && *c != ';' && *c != ')').collect();
            !domain.is_empty() && v.trim_matches('"') == domain
        }
        None => !domain.is_empty(),
    }
}

/// Typische Wörter aus Spam-Mails (Glücksspiel, Gewinne, schnelles Geld, Potenzmittel).
const SPAM_WORDS: &[&str] = &[
    "casino", "bonus", "jackpot", "free spins", "freispiele", "deposit", "einzahlung", "slots", "bet", "wette", "poker",
    "lottery", "lotto", "gewinner", "winner", "you won", "sie haben gewonnen", "du hast gewonnen", "prize", "preisgeld",
    "viagra", "cialis", "crypto", "bitcoin", "krypto", "investment opportunity", "geld verdienen", "make money",
    "claim your", "100% free", "risk-free", "risikofrei", "act now", "limited time offer",
];

/// Gründe für einen Spam-Verdacht, nach Punkten: erst ab drei Punkten gibt es einen Hinweis,
/// damit echte Newsletter (oft über Versanddienstleister mit fremder Domain) ruhig bleiben.
/// - Spam-Wörter in Betreff oder Anzeigename: zwei Punkte, ab zwei verschiedenen drei.
/// - Anzeigename ohne jeden Bezug zur Adresse („Your Bonus“ von ryan.thomas@quartz…): ein Punkt.
/// - Der eigene Server meldet weder DKIM noch DMARC als bestanden: ein Punkt.
pub fn spam_reasons(name: Option<&str>, email: &str, subject: &str, auth_results: &[String]) -> Vec<String> {
    let mut points = 0;
    let mut why = Vec::new();
    let text = format!("{} {}", subject, name.unwrap_or_default()).to_lowercase();
    let hits: Vec<&str> = SPAM_WORDS.iter().copied().filter(|w| has_word(&text, w)).collect();
    if !hits.is_empty() {
        points += if hits.len() >= 2 { 3 } else { 2 };
        why.push(format!("Typische Spam-Wörter: {}.", hits.iter().map(|w| format!("„{w}“")).collect::<Vec<_>>().join(", ")));
    }
    if let Some(name) = name.map(str::trim).filter(|n| !n.is_empty() && !n.contains('@')) {
        let addr = email.to_lowercase();
        let tokens: Vec<String> = name
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.chars().count() >= 3)
            .map(String::from)
            .collect();
        // Kurze Namen und Abkürzungen („EMP“, „DB“) lassen sich nicht sinnvoll vergleichen.
        let comparable = tokens.iter().any(|t| t.chars().count() >= 4);
        if comparable && !tokens.iter().any(|t| addr.contains(t.as_str())) {
            points += 1;
            why.push(format!("Der Name „{name}“ hat nichts mit der Adresse {email} zu tun."));
        }
    }
    if let Some(top) = auth_results.first() {
        let ok = |m: &str| result_of(top, m).as_deref() == Some("pass");
        if !ok("dkim") && !ok("dmarc") {
            points += 1;
            why.push("Der eigene Mailserver konnte den Absender nicht bestätigen (weder DKIM noch DMARC bestanden).".into());
        }
    }
    if points >= 3 { why } else { Vec::new() }
}

/// Alle Gründe für einen Phishing-Hinweis; leer = unauffällig.
pub fn reasons(name: Option<&str>, email: &str, auth_results: &[String]) -> Vec<String> {
    name_mismatch(name, email).into_iter().chain(auth_failure(auth_results)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dmarc_bestaetigt_den_absender() {
        let ok = vec!["mx.example; spf=pass; dkim=pass header.d=dhl.de; dmarc=pass header.from=dhl.de".to_string()];
        assert!(sender_verified(&ok, "news@dhl.de"));
        assert!(!sender_verified(&ok, "news@dhl-paket.info"));
        assert!(sender_verified(&["mx; dmarc=pass".to_string()], "a@firma.de"));
        assert!(!sender_verified(&["mx; spf=pass; dkim=pass; dmarc=none".to_string()], "a@firma.de"));
        assert!(!sender_verified(&["mx; dmarc=fail header.from=firma.de".to_string()], "a@firma.de"));
        assert!(!sender_verified(&[], "a@firma.de"));
        // Nur der oberste Kopf zählt (tiefere kann der Absender selbst mitschicken).
        assert!(!sender_verified(&["mx; dmarc=none".to_string(), "x; dmarc=pass".to_string()], "a@firma.de"));
    }

    #[test]
    fn marke_von_fremder_domain() {
        assert!(name_mismatch(Some("DHL Paket"), "versand@dhl-paket-zustellung.info").is_some());
        assert!(name_mismatch(Some("PayPal Service"), "noreply@secure-pay.xyz").is_some());
        assert!(name_mismatch(Some("Sparkasse"), "info@sparkasse-online-sicherheit.com").is_some());
    }

    #[test]
    fn echte_absender_sind_unauffaellig() {
        assert!(name_mismatch(Some("DHL Paket"), "noreply@dhl.de").is_none());
        assert!(name_mismatch(Some("DHL"), "news@mail.dhl.com").is_none());
        assert!(name_mismatch(Some("PayPal"), "service@paypal.de").is_none());
        assert!(name_mismatch(Some("Anna Müller"), "anna@web.de").is_none());
        assert!(name_mismatch(None, "x@y.de").is_none());
        // Wortgrenzen: „Ingrid“ ist nicht „ING“, „Mandhla“ nicht „DHL“.
        assert!(name_mismatch(Some("Ingrid Mandhla"), "ingrid@gmx.de").is_none());
    }

    #[test]
    fn marken_domains_und_eigene_endungen() {
        // Fehlalarm aus 0.3.5-RC1: Microsoft verschickt Teams-Mails von seiner eigenen Endung.
        assert!(name_mismatch(Some("Microsoft Teams"), "no-reply@teams.mail.microsoft").is_none());
        assert!(name_mismatch(Some("Microsoft"), "account-security-noreply@accountprotection.microsoft.com").is_none());
        assert!(name_mismatch(Some("Microsoft Outlook"), "no-reply@outlook.com").is_none());
        assert!(name_mismatch(Some("Google"), "no-reply@accounts.google.com").is_none());
        assert!(name_mismatch(Some("Amazon.at"), "bestellbestaetigung@amazon.at").is_none());
        assert!(name_mismatch(Some("PayPal"), "service@paypal.ch").is_none());
        // Fremde Endungen, Tippfehler-Domains und offene Microsoft-Mandanten bleiben verdächtig.
        assert!(name_mismatch(Some("Microsoft Teams"), "no-reply@teams-mail.microsoft-login.com").is_some());
        assert!(name_mismatch(Some("Microsoft"), "admin@contoso.onmicrosoft.com").is_some());
        assert!(name_mismatch(Some("Microsoft Teams"), "no-reply@teams.mail.microsoft.xyz").is_some());
        assert!(name_mismatch(Some("PayPal"), "service@paypal-sicherheit.de").is_some());
        assert!(name_mismatch(Some("DHL"), "paket@zustellung.dhl").is_none());
        assert!(name_mismatch(Some("ING"), "info@ing.xyz").is_some());
        // Allgemeine Wörter wie „Teams“ allein sind keine Marke.
        assert!(name_mismatch(Some("Sales Teams Weekly"), "news@firma.de").is_none());
    }

    #[test]
    fn spam_verdacht() {
        // Casino-Spam aus 0.3.5-RC2: Spam-Wort plus Name ohne Bezug zur Adresse.
        let r = spam_reasons(Some("Your Bonus"), "ryan.thomas@quartz.runeschamps.com", "Use code BOOST50 for a 50% Weekend Reload Bonus 🔥", &[]);
        assert!(!r.is_empty(), "{r:?}");
        assert!(r.iter().any(|x| x.contains("bonus")));
        // Echte Newsletter bleiben ruhig, auch mit Rabatt-Betreff.
        assert!(spam_reasons(Some("Tchibo"), "news@mail.tchibo.de", "Wohlfühlhighlights für den Winter", &[]).is_empty());
        assert!(spam_reasons(Some("EMP"), "newsletter@emp.de", "Spare jetzt 22%!", &[]).is_empty());
        assert!(spam_reasons(Some("Microsoft Teams"), "no-reply@teams.mail.microsoft", "Neue Nachricht", &["mx; dkim=none; dmarc=none".into()]).is_empty());
        // Ein Spam-Wort allein reicht nicht, wenn der Absender passt und bestätigt ist.
        let auth = vec!["mx; spf=pass; dkim=pass; dmarc=pass".to_string()];
        assert!(spam_reasons(Some("Lotto Bayern"), "info@lotto-bayern.de", "Ihr Lotto-Ergebnis", &auth).is_empty());
        // Unbestätigter Absender mit Spam-Wort wird erkannt.
        let none = vec!["mx; spf=softfail; dkim=none; dmarc=none".to_string()];
        assert!(!spam_reasons(Some("Lotto Bayern"), "info@lotto-bayern.de", "Ihr Lotto-Gewinn wartet", &none).is_empty());
    }

    #[test]
    fn regionale_banken() {
        assert!(name_mismatch(Some("Volksbank Kraichgau eG"), "info@vbkraichgau.de").is_none());
        assert!(name_mismatch(Some("Volksbank Mittelhessen"), "service@volksbank-mittelhessen.de").is_none());
        assert!(name_mismatch(Some("VR Bank Volksbank"), "info@mail.vrbank-sw.de").is_none());
        assert!(name_mismatch(Some("Kreissparkasse Reutlingen"), "info@ksk-reutlingen.de").is_none());
        assert!(name_mismatch(Some("Sparkasse KölnBonn"), "service@sparkasse-koelnbonn.de").is_none());
        // Fremde Endung oder fremder Name bleiben verdächtig.
        assert!(name_mismatch(Some("Volksbank Kraichgau eG"), "info@vbkraichgau-sicherheit.com").is_some());
        assert!(name_mismatch(Some("Volksbank"), "alert@konto-update.de").is_some());
        assert!(name_mismatch(Some("Sparkasse"), "info@sicherheit-online.de").is_some());
    }

    #[test]
    fn adresse_im_namen() {
        assert!(name_mismatch(Some("service@paypal.de"), "x@evil.example").is_some());
        assert!(name_mismatch(Some("support@firma.de"), "support@mail.firma.de").is_none());
        assert!(name_mismatch(Some("Max (via firma.de)"), "max@firma.de").is_none());
    }

    #[test]
    fn absenderpruefung() {
        let bad = vec!["mx.example; spf=fail smtp.mailfrom=x; dkim=none; dmarc=fail header.from=dhl.de".to_string()];
        let r = auth_failure(&bad).unwrap();
        assert!(r.contains("SPF: fehlgeschlagen") && r.contains("DKIM: fehlt") && r.contains("DMARC: fehlgeschlagen"), "{r}");
        let good = vec!["mx.example; spf=pass; dkim=pass header.d=dhl.de; dmarc=pass".to_string()];
        assert!(auth_failure(&good).is_none());
        // SPF fällt bei Weiterleitungen oft durch; mit gültiger DKIM-Signatur kein Hinweis.
        let fwd = vec!["mx.example; spf=fail; dkim=pass; dmarc=none".to_string()];
        assert!(auth_failure(&fwd).is_none());
        // Nur der oberste Kopf zählt.
        let spoof = vec!["mx.example; spf=pass; dkim=pass; dmarc=pass".to_string(), "x; dmarc=fail".to_string()];
        assert!(auth_failure(&spoof).is_none());
        assert!(auth_failure(&[]).is_none());
        // „header.dmarc=fail“ o. ä. ist kein Ergebnis.
        assert!(auth_failure(&["mx; x.dmarc=fail; dmarc=pass".to_string()]).is_none());
    }

    #[test]
    fn basis_domain() {
        assert_eq!(base_domain("mail.dhl.de"), "dhl.de");
        assert_eq!(base_domain("shop.amazon.co.uk"), "amazon.co.uk");
        assert_eq!(base_domain("dhl.de"), "dhl.de");
    }
}
