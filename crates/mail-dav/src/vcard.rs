//! vCard lesen und schreiben (3.0 und 4.0), soweit das Adressbuch es braucht:
//! Name, erste E-Mail, erste Telefonnummer, Notiz.

use crate::text::{escape, fold, name_of, patch, unescape, unfold, value_of};
use mail_core::Contact;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub uid: String,
    pub contact: Contact,
}

pub fn parse(text: &str) -> Option<Card> {
    let lines = unfold(text);
    if !lines.iter().any(|l| l.eq_ignore_ascii_case("BEGIN:VCARD")) {
        return None;
    }
    let mut c = Contact::default();
    let mut uid = String::new();
    let mut n = String::new();
    for l in &lines {
        let v = value_of(l);
        match name_of(l).as_str() {
            "UID" => uid = v.trim().to_string(),
            "FN" if c.name.is_empty() => c.name = unescape(v).trim().to_string(),
            "N" if n.is_empty() => {
                // Familienname;Vorname;… → „Vorname Familienname“
                let parts: Vec<String> = v.split(';').map(unescape).collect();
                n = [parts.get(1), parts.first()].into_iter().flatten().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            }
            "EMAIL" if c.email.is_empty() => c.email = unescape(v).trim().trim_start_matches("mailto:").to_string(),
            "TEL" if c.phone.is_empty() => c.phone = unescape(v).trim().trim_start_matches("tel:").to_string(),
            "NOTE" if c.note.is_empty() => c.note = unescape(v),
            _ => {}
        }
    }
    if c.name.is_empty() {
        c.name = n;
    }
    Some(Card { uid, contact: c })
}

/// Neue vCard oder Änderung einer vorhandenen; unbekannte Felder bleiben erhalten.
pub fn build(c: &Contact, uid: &str, original: Option<&str>) -> String {
    let line = |name: &str, v: &str| (!v.is_empty()).then(|| format!("{name}:{}", escape(v)));
    match original.and_then(|o| parse(o).map(|p| (o, p))) {
        Some((orig, old)) => {
            let mut set: Vec<(&str, Option<String>)> = Vec::new();
            let o = &old.contact;
            if o.name != c.name {
                set.push(("FN", Some(format!("FN:{}", escape(&c.name)))));
            }
            if o.email != c.email {
                set.push(("EMAIL", line("EMAIL", &c.email)));
            }
            if o.phone != c.phone {
                set.push(("TEL", line("TEL", &c.phone)));
            }
            if o.note != c.note {
                set.push(("NOTE", line("NOTE", &c.note)));
            }
            if set.is_empty() {
                return orig.to_string();
            }
            patch(orig, "VCARD", &set)
        }
        None => {
            let mut out = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\n");
            let mut push = |l: String| {
                out.push_str(&fold(&l));
                out.push_str("\r\n");
            };
            push(format!("UID:{uid}"));
            push(format!("FN:{}", escape(&c.name)));
            // N ist in vCard 3.0 Pflicht; ohne Aufteilung als Familienname.
            push(format!("N:{};;;;", escape(&c.name)));
            for l in [line("EMAIL;TYPE=INTERNET", &c.email), line("TEL", &c.phone), line("NOTE", &c.note)].into_iter().flatten() {
                push(l);
            }
            push("PRODID:-//Briefkarsten//DE".into());
            out.push_str("END:VCARD\r\n");
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_v3_and_v4() {
        let v3 = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:abc\r\nN:Müller;Anna;;;\r\nitem1.EMAIL;TYPE=INTERNET:anna@firma.de\r\nEMAIL:privat@x.de\r\nTEL;TYPE=CELL:+49 170 1\r\nNOTE:Zeile 1\\nZeile 2\\, mit Komma\r\nEND:VCARD\r\n";
        let c = parse(v3).unwrap();
        assert_eq!(c.uid, "abc");
        assert_eq!(c.contact.name, "Anna Müller");
        assert_eq!(c.contact.email, "anna@firma.de");
        assert_eq!(c.contact.phone, "+49 170 1");
        assert_eq!(c.contact.note, "Zeile 1\nZeile 2, mit Komma");
        let v4 = "BEGIN:VCARD\nVERSION:4.0\nFN:Bernd\nEMAIL:mailto:bernd@x.de\nTEL;VALUE=uri:tel:+4930\nEND:VCARD\n";
        let c = parse(v4).unwrap();
        assert_eq!((c.contact.name.as_str(), c.contact.email.as_str(), c.contact.phone.as_str()), ("Bernd", "bernd@x.de", "+4930"));
        assert!(parse("BEGIN:VCALENDAR\nEND:VCALENDAR").is_none());
    }

    #[test]
    fn new_card_roundtrip() {
        let c = Contact { name: "Zora; Test".into(), email: "z@x.de".into(), phone: "".into(), note: "Hallo\nWelt".into(), id: 0 };
        let text = build(&c, "u-1", None);
        assert!(text.contains("UID:u-1\r\n"));
        assert!(!text.contains("TEL"));
        let back = parse(&text).unwrap();
        assert_eq!(back.contact, c);
    }

    #[test]
    fn update_keeps_photo_and_second_mail() {
        let orig = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:abc\r\nFN:Anna\r\nEMAIL:a@x.de\r\nEMAIL:b@x.de\r\nPHOTO;ENCODING=b:AAAA\r\nEND:VCARD\r\n";
        let mut c = parse(orig).unwrap().contact;
        assert_eq!(build(&c, "abc", Some(orig)), orig);
        c.email = "neu@x.de".into();
        c.phone = "123".into();
        let out = build(&c, "abc", Some(orig));
        assert!(out.contains("EMAIL:neu@x.de\r\nEMAIL:b@x.de"));
        assert!(out.contains("PHOTO;ENCODING=b:AAAA"));
        assert!(out.contains("TEL:123\r\nEND:VCARD"));
    }
}
