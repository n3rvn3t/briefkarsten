//! Kleiner iCalendar-Leser (RFC 5545) für Einladungen in Mails: genug für
//! Titel, Zeit, Ort, Beschreibung, Veranstalter. Serien (RRULE) werden nur
//! als erster Termin übernommen und als solche markiert.

use chrono::{DateTime, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};

/// Termin im lokalen Kalender oder aus einer Einladung.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CalEvent {
    /// 0 = neu, noch nicht gespeichert.
    #[serde(default)]
    pub id: i64,
    /// UID aus der Einladung; leer bei selbst angelegten Terminen.
    #[serde(default)]
    pub uid: String,
    pub title: String,
    /// Beginn und Ende als Unix-Sekunden (UTC). Ganztägig: Mitternacht UTC des Tages,
    /// Ende exklusiv (wie DTEND in iCalendar).
    pub start: i64,
    pub end: i64,
    #[serde(default)]
    pub all_day: bool,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub organizer: String,
    /// Nur in Einladungen: Serientermin (nur der erste wird übernommen).
    #[serde(default)]
    pub recurring: bool,
    /// Nur in Einladungen: METHOD:CANCEL (Absage).
    #[serde(default)]
    pub cancelled: bool,
}

/// Faltet fortgesetzte Zeilen (CRLF + Leerzeichen/Tab) zusammen.
fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(rest) = line.strip_prefix([' ', '\t']) {
            if let Some(last) = out.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        out.push(line.to_string());
    }
    out
}

/// Zerlegt „NAME;PARAM=x;P2=y:WERT“.
fn split(line: &str) -> Option<(String, Vec<(String, String)>, String)> {
    // Der Doppelpunkt kann in Parametern in Anführungszeichen stehen.
    let mut quoted = false;
    let mut colon = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                colon = Some(i);
                break;
            }
            _ => {}
        }
    }
    let colon = colon?;
    let (head, value) = (&line[..colon], &line[colon + 1..]);
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_ascii_uppercase(), v.trim().trim_matches('"').to_string()))
        .collect();
    Some((name, params, value.to_string()))
}

fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

/// Häufige Windows-Zeitzonen (Outlook/Exchange) auf IANA abbilden.
fn windows_zone(name: &str) -> Option<&'static str> {
    Some(match name {
        "W. Europe Standard Time" => "Europe/Berlin",
        "Central Europe Standard Time" => "Europe/Budapest",
        "Romance Standard Time" => "Europe/Paris",
        "Central European Standard Time" => "Europe/Warsaw",
        "GMT Standard Time" => "Europe/London",
        "E. Europe Standard Time" => "Europe/Chisinau",
        "FLE Standard Time" => "Europe/Kiev",
        "GTB Standard Time" => "Europe/Bucharest",
        "Russian Standard Time" => "Europe/Moscow",
        "Eastern Standard Time" => "America/New_York",
        "Central Standard Time" => "America/Chicago",
        "Mountain Standard Time" => "America/Denver",
        "Pacific Standard Time" => "America/Los_Angeles",
        "UTC" | "Coordinated Universal Time" => "UTC",
        _ => return None,
    })
}

fn zoned(local: NaiveDateTime, tzid: Option<&str>) -> Option<DateTime<Utc>> {
    let tz = tzid.and_then(|t| {
        let t = t.trim_start_matches('/');
        t.parse::<chrono_tz::Tz>().ok().or_else(|| windows_zone(t)?.parse().ok())
    });
    match tz {
        Some(tz) => match tz.from_local_datetime(&local) {
            LocalResult::Single(d) | LocalResult::Ambiguous(d, _) => Some(d.with_timezone(&Utc)),
            // Zeitumstellung: Lücke, eine Stunde später nehmen.
            LocalResult::None => tz.from_local_datetime(&(local + chrono::Duration::hours(1))).earliest().map(|d| d.with_timezone(&Utc)),
        },
        // Unbekannte Zone oder „floating“: als Ortszeit des Rechners.
        None => chrono::Local.from_local_datetime(&local).earliest().map(|d| d.with_timezone(&Utc)),
    }
}

