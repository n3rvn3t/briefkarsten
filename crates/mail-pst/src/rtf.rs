//! Holt aus Outlooks RTF-Textkörper das ursprüngliche HTML (nach MS-OXRTFEX)
//! oder, bei echtem RTF, wenigstens den reinen Text.
//!
//! Outlook speichert viele HTML-Mails nur als komprimiertes RTF, in das das HTML
//! eingebettet ist (`\fromhtml1`). Die HTML-Teile stehen dort als Text außerhalb
//! von `\htmlrtf`-Abschnitten und in `{\*\htmltag… }`-Gruppen.

use encoding_rs::{Encoding, WINDOWS_1252};

/// Ergebnis der Umwandlung.
#[derive(Debug, PartialEq)]
pub enum RtfBody {
    Html(String),
    Text(String),
}

/// Höchstens so tief verschachtelte Gruppen, damit böswillige Dateien nicht
/// unbegrenzt Speicher belegen.
const MAX_DEPTH: usize = 256;

#[derive(Clone, Copy)]
struct State {
    /// Inhalt dieser Gruppe wird verworfen (Schrifttabelle, Bilder usw.).
    skip: bool,
    /// `\htmlrtf`: nur für die RTF-Darstellung, gehört nicht zum HTML.
    htmlrtf: bool,
    /// Anzahl Ersatzzeichen nach `\uN`.
    uc: usize,
}

pub fn decode(rtf: &str) -> RtfBody {
    let html = rtf.contains("\\fromhtml");
    let text = parse(rtf.as_bytes(), html);
    if html {
        RtfBody::Html(text)
    } else {
        RtfBody::Text(text.trim_end().to_string())
    }
}

/// Zieldestinationen, deren Inhalt nicht zum Text gehört.
fn ignored_destination(word: &str) -> bool {
    matches!(
        word,
        "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "object" | "header" | "footer" | "listtable"
            | "listoverridetable" | "rsidtbl" | "generator" | "themedata" | "datastore" | "latentstyles"
            | "xmlnstbl" | "mmathPr" | "filetbl" | "revtbl"
    )
}

struct Out {
    text: String,
    bytes: Vec<u8>,
    enc: &'static Encoding,
    /// Erste Hälfte eines UTF-16-Ersatzpaars (Emoji kommen als zwei `\u`).
    high: Option<u32>,
}

impl Out {
    fn flush(&mut self) {
        if !self.bytes.is_empty() {
            let (s, _, _) = self.enc.decode(&self.bytes);
            self.text.push_str(&s);
            self.bytes.clear();
        }
    }
    fn push_str(&mut self, s: &str) {
        self.flush();
        self.text.push_str(s);
    }
    fn push_char(&mut self, c: char) {
        self.flush();
        self.text.push(c);
    }
    fn push_utf16(&mut self, unit: u32) {
        self.flush();
        match (self.high.take(), unit) {
            (_, 0xD800..=0xDBFF) => self.high = Some(unit),
            (Some(hi), 0xDC00..=0xDFFF) => {
                let cp = 0x10000 + ((hi - 0xD800) << 10) + (unit - 0xDC00);
                self.text.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
            }
            _ => self.text.push(char::from_u32(unit).unwrap_or('\u{FFFD}')),
        }
    }
}

