//! Linux: installierte Hunspell-Wörterbücher (Pakete wie `hunspell-de-de` oder `hunspell-en_us`).

use crate::{Loaded, Speller};
use std::path::PathBuf;

struct Dict(spellbook::Dictionary);

impl Speller for Dict {
    fn knows(&self, word: &str) -> bool {
        self.0.check(word)
    }
    fn suggest(&self, word: &str) -> Vec<String> {
        let mut out = Vec::new();
        self.0.suggest(word, &mut out);
        out
    }
}

pub fn load() -> Loaded {
    crate::load_with(|tag| open(&tag.replace('-', "_")))
}

fn dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/hunspell"));
    home.into_iter()
        .chain(["/usr/share/hunspell", "/usr/local/share/hunspell", "/usr/share/myspell", "/usr/share/myspell/dicts"].map(PathBuf::from))
        .collect()
}

fn open(tag: &str) -> Option<Box<dyn Speller>> {
    // Debian nennt das ausführliche deutsche Wörterbuch „de_DE_frami“.
    dirs().iter().flat_map(|d| [d.join(tag), d.join(format!("{tag}_frami"))]).find_map(|base| {
        let aff = std::fs::read(base.with_extension("aff")).ok()?;
        let dic = std::fs::read(base.with_extension("dic")).ok()?;
        let enc = encoding(&aff);
        let dict = spellbook::Dictionary::new(&enc.decode(&aff).0, &enc.decode(&dic).0).ok()?;
        Some(Box::new(Dict(dict)) as Box<dyn Speller>)
    })
}

/// Zeichensatz aus der Zeile `SET` der Regeldatei; ohne Angabe gilt ISO 8859-1.
fn encoding(aff: &[u8]) -> &'static encoding_rs::Encoding {
    aff.split(|b| *b == b'\n')
        .find_map(|l| l.trim_ascii().strip_prefix(b"SET "))
        .and_then(|l| encoding_rs::Encoding::for_label(l.trim_ascii()))
        .unwrap_or(encoding_rs::WINDOWS_1252)
}
