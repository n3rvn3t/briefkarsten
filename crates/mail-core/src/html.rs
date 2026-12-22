//! HTML-Mails sicher anzeigen.
//!
//! Die Nachricht wird mit `ammonia` bereinigt: keine Skripte, keine
//! Ereignis-Attribute, keine Formulare, keine eingebetteten Fremdinhalte.
//! Eingebettete Bilder (`cid:`) werden zu `data:`-Adressen. Externe Bilder
//! werden ohne Freigabe entfernt (Schutz vor Zählpixeln). Zusätzlich setzt
//! [`wrap_document`] eine Content-Security-Policy, die auch über CSS keine
//! Verbindung nach außen erlaubt, solange externe Inhalte gesperrt sind.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct SafeHtml {
    pub html: String,
    /// Es gab externe Bilder, die nicht geladen wurden.
    pub blocked_remote: bool,
}

/// Bereinigt `html`. `images` sind eingebettete Bilder: Content-ID → (MIME, Bytes).
pub fn sanitize(html: &str, images: HashMap<String, (String, Vec<u8>)>, allow_remote: bool) -> SafeHtml {
    clean(html, images, allow_remote, false)
}

/// Wie [`sanitize`], aber für den Editor. Der gehört zur Oberfläche selbst und nicht in einen
/// abgeschotteten Rahmen: `<style>` und Stilangaben, die Adressen laden oder Elemente aus dem
/// Editor herausheben, könnten sonst die Oberfläche verändern.
pub fn sanitize_for_editor(html: &str, images: HashMap<String, (String, Vec<u8>)>) -> String {
    clean(html, images, false, true).html
}

/// Kennung vor der Adresse externer Bilder, die im Editor nicht geladen werden dürfen. Die
/// Oberfläche nimmt sie beim Speichern und Senden wieder weg (`ORIGINAL_BLOCKED` in compose.ts).
pub const BLOCKED_IMAGE: &str = "blockiert:";

/// Die Originalmail für das Zitat im Editor. Stilregeln aus `<style>` wandern in die Elemente
/// (so machen es auch andere Mailprogramme), danach gilt dieselbe Bereinigung wie für Entwürfe.
pub fn quote(html: &str, images: HashMap<String, (String, Vec<u8>)>, allow_remote: bool) -> String {
    // Riesige Mails nicht umrechnen, das würde den Editor aufhalten.
    let inlined = if html.len() < 2 * 1024 * 1024 {
        css_inline::CssInliner::options().link_tags(css_inline::TagHandling::Remove).build().inline(html).ok()
    } else {
        None
    };
    let html = inlined.unwrap_or_else(|| html.to_string());
    // Schrift und Hintergrund stehen oft am <body>, der beim Bereinigen wegfällt.
    let html = match html.find("<body") {
        Some(i) => format!("{}<div{}", &html[..i], &html[i + 5..]).replace("</body>", "</div>"),
        None => html,
    };
    clean(&html, images, allow_remote, true).html
}