fn parse(src: &[u8], html: bool) -> String {
    let mut out = Out { text: String::new(), bytes: Vec::new(), enc: WINDOWS_1252, high: None };
    let mut stack: Vec<State> = Vec::new();
    let mut st = State { skip: false, htmlrtf: false, uc: 1 };
    // Ersatzzeichen, die nach `\uN` noch zu überspringen sind.
    let mut pending_skip = 0usize;
    // Steht direkt nach `{` noch kein Inhalt? Dann kann `\*` oder ein Ziel folgen.
    let mut group_start = false;
    let mut star = false;
    let mut i = 0;

    let emit = |st: &State| !st.skip && (!html || !st.htmlrtf);

    while i < src.len() {
        let c = src[i];
        match c {
            b'{' => {
                if stack.len() >= MAX_DEPTH {
                    st.skip = true;
                }
                stack.push(st);
                group_start = true;
                star = false;
                pending_skip = 0;
                i += 1;
            }
            b'}' => {
                st = stack.pop().unwrap_or(st);
                group_start = false;
                star = false;
                pending_skip = 0;
                i += 1;
            }
            b'\\' => {
                i += 1;
                let Some(&n) = src.get(i) else { break };
                if n.is_ascii_alphabetic() {
                    let start = i;
                    while i < src.len() && src[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&src[start..i]).unwrap_or("");
                    let pstart = i;
                    if i < src.len() && (src[i] == b'-' || src[i].is_ascii_digit()) {
                        i += 1;
                        while i < src.len() && src[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                    let param: Option<i64> = std::str::from_utf8(&src[pstart..i]).ok().and_then(|p| p.parse().ok());
                    if i < src.len() && src[i] == b' ' {
                        i += 1;
                    }
                    let first = group_start;
                    group_start = false;
                    control_word(word, param, first, star, html, &mut st, &mut out, &mut pending_skip, emit);
                    star = false;
                } else {
                    i += 1;
                    match n {
                        b'*' => {
                            star = true;
                            continue;
                        }
                        b'\'' => {
                            let hex = src.get(i..i + 2).and_then(|h| std::str::from_utf8(h).ok());
                            if let Some(b) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                                i += 2;
                                if pending_skip > 0 {
                                    pending_skip -= 1;
                                } else if emit(&st) {
                                    out.bytes.push(b);
                                }
                            }
                        }
                        b'{' | b'}' | b'\\' => {
                            if pending_skip > 0 {
                                pending_skip -= 1;
                            } else if emit(&st) {
                                out.push_char(n as char);
                            }
                        }
                        b'~' if emit(&st) => out.push_char('\u{a0}'),
                        b'\r' | b'\n' if emit(&st) => out.push_str("\r\n"),
                        _ => {}
                    }
                    group_start = false;
                    star = false;
                }
            }
            b'\r' | b'\n' => i += 1,
            _ => {
                if star && group_start {
                    // Unbekanntes `{\* …}` ohne Steuerwort: überspringen.
                    st.skip = true;
                }
                group_start = false;
                star = false;
                if pending_skip > 0 {
                    pending_skip -= 1;
                } else if emit(&st) {
                    out.bytes.push(c);
                }
                i += 1;
            }
        }
    }
    out.flush();
    out.text
}

#[allow(clippy::too_many_arguments)]
fn control_word(
    word: &str,
    param: Option<i64>,
    first: bool,
    star: bool,
    html: bool,
    st: &mut State,
    out: &mut Out,
    pending_skip: &mut usize,
    emit: impl Fn(&State) -> bool,
) {
    if first {
        if word == "htmltag" && html {
            // Inhalt ist HTML, unabhängig von `\htmlrtf` außen.
            st.htmlrtf = false;
            return;
        }
        if star || ignored_destination(word) {
            st.skip = true;
            return;
        }
    }
    match word {
        "ansicpg" => {
            if let Some(enc) = param.and_then(|p| u16::try_from(p).ok()).and_then(codepage::to_encoding) {
                out.flush();
                out.enc = enc;
            }
        }
        "htmlrtf" => st.htmlrtf = param != Some(0),
        "uc" => st.uc = param.unwrap_or(1).clamp(0, 16) as usize,
        "u" => {
            if let Some(p) = param {
                let code = if p < 0 { p + 65536 } else { p } as u32;
                if emit(st) {
                    out.push_utf16(code);
                }
                *pending_skip = st.uc;
            }
        }
        "par" | "line" if emit(st) => out.push_str("\r\n"),
        "tab" if emit(st) => out.push_char('\t'),
        "emdash" if emit(st) => out.push_char('—'),
        "endash" if emit(st) => out.push_char('–'),
        "lquote" if emit(st) => out.push_char('‘'),
        "rquote" if emit(st) => out.push_char('’'),
        "ldblquote" if emit(st) => out.push_char('“'),
        "rdblquote" if emit(st) => out.push_char('”'),
        "bullet" if emit(st) => out.push_char('•'),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encapsulated_html() {
        let rtf = r"{\rtf1\ansi\ansicpg1252\fromhtml1 \deff0{\fonttbl{\f0\fswiss Arial;}}
{\*\htmltag19 <html>}{\*\htmltag34 <head>}{\*\htmltag41 </head>}
{\*\htmltag50 <body>}\htmlrtf {\htmlrtf0 Gr\'fc\'dfe \{x\}{\*\htmltag84 <br>}\htmlrtf\par\htmlrtf0
}\htmlrtf}\htmlrtf0 {\*\htmltag58 </body>}{\*\htmltag27 </html>}}";
        let RtfBody::Html(h) = decode(rtf) else { panic!("kein HTML") };
        assert!(h.contains("<html><head></head>"), "{h}");
        assert!(h.contains("<body>Grüße {x}<br>"), "{h}");
        assert!(h.trim_end().ends_with("</body></html>"), "{h}");
        assert!(!h.contains("Arial"));
    }

    #[test]
    fn plain_rtf_text() {
        let rtf = r"{\rtf1\ansi\ansicpg1252{\fonttbl{\f0 Calibri;}}{\colortbl;\red0\green0\blue0;}\f0 Hallo\par Zeile \u8364? Euro\tab Ende\par}";
        assert_eq!(decode(rtf), RtfBody::Text("Hallo\r\nZeile € Euro\tEnde".into()));
    }

    #[test]
    fn surrogate_pairs_and_unknown_destinations() {
        let rtf = r"{\rtf1{\*\unknown geheim}A\u-10179?\u-8704?B}";
        assert_eq!(decode(rtf), RtfBody::Text("A😀B".into()));
    }

    #[test]
    fn hostile_input_does_not_panic() {
        let deep = "{".repeat(10_000) + "x" + &"}".repeat(5);
        let _ = decode(&deep);
        for s in [r"\", r"{\'", r"{\'zz", r"\u", r"\u-", r"}}}}", r"{\*", r"\ansicpg99999 x"] {
            let _ = decode(s);
        }
    }
}
