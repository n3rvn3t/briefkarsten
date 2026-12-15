//! Offline-Warteschlange: Gelesen, Markieren, Verschieben und Löschen wirken lokal sofort.
//! Ist der Server nicht erreichbar, merkt sich Briefkarsten die Aktion verschlüsselt im
//! Speicher des Kontos und holt sie vor dem nächsten Abgleich in derselben Reihenfolge nach.

use super::{err, Engine, Lane, R};
use serde::{Deserialize, Serialize};

const KEY: &str = "pending_actions";

/// Eine Aktion, die der Server noch nicht kennt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Pending {
    Seen { folder: String, id: String, on: bool },
    Flagged { folder: String, id: String, on: bool },
    FolderSeen { folder: String },
    Move { folder: String, id: String, target: String },
    Delete { folder: String, id: String, trash: Option<String> },
}

/// Scheiterte der Befehl, weil keine Verbindung zustande kam (und nicht etwa am Server)?
/// Bei OAuth-Konten scheitert ohne Netz schon das Erneuern des Zugriffstokens.
pub fn is_offline(e: &str) -> bool {
    e.starts_with("Verbindung fehlgeschlagen") || e.starts_with("OAuth2 fehlgeschlagen: Token-Anfrage")
}

impl Engine {
    fn pending_key(account_id: &str) -> String {
        format!("{KEY}:{account_id}")
    }

    pub fn pending_actions(&self, account_id: &str) -> R<Vec<Pending>> {
        let raw = self.stores.local.lock().unwrap().get_value(&Self::pending_key(account_id)).map_err(err)?;
        Ok(raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default())
    }

    fn set_pending(&self, account_id: &str, list: &[Pending]) -> R<()> {
        let json = serde_json::to_string(list).map_err(err)?;
        self.stores.local.lock().unwrap().set_value(&Self::pending_key(account_id), &json).map_err(err)
    }

    /// Ergebnis eines Server-Befehls: ohne Verbindung die Aktion für später merken und
    /// als erledigt melden (lokal ist sie schon wirksam).
    pub(super) fn defer(&self, account_id: &str, action: Pending, result: R<()>) -> R<()> {
        match result {
            Err(e) if is_offline(&e) => {
                let _guard = self.pending_lock.lock().unwrap();
                let mut list = self.pending_actions(account_id)?;
                list.push(action);
                self.set_pending(account_id, &list)
            }
            r => r,
        }
    }

    async fn run_pending(&self, account_id: &str, action: &Pending) -> R<()> {
        let a = action.clone();
        self.with_backend_on(account_id, Lane::Background, None, move |b| {
            let a = a.clone();
            Box::pin(async move {
                match &a {
                    Pending::Seen { folder, id, on } => b.set_seen(folder, id, *on).await,
                    Pending::Flagged { folder, id, on } => b.set_flagged(folder, id, *on).await,
                    Pending::FolderSeen { folder } => b.mark_folder_seen(folder).await,
                    Pending::Move { folder, id, target } => b.move_message(folder, id, target).await,
                    Pending::Delete { folder, id, trash } => b.delete(folder, id, trash.as_deref()).await,
                }
            })
        })
        .await
    }

    /// Gemerkte Aktionen nachholen. Bricht ab, sobald wieder keine Verbindung besteht;
    /// Aktionen, die der Server ablehnt (etwa weil die Mail dort schon weg ist), entfallen.
    /// Gibt die Zahl nachgeholter Aktionen zurück.
    pub async fn replay_pending(&self, account_id: &str) -> R<usize> {
        // Liste sofort leeren, damit ein gleichzeitiger Abgleich nichts doppelt sendet.
        let list = {
            let _guard = self.pending_lock.lock().unwrap();
            let list = self.pending_actions(account_id)?;
            if list.is_empty() {
                return Ok(0);
            }
            self.set_pending(account_id, &[])?;
            list
        };
        let mut done = 0;
        let mut rest = Vec::new();
        for (i, action) in list.iter().enumerate() {
            match self.run_pending(account_id, action).await {
                Err(e) if is_offline(&e) => {
                    rest = list[i..].to_vec();
                    break;
                }
                Ok(()) => done += 1,
                Err(_) => {}
            }
        }
        if !rest.is_empty() {
            // Übrige vor die inzwischen neu gemerkten stellen, Reihenfolge bleibt erhalten.
            let _guard = self.pending_lock.lock().unwrap();
            rest.extend(self.pending_actions(account_id)?);
            self.set_pending(account_id, &rest)?;
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_errors() {
        assert!(is_offline("Verbindung fehlgeschlagen: Zeitüberschreitung bei imap.example.org:993"));
        assert!(is_offline("OAuth2 fehlgeschlagen: Token-Anfrage: error sending request"));
        assert!(!is_offline("Protokollfehler: Nachricht nicht mehr auf dem Server"));
        assert!(!is_offline("Anmeldung fehlgeschlagen: falsches Passwort"));
    }

    #[test]
    fn pending_roundtrip() {
        let list = vec![
            Pending::Seen { folder: "INBOX".into(), id: "7".into(), on: true },
            Pending::Delete { folder: "INBOX".into(), id: "8".into(), trash: Some("Trash".into()) },
        ];
        let json = serde_json::to_string(&list).unwrap();
        assert!(json.contains("\"op\":\"seen\""));
        let back: Vec<Pending> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, list);
    }
}