/// Liest DTSTART/DTEND: (Zeitpunkt UTC, ganztägig).
fn parse_time(value: &str, params: &[(String, String)]) -> Option<(i64, bool)> {
    let value = value.trim();
    let is_date = params.iter().any(|(k, v)| k == "VALUE" && v.eq_ignore_ascii_case("DATE")) || value.len() == 8;
    if is_date {
        let d = NaiveDate::parse_from_str(&value[..8.min(value.len())], "%Y%m%d").ok()?;
        return Some((d.and_hms_opt(0, 0, 0)?.and_utc().timestamp(), true));
    }
    if let Some(v) = value.strip_suffix('Z') {
        let t = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()?;
        return Some((t.and_utc().timestamp(), false));
    }
    let t = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok()?;
    let tzid = params.iter().find(|(k, _)| k == "TZID").map(|(_, v)| v.as_str());
    Some((zoned(t, tzid)?.timestamp(), false))
}

/// Dauer wie „PT1H30M“ oder „P1D“ in Sekunden.
fn parse_duration(v: &str) -> Option<i64> {
    let v = v.trim();
    let (neg, v) = match v.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, v.strip_prefix('+').unwrap_or(v)),
    };
    let v = v.strip_prefix('P')?;
    let mut total = 0i64;
    let mut num = String::new();
    for c in v.chars() {
        match c {
            '0'..='9' => num.push(c),
            'T' => {}
            'W' | 'D' | 'H' | 'M' | 'S' => {
                let n: i64 = num.parse().ok()?;
                num.clear();
                total += n * match c {
                    'W' => 7 * 86400,
                    'D' => 86400,
                    'H' => 3600,
                    'M' => 60,
                    _ => 1,
                };
            }
            _ => return None,
        }
    }
    Some(if neg { -total } else { total })
}

