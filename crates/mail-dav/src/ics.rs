//! Termine als iCalendar schreiben. Änderungen an Serverterminen berühren
//! nur geänderte Felder; Zeiten werden nur neu geschrieben, wenn sie sich
//! geändert haben, damit Zeitzonen und Serien unverändert bleiben.

use crate::text::{escape, fold, patch};
use chrono::{DateTime, Utc};
use mail_core::CalEvent;

fn stamp(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t, 0).unwrap_or_default().format("%Y%m%dT%H%M%SZ").to_string()
}

fn day(t: i64) -> String {
    DateTime::<Utc>::from_timestamp(t, 0).unwrap_or_default().format("%Y%m%d").to_string()
}

fn time_lines(e: &CalEvent) -> [(&'static str, Option<String>); 3] {
    if e.all_day {
        [
            ("DTSTART", Some(format!("DTSTART;VALUE=DATE:{}", day(e.start)))),
            ("DTEND", Some(format!("DTEND;VALUE=DATE:{}", day(e.end.max(e.start + 86_400))))),
            ("DURATION", None),
        ]
    } else {
        [
            ("DTSTART", Some(format!("DTSTART:{}", stamp(e.start)))),
            ("DTEND", Some(format!("DTEND:{}", stamp(e.end.max(e.start))))),
            ("DURATION", None),
        ]
    }
}

fn text_line(name: &str, v: &str) -> Option<String> {
    (!v.is_empty()).then(|| format!("{name}:{}", escape(v)))
}

pub fn build(e: &CalEvent, uid: &str, original: Option<&str>, now: i64) -> String {
    let old = original.and_then(|o| mail_core::ical::parse_events(o).into_iter().next().map(|p| (o, p)));
    match old {
        Some((orig, o)) => {
            let mut set: Vec<(&str, Option<String>)> = Vec::new();
            if o.title != e.title {
                set.push(("SUMMARY", Some(format!("SUMMARY:{}", escape(&e.title)))));
            }
            if o.location != e.location {
                set.push(("LOCATION", text_line("LOCATION", &e.location)));
            }
            if o.description != e.description {
                set.push(("DESCRIPTION", text_line("DESCRIPTION", &e.description)));
            }
            if (o.start, o.end, o.all_day) != (e.start, e.end, e.all_day) {
                set.extend(time_lines(e));
            }
            if set.is_empty() {
                return orig.to_string();
            }
            set.push(("DTSTAMP", Some(format!("DTSTAMP:{}", stamp(now)))));
            patch(orig, "VEVENT", &set)
        }
        None => {
            let mut lines = vec![
                "BEGIN:VCALENDAR".to_string(),
                "VERSION:2.0".into(),
                "PRODID:-//Briefkarsten//DE".into(),
                "BEGIN:VEVENT".into(),
                format!("UID:{uid}"),
                format!("DTSTAMP:{}", stamp(now)),
                format!("SUMMARY:{}", escape(&e.title)),
            ];
            lines.extend(time_lines(e).into_iter().filter_map(|(_, l)| l));
            lines.extend([text_line("LOCATION", &e.location), text_line("DESCRIPTION", &e.description)].into_iter().flatten());
            lines.extend(["END:VEVENT".to_string(), "END:VCALENDAR".into()]);
            lines.iter().map(|l| fold(l) + "\r\n").collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_core::ical::parse_events;

    fn ev() -> CalEvent {
        CalEvent { title: "Treffen, wichtig".into(), start: 1_780_000_000, end: 1_780_003_600, location: "Büro".into(), ..Default::default() }
    }

    #[test]
    fn new_event_roundtrip() {
        let text = build(&ev(), "u1", None, 0);
        let back = &parse_events(&text)[0];
        assert_eq!(back.uid, "u1");
        assert_eq!((back.title.as_str(), back.start, back.end, back.location.as_str()), ("Treffen, wichtig", ev().start, ev().end, "Büro"));
        let mut d = ev();
        d.all_day = true;
        d.start = 1_780_012_800;
        d.end = d.start + 86_400;
        let back = &parse_events(&build(&d, "u2", None, 0))[0];
        assert!(back.all_day);
        assert_eq!((back.start, back.end), (d.start, d.end));
    }

    #[test]
    fn edit_keeps_timezone_when_time_unchanged() {
        let orig = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:s\r\nDTSTART;TZID=Europe/Berlin:20260105T090000\r\nDTEND;TZID=Europe/Berlin:20260105T100000\r\nRRULE:FREQ=WEEKLY\r\nSUMMARY:Jour fixe\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let mut e = parse_events(orig).into_iter().next().unwrap();
        e.title = "Jour fixe (neu)".into();
        let out = build(&e, "s", Some(orig), 0);
        assert!(out.contains("DTSTART;TZID=Europe/Berlin:20260105T090000"));
        assert!(out.contains("RRULE:FREQ=WEEKLY"));
        assert!(out.contains("SUMMARY:Jour fixe (neu)"));
        e.start += 3600;
        let out = build(&e, "s", Some(orig), 0);
        assert!(out.contains("DTSTART:20260105T090000Z"));
    }
}