/// Entfernt Stilangaben, die im Editor nichts zu suchen haben: solche, die Adressen laden oder
/// Elemente aus dem Editor herausheben. `\\` leitet in CSS verschlüsselte Zeichen ein.
fn editor_style(style: &str) -> Option<String> {
    let kept: Vec<&str> = style
        .split(';')
        .filter(|d| {
            let d = d.to_ascii_lowercase();
            !d.trim().is_empty() && !["url", "image", "position", "transform", "animation", "\\", "/*"].iter().any(|bad| d.contains(bad))
        })
        .collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// Klassen der App gehören nicht in zitierte Mails; nur die Kennungen des Zitats selbst bleiben.
fn editor_class(class: &str) -> Option<String> {
    let kept: Vec<&str> = class.split_whitespace().filter(|c| matches!(*c, "quote-head" | "quote-original")).collect();
    (!kept.is_empty()).then(|| kept.join(" "))
}

fn clean(html: &str, images: HashMap<String, (String, Vec<u8>)>, allow_remote: bool, editor: bool) -> SafeHtml {
    // Nur der Anfang (der Kopf); an einer Zeichengrenze schneiden.
    let cut = (0..=html.len().min(64 * 1024)).rev().find(|&i| html.is_char_boundary(i)).unwrap_or(0);
    let raw_lower = html[..cut].to_ascii_lowercase();
    let blocked = Arc::new(AtomicBool::new(false));
    let flag = blocked.clone();
    let is_remote = move |v: &str| {
        let v = v.trim_start().to_ascii_lowercase();
        v.starts_with("http:") || v.starts_with("https:") || v.starts_with("//")
    };

    let mut tags: HashSet<&str> = [
        "a", "abbr", "address", "b", "big", "blockquote", "br", "caption", "center", "cite", "code", "col",
        "colgroup", "dd", "del", "div", "dl", "dt", "em", "font", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "i",
        "img", "ins", "kbd", "li", "mark", "ol", "p", "pre", "q", "s", "small", "span", "strike", "strong",
        "style", "sub", "sup", "table", "tbody", "td", "tfoot", "th", "thead", "tr", "tt", "u", "ul",
    ]
    .into_iter()
    .collect();
    let generic: HashSet<&str> =
        ["style", "class", "align", "valign", "dir", "lang", "title", "width", "height", "bgcolor", "color", "border"]
            .into_iter()
            .collect();
    let mut tag_attrs: HashMap<&str, HashSet<&str>> = HashMap::new();
    tag_attrs.insert("a", ["href"].into_iter().collect());
    tag_attrs.insert("img", ["src", "alt"].into_iter().collect());
    tag_attrs.insert("font", ["face", "size"].into_iter().collect());
    for t in ["td", "th"] {
        tag_attrs.insert(t, ["colspan", "rowspan", "nowrap"].into_iter().collect());
    }
    tag_attrs.insert("table", ["cellpadding", "cellspacing"].into_iter().collect());
    tag_attrs.insert("ol", ["start", "type"].into_iter().collect());

    let mut dropped: HashSet<&str> = ["script", "noscript", "title", "head", "iframe", "object", "embed", "svg", "math"].into_iter().collect();
    if editor {
        tags.remove("style");
        dropped.insert("style");
    }

    let html = ammonia::Builder::default()
        .tags(tags)
        .clean_content_tags(dropped)
        .generic_attributes(generic)
        .tag_attributes(tag_attrs)
        .url_schemes(["http", "https", "mailto", "data", "cid"].into_iter().collect())
        .link_rel(Some("noopener noreferrer"))
        .strip_comments(true)
        .attribute_filter(move |tag, attr, value| {
            match (tag, attr) {
                ("img", "src") => {
                    let v = value.trim();
                    if let Some(cid) = v.strip_prefix("cid:").or_else(|| v.strip_prefix("CID:")) {
                        let cid = percent_decode(cid);
                        return images
                            .get(cid.trim_start_matches('<').trim_end_matches('>'))
                            .map(|(mime, data)| format!("data:{mime};base64,{}", B64.encode(data)).into());
                    }
                    if v.to_ascii_lowercase().starts_with("data:image/") {
                        return Some(value.into());
                    }
                    if is_remote(v) {
                        flag.store(true, Ordering::Relaxed);
                        return match (allow_remote, editor) {
                            (true, _) => Some(value.into()),
                            (false, true) => Some(format!("{BLOCKED_IMAGE}{v}").into()),
                            (false, false) => None,
                        };
                    }
                    None
                }
                // Links nur ins Web oder an Mailadressen.
                ("a", "href") => {
                    let l = value.trim().to_ascii_lowercase();
                    (l.starts_with("http:") || l.starts_with("https:") || l.starts_with("mailto:")).then(|| value.into())
                }
                (_, "style") if editor => editor_style(value).map(Into::into),
                (_, "class") if editor => editor_class(value).map(Into::into),
                _ => Some(value.into()),
            }
        })
        .clean(html)
        .to_string();
    // Die Mail kündigt per <meta name="color-scheme"> eine eigene dunkle Darstellung an. Das
    // Meta-Element fällt beim Bereinigen weg; als Stilregel bleibt die Angabe erhalten, damit
    // der dunkle Modus die Mail nicht umfärbt, sondern ihre eigenen Farben nutzt.
    let html = if !editor && declares_dark(&raw_lower) { format!("<style>:root{{color-scheme:light dark}}</style>{html}") } else { html };
    SafeHtml { html, blocked_remote: blocked.load(Ordering::Relaxed) }
}

/// Steht im Kopf ein `<meta name="color-scheme">` (oder `supported-color-schemes`) mit „dark“?
fn declares_dark(lower: &str) -> bool {
    let mut from = 0;
    while let Some(i) = lower[from..].find("<meta") {
        let start = from + i;
        let end = lower[start..].find('>').map_or(lower.len(), |e| start + e);
        let tag = &lower[start..end];
        if tag.contains("color-scheme") && tag.contains("content") && tag[tag.find("content").unwrap_or(0)..].contains("dark") {
            return true;
        }
        from = end;
    }
    false
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            // Byteweise lesen: Hinter dem „%“ kann ein Umlaut stehen, dort darf der Text nicht
            // geteilt werden.
            let hex = |c: u8| char::from(c).to_digit(16);
            if let (Some(hi), Some(lo)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((hi * 16 + lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Vollständiges Dokument für ein abgeschottetes iframe mit eigener CSP.
pub fn wrap_document(body: &str, allow_remote: bool, dark: bool) -> String {
    let img = if allow_remote { "data: https: http:" } else { "data:" };
    let scheme = if dark { "light dark" } else { "light" };
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src {img}; style-src 'unsafe-inline'; font-src data:\">\
<meta name=\"color-scheme\" content=\"{scheme}\">\
<style>html,body{{margin:0;}}body{{padding:14px 18px;font-family:'Inter Variable','Segoe UI',system-ui,sans-serif;font-size:14px;line-height:1.5;overflow-wrap:anywhere;}}img{{max-width:100%;height:auto;}}pre{{white-space:pre-wrap;}}</style>\
</head><body>{body}</body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigene_dunkle_darstellung_bleibt_erkennbar() {
        let s = sanitize(r#"<html><head><meta name="color-scheme" content="light dark"></head><body><p>x</p></body></html>"#, HashMap::new(), false);
        assert!(s.html.starts_with("<style>:root{color-scheme:light dark}</style>"), "{}", s.html);
        let s = sanitize(r#"<meta name="supported-color-schemes" content="light dark"><p>x</p>"#, HashMap::new(), false);
        assert!(s.html.contains("color-scheme:light dark"));
        let s = sanitize(r#"<meta name="color-scheme" content="light"><p>x</p>"#, HashMap::new(), false);
        assert!(!s.html.contains("color-scheme"));
    }

    #[test]
    fn removes_scripts_handlers_and_forms() {
        let s = sanitize(
            r#"<p onclick="x()">Hi<script>alert(1)</script></p><form action="https://evil"><input name=p></form><a href="javascript:alert(1)">x</a><iframe src="https://evil"></iframe>"#,
            HashMap::new(),
            false,
        );
        assert!(!s.html.contains("script") && !s.html.contains("alert"));
        assert!(!s.html.contains("onclick") && !s.html.contains("<form") && !s.html.contains("<input"));
        assert!(!s.html.contains("javascript:") && !s.html.contains("iframe"));
        assert!(s.html.contains("Hi"));
    }

    #[test]
    fn blocks_remote_images_until_allowed() {
        let html = r#"<img src="https://tracker.example/p.gif" alt="t"><a href="https://example.org">Link</a>"#;
        let blocked = sanitize(html, HashMap::new(), false);
        assert!(blocked.blocked_remote);
        assert!(!blocked.html.contains("tracker.example"));
        assert!(blocked.html.contains(r#"href="https://example.org""#));
        assert!(blocked.html.contains("noopener"));
        let allowed = sanitize(html, HashMap::new(), true);
        assert!(allowed.html.contains("tracker.example"));
    }

    #[test]
    fn inlines_cid_images() {
        let mut images = HashMap::new();
        images.insert("logo@x".to_string(), ("image/png".to_string(), vec![1, 2, 3]));
        let s = sanitize(r#"<img src="cid:logo@x"><img src="cid:fehlt">"#, images, false);
        assert!(s.html.contains("data:image/png;base64,AQID"));
        assert!(!s.blocked_remote);
        assert_eq!(s.html.matches("<img").count(), 2);
    }

    #[test]
    fn keeps_styles_for_layout() {
        let s = sanitize(r#"<style>p{color:red}</style><p style="color:blue">x</p>"#, HashMap::new(), false);
        assert!(s.html.contains("p{color:red}") && s.html.contains("color:blue"));
    }

    #[test]
    fn umlaut_hinter_prozentzeichen_stuerzt_nicht_ab() {
        assert_eq!(percent_decode("%aä%C3%A4%"), "%aää%");
        assert_eq!(percent_decode("%+1%é"), "%+1%é");
        sanitize("<img src=\"cid:%aä\">", HashMap::new(), false);
    }

    #[test]
    fn editor_bekommt_keine_fremden_stilregeln() {
        let html = "<html><head><meta name=\"color-scheme\" content=\"dark\"></head><style>body{display:none}</style>\
            <p style=\"color:red\">a</p><p style=\"position:fixed\">b</p><p style=\"background:u\\72l(https://x.de/z.png)\">c</p>";
        assert_eq!(sanitize_for_editor(html, HashMap::new()), "<p style=\"color:red\">a</p><p>b</p><p>c</p>");
    }

    #[test]
    fn zitat_behaelt_gestaltung_und_bilder() {
        let html = "<html><head><style>.kopf{color:red;position:fixed} td{padding:4px}</style></head>\
            <body style=\"font-family:Georgia\"><table><tr><td class=\"kopf btn\">Hallo</td></tr></table>\
            <img src=\"cid:logo\"><img src=\"https://x.de/a.png\"><script>x()</script></body></html>";
        let images: HashMap<_, _> = [("logo".to_string(), ("image/png".to_string(), vec![1, 2, 3]))].into();
        let q = quote(html, images.clone(), false);
        assert!(q.starts_with("<div style=\"font-family:"), "{q}");
        assert!(q.contains("color:red") || q.contains("color: red"), "{q}");
        assert!(q.contains("padding"), "{q}");
        assert!(!q.contains("position") && !q.contains("btn") && !q.contains("script") && !q.contains("<style"), "{q}");
        assert!(q.contains("src=\"data:image/png;base64,AQID\""), "{q}");
        // Externe Bilder laden im Editor nur mit Freigabe, ihre Adresse geht aber nicht verloren.
        assert!(q.contains("src=\"blockiert:https://x.de/a.png\""), "{q}");
        assert!(quote(html, images, true).contains("src=\"https://x.de/a.png\""));
    }

    #[test]
    fn document_has_strict_csp() {
        let d = wrap_document("<p>x</p>", false, false);
        assert!(d.contains("default-src 'none'; img-src data:;"));
        assert!(wrap_document("", true, true).contains("img-src data: https: http:"));
    }
}
