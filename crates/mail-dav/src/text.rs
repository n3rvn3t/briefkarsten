//! Inhaltszeilen von iCalendar (RFC 5545) und vCard (RFC 6350).
//!
//! Beim Zurückschreiben ändert Briefkarsten nur die Felder, die es kennt,
//! direkt im Original: Fotos, Adressen, Serienregeln, Erinnerungen und
//! Teilnehmer bleiben auf dem Server unangetastet.

/// Faltet fortgesetzte Zeilen zusammen.
pub fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(rest) = line.strip_prefix([' ', '\t']) {
            if let Some(last) = out.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        if !line.is_empty() {
            out.push(line.to_string());
        }
    }
    out
}

/// Faltet nach höchstens 75 Bytes, ohne UTF-8-Zeichen zu zerteilen.
pub fn fold(line: &str) -> String {
    let mut out = String::with_capacity(line.len() + 8);
    let mut width = 0;
    for ch in line.chars() {
        let n = ch.len_utf8();
        if width + n > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(ch);
        width += n;
    }
    out
}

pub fn escape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for ch in v.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str(r"\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

pub fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut it = v.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Name einer Zeile in Großbuchstaben (ohne Parameter und Gruppe).
pub fn name_of(line: &str) -> String {
    let end = line.find([';', ':']).unwrap_or(line.len());
    let name = &line[..end];
    // vCard-Gruppen wie „item1.EMAIL“.
    name.rsplit('.').next().unwrap_or(name).to_ascii_uppercase()
}

/// Wert einer Zeile (nach dem ersten nicht in Anführungszeichen stehenden Doppelpunkt).
pub fn value_of(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return &line[i + 1..],
            _ => {}
        }
    }
    ""
}

/// Ändert Felder in der ersten Komponente `comp` (z. B. VEVENT, VCARD).
/// `Some(zeile)` ersetzt das erste Vorkommen oder fügt es vor END ein,
/// `None` entfernt das erste Vorkommen. Alles andere bleibt, wie es ist.
pub fn patch(text: &str, comp: &str, set: &[(&str, Option<String>)]) -> String {
    let mut lines = unfold(text);
    let begin = format!("BEGIN:{comp}");
    let end = format!("END:{comp}");
    let Some(start) = lines.iter().position(|l| l.eq_ignore_ascii_case(&begin)) else { return text.to_string() };
    for (prop, value) in set {
        let mut depth = 0;
        let mut found = None;
        let mut stop = lines.len();
        for (i, l) in lines.iter().enumerate().skip(start + 1) {
            let up = l.to_ascii_uppercase();
            if up.starts_with("BEGIN:") {
                depth += 1;
            } else if up == end && depth == 0 {
                stop = i;
                break;
            } else if up.starts_with("END:") {
                depth -= 1;
            } else if depth == 0 && found.is_none() && name_of(l) == *prop {
                found = Some(i);
            }
        }
        match (found, value) {
            (Some(i), Some(v)) => lines[i] = v.clone(),
            (Some(i), None) => {
                lines.remove(i);
            }
            (None, Some(v)) => lines.insert(stop, v.clone()),
            (None, None) => {}
        }
    }
    let mut out = String::new();
    for l in lines {
        out.push_str(&fold(&l));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_unfold_roundtrip() {
        let long = format!("NOTE:{}", "äöü ".repeat(40));
        let folded = fold(&long);
        assert!(folded.split("\r\n").all(|l| l.len() <= 75));
        assert_eq!(unfold(&folded), vec![long]);
    }

    #[test]
    fn escape_roundtrip() {
        let s = "a;b,c\\d\nzwei";
        assert_eq!(unescape(&escape(s)), s);
    }

    #[test]
    fn names_and_values() {
        assert_eq!(name_of("item1.EMAIL;TYPE=work:a@b.de"), "EMAIL");
        assert_eq!(value_of("ATTENDEE;CN=\"Mü: ller\":mailto:x@y.de"), "mailto:x@y.de");
    }

    #[test]
    fn patch_keeps_unknown_fields_and_nested_components() {
        let ics = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:1\r\nSUMMARY:Alt\r\nRRULE:FREQ=WEEKLY\r\nBEGIN:VALARM\r\nDESCRIPTION:Erinnerung\r\nEND:VALARM\r\nDURATION:PT1H\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let out = patch(ics, "VEVENT", &[
            ("SUMMARY", Some("SUMMARY:Neu".into())),
            ("DESCRIPTION", Some("DESCRIPTION:Text".into())),
            ("DURATION", None),
        ]);
        assert!(out.contains("SUMMARY:Neu\r\n"));
        assert!(out.contains("RRULE:FREQ=WEEKLY"));
        // Die Beschreibung der Erinnerung bleibt, die des Termins kommt dazu.
        assert!(out.contains("DESCRIPTION:Erinnerung"));
        assert!(out.contains("DESCRIPTION:Text\r\nEND:VEVENT"));
        assert!(!out.contains("DURATION"));
    }
}