/// Alle Termine (VEVENT) aus einem iCalendar-Text.
pub fn parse_events(text: &str) -> Vec<CalEvent> {
    let mut out = Vec::new();
    let mut cancelled = false;
    let mut cur: Option<(CalEvent, Option<i64>, bool)> = None;
    let mut depth = 0usize; // verschachtelte Blöcke in VEVENT (VALARM)
    for line in unfold(text) {
        let Some((name, params, value)) = split(&line) else { continue };
        match name.as_str() {
            "METHOD" => cancelled = value.trim().eq_ignore_ascii_case("CANCEL"),
            "BEGIN" if value.trim().eq_ignore_ascii_case("VEVENT") && cur.is_none() => {
                cur = Some((CalEvent::default(), None, false));
                depth = 0;
            }
            "BEGIN" if cur.is_some() => depth += 1,
            "END" if cur.is_some() && depth > 0 => depth -= 1,
            "END" if value.trim().eq_ignore_ascii_case("VEVENT") => {
                if let Some((mut ev, dur, has_end)) = cur.take() {
                    if ev.start == 0 {
                        continue;
                    }
                    if !has_end {
                        ev.end = ev.start + dur.unwrap_or(if ev.all_day { 86400 } else { 3600 });
                    }
                    if ev.end <= ev.start {
                        ev.end = ev.start + if ev.all_day { 86400 } else { 3600 };
                    }
                    if ev.title.is_empty() {
                        ev.title = "(ohne Titel)".into();
                    }
                    ev.cancelled = ev.cancelled || cancelled;
                    out.push(ev);
                }
            }
            _ if depth > 0 => {}
            _ => {
                let Some((ev, dur, has_end)) = cur.as_mut() else { continue };
                match name.as_str() {
                    "UID" => ev.uid = value.trim().to_string(),
                    "SUMMARY" => ev.title = unescape(&value),
                    "LOCATION" => ev.location = unescape(&value),
                    "DESCRIPTION" => ev.description = unescape(&value),
                    "ORGANIZER" => {
                        let cn = params.iter().find(|(k, _)| k == "CN").map(|(_, v)| v.clone());
                        let mail = value.trim().trim_start_matches("mailto:").trim_start_matches("MAILTO:").to_string();
                        ev.organizer = match cn {
                            Some(cn) if !cn.is_empty() => format!("{cn} <{mail}>"),
                            _ => mail,
                        };
                    }
                    "DTSTART" => {
                        if let Some((t, all_day)) = parse_time(&value, &params) {
                            ev.start = t;
                            ev.all_day = all_day;
                        }
                    }
                    "DTEND" => {
                        if let Some((t, _)) = parse_time(&value, &params) {
                            ev.end = t;
                            *has_end = true;
                        }
                    }
                    "DURATION" => *dur = parse_duration(&value),
                    "RRULE" => ev.recurring = true,
                    "STATUS" => ev.cancelled = value.trim().eq_ignore_ascii_case("CANCELLED"),
                    _ => {}
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUTLOOK: &str = "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VTIMEZONE\r\nTZID:W. Europe Standard Time\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nORGANIZER;CN=\"Müller, Anna\":mailto:anna@example.net\r\nDESCRIPTION;LANGUAGE=de-DE:Agenda:\\nPunkt 1\\, Punkt 2\r\nUID:040000008200E00074C5B7101A82E008\r\nSUMMARY;LANGUAGE=de-DE:Projekt-Treffen\r\nDTSTART;TZID=W. Europe Standard Time:20261204T100000\r\nDTEND;TZID=W. Europe Standard Time:20261204T113000\r\nLOCATION:Raum 3\r\nBEGIN:VALARM\r\nTRIGGER:-PT15M\r\nDESCRIPTION:Erinnerung\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn outlook_invite_with_windows_zone() {
        let ev = &parse_events(OUTLOOK)[0];
        assert_eq!(ev.title, "Projekt-Treffen");
        assert_eq!(ev.location, "Raum 3");
        assert_eq!(ev.description, "Agenda:\nPunkt 1, Punkt 2");
        assert_eq!(ev.organizer, "Müller, Anna <anna@example.net>");
        // 10:00 MEZ = 09:00 UTC
        assert_eq!(DateTime::from_timestamp(ev.start, 0).unwrap().to_rfc3339(), "2026-12-04T09:00:00+00:00");
        assert_eq!(ev.end - ev.start, 5400);
        assert!(!ev.all_day && !ev.recurring && !ev.cancelled);
    }

    #[test]
    fn google_utc_all_day_duration_and_folding() {
        let ics = "BEGIN:VCALENDAR\nMETHOD:CANCEL\nBEGIN:VEVENT\nDTSTART:20260710T150000Z\nDURATION:PT45M\nSUMMARY:Sehr langer\n  Titel\nRRULE:FREQ=WEEKLY\nUID:a@google.com\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART;VALUE=DATE:20260801\nSUMMARY:Urlaub\nEND:VEVENT\nEND:VCALENDAR\n";
        let evs = parse_events(ics);
        assert_eq!(evs.len(), 2);
        assert_eq!(evs[0].title, "Sehr langer Titel");
        assert_eq!(evs[0].end - evs[0].start, 2700);
        assert!(evs[0].recurring && evs[0].cancelled);
        assert!(evs[1].all_day);
        assert_eq!(evs[1].end - evs[1].start, 86400);
        assert_eq!(DateTime::from_timestamp(evs[1].start, 0).unwrap().date_naive().to_string(), "2026-08-01");
    }

    #[test]
    fn iana_zone_and_durations() {
        let ics = "BEGIN:VEVENT\nDTSTART;TZID=Europe/Berlin:20260701T100000\nDTEND;TZID=Europe/Berlin:20260701T110000\nSUMMARY:Sommer\nEND:VEVENT";
        let ev = &parse_events(ics)[0];
        assert_eq!(DateTime::from_timestamp(ev.start, 0).unwrap().to_rfc3339(), "2026-07-01T08:00:00+00:00");
        assert_eq!(parse_duration("P1DT2H"), Some(93600));
        assert_eq!(parse_duration("-PT15M"), Some(-900));
        assert!(parse_events("Kein Kalender").is_empty());
    }
}
