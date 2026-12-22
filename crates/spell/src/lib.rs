//! Rechtschreibprüfung für Deutsch und Englisch, ausschließlich auf dem eigenen Rechner.
//!
//! Die Wörterbücher bringt das Betriebssystem mit: unter Windows die eingebaute
//! Rechtschreibprüfung, unter Linux die installierten Hunspell-Wörterbücher. Ein Wort gilt als
//! richtig, sobald es in einer der Sprachen vorkommt; so stören englische Begriffe in deutschen
//! Mails nicht. Nichts davon verlässt den Rechner.

use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

#[cfg(not(windows))]
#[path = "hunspell.rs"]
mod backend;
#[cfg(windows)]
#[path = "windows.rs"]
mod backend;

/// Geprüfte Sprachen und ihre Varianten. Deutsch: nur die erste gefundene, sonst gälte neben
/// „Straße“ auch die Schweizer Schreibweise. Englisch: britisch und amerikanisch zusammen.
const LANGUAGES: [(&str, &[&str], usize); 2] =
    [("de", &["de-DE", "de-AT", "de-LU", "de-CH"], 1), ("en", &["en-US", "en-GB", "en-AU", "en-CA"], 2)];

/// Ein geladenes Wörterbuch.
trait Speller {
    fn knows(&self, word: &str) -> bool;
    fn suggest(&self, word: &str) -> Vec<String>;
}

const SUGGESTIONS: usize = 6;

type Loaded = Vec<(&'static str, Box<dyn Speller>)>;
type Job = Box<dyn FnOnce(&Loaded) + Send>;

/// Führt `f` auf dem einen Thread aus, dem die Wörterbücher gehören. Er startet beim ersten
/// Aufruf und lädt sie einmal; die Schnittstelle von Windows ist an ihren Thread gebunden.
fn run<T: Send + 'static>(f: impl FnOnce(&Loaded) -> T + Send + 'static) -> Option<T> {
    static JOBS: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    let jobs = JOBS.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        std::thread::spawn(move || {
            let loaded = backend::load();
            for job in rx {
                job(&loaded);
            }
        });
        Mutex::new(tx)
    });
    let (tx, rx) = channel();
    jobs.lock().ok()?.send(Box::new(move |l| _ = tx.send(f(l)))).ok()?;
    rx.recv().ok()
}

/// Sprachen, für die das System ein Wörterbuch hat („de“, „en“).
pub fn languages() -> Vec<&'static str> {
    run(|l| {
        let mut out: Vec<_> = l.iter().map(|(lang, _)| *lang).collect();
        out.dedup();
        out
    })
    .unwrap_or_default()
}

/// Die Wörter, die in keinem Wörterbuch stehen. Ohne Wörterbuch gilt jedes Wort als richtig.
pub fn unknown(words: Vec<String>) -> Vec<String> {
    run(|l| words.into_iter().filter(|w| !l.is_empty() && !l.iter().any(|(_, d)| d.knows(w))).collect()).unwrap_or_default()
}

/// Vorschläge aus allen Sprachen im Wechsel, die besten zuerst.
pub fn suggest(word: &str) -> Vec<String> {
    let word = word.to_string();
    run(move |l| merge(l.iter().map(|(_, d)| d.suggest(&word)).collect())).unwrap_or_default()
}

fn merge(lists: Vec<Vec<String>>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
    for i in 0..longest {
        for s in lists.iter().filter_map(|l| l.get(i)) {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
    }
    out.truncate(SUGGESTIONS);
    out
}

/// Öffnet je Sprache die gewünschten Varianten, soweit vorhanden.
fn load_with(mut open: impl FnMut(&str) -> Option<Box<dyn Speller>>) -> Loaded {
    LANGUAGES
        .iter()
        .flat_map(|(lang, variants, most)| variants.iter().filter_map(|v| open(v)).take(*most).map(|d| (*lang, d)).collect::<Vec<_>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorschlaege_im_wechsel_ohne_doppelte() {
        let l = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(merge(vec![l("a b c"), l("x a")]), ["a", "x", "b", "c"]);
        assert_eq!(merge(vec![l("1 2 3 4 5 6 7 8")]).len(), SUGGESTIONS);
    }

    /// Prüft die Wörterbücher, die auf diesem Rechner installiert sind.
    #[test]
    fn woerterbuecher_des_systems() {
        let langs = languages();
        println!("gefunden: {langs:?}");
        let bad = |w: &[&str]| unknown(w.iter().map(|s| s.to_string()).collect());
        if langs.contains(&"en") {
            assert_eq!(bad(&["world", "wrold"]), ["wrold"]);
            assert!(suggest("wrold").contains(&"world".to_string()), "{:?}", suggest("wrold"));
        }
        if langs.contains(&"de") {
            assert_eq!(bad(&["Straße", "Übergabe", "Rechtschreibprüfung", "Rechnugn"]), ["Rechnugn"]);
            assert!(suggest("Rechnugn").contains(&"Rechnung".to_string()), "{:?}", suggest("Rechnugn"));
        }
        if langs.is_empty() {
            assert!(bad(&["Rechnugn"]).is_empty());
        }
    }
}
