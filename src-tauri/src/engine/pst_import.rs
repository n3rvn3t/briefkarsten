//! Import einer Outlook-Datendatei (.pst) in ein IMAP-Konto.
//!
//! Die Datei wird in einem eigenen Thread gelesen (die Bibliothek ist nicht `Send`);
//! jede Mail kommt über einen Kanal herüber und wird per APPEND hochgeladen. Alles
//! landet unter einem neuen Ordner „PST-Import <Dateiname>“, die Ordnerstruktur
//! der Datei bleibt darunter erhalten. Am Konto wird sonst nichts verändert.

use super::{err, Engine, Notify, Progress, R};
use mail_core::IncomingConfig;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Ordner der Datei für die Vorschau.
#[derive(Debug, Clone, Serialize)]
pub struct PstFolder {
    pub name: String,
    pub depth: usize,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct PstImported {
    /// Serverpfad des neuen Oberordners.
    pub folder: String,
    pub imported: usize,
    pub failed: usize,
    /// Erste Fehlermeldung, falls etwas nicht ging.
    pub error: Option<String>,
}

enum Event {
    Mail(Vec<String>, mail_pst::Mail),
    Failed(String),
    Done(Result<(), String>),
}

/// Ordnernamen dürfen das Trennzeichen des Servers nicht enthalten.
fn clean_name(name: &str, delim: &str) -> String {
    let n: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let n = if delim.is_empty() { n } else { n.replace(delim, "-") };
    let n = n.trim().trim_matches('.').trim();
    if n.is_empty() { "Ordner".into() } else { n.to_string() }
}

/// „PST-Import Archiv“, bei Bedarf mit Zähler, damit nichts Bestehendes berührt wird.
fn root_name(file: &Path, taken: &dyn Fn(&str) -> bool) -> String {
    let stem = file.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let base = if stem.trim().is_empty() { "PST-Import".to_string() } else { format!("PST-Import {}", stem.trim()) };
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base} ({n})")).find(|c| !taken(c)).unwrap()
}

pub async fn preview(file: PathBuf) -> R<Vec<PstFolder>> {
    tokio::task::spawn_blocking(move || mail_pst::scan(&file))
        .await
        .map_err(err)?
        .map(|list| list.into_iter().map(|f| PstFolder { name: f.path.last().cloned().unwrap_or_default(), depth: f.path.len() - 1, count: f.count }).collect())
        .map_err(|e| e.to_string())
}

impl Engine {
    pub async fn import_pst(&self, account_id: &str, file: PathBuf, notify: &dyn Notify) -> R<PstImported> {
        let account = self.account(account_id)?;
        if !matches!(account.incoming, IncomingConfig::Imap(_)) {
            return Err("Ein PST-Import geht nur in IMAP-Konten, weil die Mails auf dem Server abgelegt werden".into());
        }
        let scan_file = file.clone();
        let total: usize = tokio::task::spawn_blocking(move || mail_pst::scan(&scan_file))
            .await
            .map_err(err)?
            .map_err(|e| e.to_string())?
            .iter()
            .map(|f| f.count)
            .sum();

        // Oberordner auf oberster Ebene anlegen.
        let folders = self.refresh_folders(account_id).await?;
        let delim = folders.iter().find_map(|f| f.delimiter.clone()).unwrap_or_else(|| "/".into());
        let taken = |name: &str| {
            let enc = mail_imap::encode_utf7_imap(name);
            folders.iter().any(|f| f.path == enc || f.name == name)
        };
        let root = root_name(&file, &taken);
        let root_path = self.create_folder(account_id, None, &clean_name(&root, &delim)).await?;

        let progress = |done: usize| notify.progress(Progress { account_id: account_id.into(), folder: root_path.clone(), done, total });
        progress(0);

        // Lesen im eigenen Thread; kleiner Puffer, damit große Dateien nicht im Speicher landen.
        let (tx, mut rx) = tokio::sync::mpsc::channel::<Event>(4);
        std::thread::spawn(move || {
            let r = mail_pst::read(&file, &mut |item| {
                let ev = match item {
                    mail_pst::Item::Mail { folder, mail } => Event::Mail(folder.to_vec(), mail),
                    mail_pst::Item::Failed { error, .. } => Event::Failed(error),
                };
                tx.blocking_send(ev).is_ok()
            });
            let _ = tx.blocking_send(Event::Done(r.map_err(|e| e.to_string())));
        });

        let mut created: HashMap<Vec<String>, String> = HashMap::new();
        let mut out = PstImported { folder: root_path.clone(), imported: 0, failed: 0, error: None };
        let mut done = 0;
        while let Some(ev) = rx.recv().await {
            let (path, mail) = match ev {
                Event::Mail(p, m) => (p, m),
                Event::Failed(e) => {
                    out.failed += 1;
                    out.error.get_or_insert(e);
                    done += 1;
                    progress(done.min(total));
                    continue;
                }
                Event::Done(r) => {
                    if let Err(e) = r {
                        out.error.get_or_insert(e);
                    }
                    break;
                }
            };
            let target = match self.pst_folder(account_id, &root_path, &delim, &path, &mut created).await {
                Ok(t) => t,
                Err(e) => {
                    out.failed += 1;
                    out.error.get_or_insert(e);
                    done += 1;
                    continue;
                }
            };
            let raw = mail.raw;
            let seen = mail.seen;
            let r = self
                .with_backend(account_id, |b| {
                    let (t, r) = (target.clone(), raw.clone());
                    Box::pin(async move { b.append(&t, &r, seen).await })
                })
                .await;
            match r {
                Ok(()) => out.imported += 1,
                Err(e) => {
                    out.failed += 1;
                    out.error.get_or_insert(e);
                }
            }
            done += 1;
            progress(done.min(total));
        }
        progress(total);
        self.refresh_folders(account_id).await?;
        notify.changed(super::Changed { account_id: account_id.into(), folder: None });
        Ok(out)
    }

    /// Serverpfad zum Ordnerpfad der Datei; fehlende Ebenen werden angelegt.
    async fn pst_folder(
        &self,
        account_id: &str,
        root: &str,
        delim: &str,
        path: &[String],
        created: &mut HashMap<Vec<String>, String>,
    ) -> R<String> {
        let mut parent = root.to_string();
        for depth in 1..=path.len() {
            let key = path[..depth].to_vec();
            if let Some(p) = created.get(&key) {
                parent = p.clone();
                continue;
            }
            let leaf = mail_imap::encode_utf7_imap(&clean_name(&path[depth - 1], delim));
            let full = format!("{parent}{delim}{leaf}");
            let f = full.clone();
            self.with_backend(account_id, |b| {
                let f = f.clone();
                Box::pin(async move { b.create_folder(&f).await })
            })
            .await
            .map_err(|e| format!("Ordner „{}“: {e}", path[..depth].join(" › ")))?;
            created.insert(key, full.clone());
            parent = full;
        }
        Ok(parent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(clean_name("Kunden/Alt", "/"), "Kunden-Alt");
        assert_eq!(clean_name("a.b", "."), "a-b");
        assert_eq!(clean_name("  \r\n ", "/"), "Ordner");
        assert_eq!(clean_name("..", "/"), "Ordner");
    }

    #[test]
    fn unique_root() {
        let f = Path::new("/x/Archiv 2019.pst");
        assert_eq!(root_name(f, &|_| false), "PST-Import Archiv 2019");
        let taken = |n: &str| n == "PST-Import Archiv 2019" || n == "PST-Import Archiv 2019 (2)";
        assert_eq!(root_name(f, &taken), "PST-Import Archiv 2019 (3)");
    }
}
