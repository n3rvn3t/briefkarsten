//! Windows: die eingebaute Rechtschreibprüfung (`ISpellChecker`). Welche Sprachen es gibt, hängt
//! von den installierten Sprachpaketen ab.

use crate::{Loaded, Speller};
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

struct Checker(ISpellChecker);

impl Speller for Checker {
    fn knows(&self, word: &str) -> bool {
        let mut error = None;
        // SAFETY: gültige Schnittstelle, `error` lebt über den Aufruf hinaus. Lässt sich ein Wort
        // nicht prüfen, gilt es als richtig.
        unsafe { self.0.Check(&HSTRING::from(word)).map_or(true, |errors| errors.Next(&mut error) != S_OK || error.is_none()) }
    }

    fn suggest(&self, word: &str) -> Vec<String> {
        let mut out = Vec::new();
        // SAFETY: Jede gelieferte Zeichenkette gehört uns und wird genau einmal freigegeben.
        unsafe {
            let Ok(list) = self.0.Suggest(&HSTRING::from(word)) else { return out };
            loop {
                let mut item = [PWSTR::null()];
                if list.Next(&mut item, None) != S_OK || item[0].is_null() {
                    break;
                }
                out.extend(item[0].to_string().ok());
                CoTaskMemFree(Some(item[0].as_ptr().cast()));
            }
        }
        // Windows liefert ein richtig geschriebenes Wort als einzigen Vorschlag zurück.
        out.retain(|s| s != word);
        out
    }
}

pub fn load() -> Loaded {
    // SAFETY: läuft nur auf dem Thread der Rechtschreibprüfung, der bis zum Programmende lebt.
    let factory: ISpellCheckerFactory = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        match CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) {
            Ok(f) => f,
            Err(_) => return Vec::new(),
        }
    };
    crate::load_with(|tag| unsafe {
        let tag = HSTRING::from(tag);
        let has = factory.IsSupported(&tag).is_ok_and(|b| b.as_bool());
        let checker = has.then(|| factory.CreateSpellChecker(&tag).ok()).flatten()?;
        Some(Box::new(Checker(checker)) as Box<dyn Speller>)
    })
}
