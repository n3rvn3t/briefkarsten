//! Offline-Warteschlange: Gelesen, Markieren, Verschieben und Löschen wirken lokal sofort.
//! Ist der Server nicht erreichbar, merkt sich Briefkarsten die Aktion verschlüsselt im
//! Speicher des Kontos und holt sie vor dem nächsten Abgleich in derselben Reihenfolge nach.

use super::{err, status, Engine, Lane, R};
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

impl Pending {
    /// Ordner, auf dessen Nachrichten-IDs sich die Aktion verlässt.
    fn folder_of_id(&self) -> Option<&str> {
        match self {
            Pending::Seen { folder, .. } | Pending::Flagged { folder, .. } | Pending::Move { folder, .. } | Pending::Delete { folder, .. } => Some(folder),
            Pending::FolderSeen { .. } => None,
        }
    }
}

/// Gemerkte Aktion mit der UIDVALIDITY, unter der ihre Nachrichten-ID galt. Hat der Server
/// den Ordner inzwischen neu nummeriert, träfe die ID eine fremde Mail.
/// Einträge aus älteren Versionen haben keine; sie laufen wie bisher ohne Prüfung.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Queued {
    #[serde(flatten)]
    action: Pending,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    uid_validity: Option<u32>,
}

/// Scheiterte der Befehl, weil keine Verbindung zustande kam (und nicht etwa am Server)?
/// Bei OAuth-Konten scheitert ohne Netz schon das Erneuern des Zugriffstokens.
pub fn is_offline(e: &str) -> bool {
    e.starts_with("Verbindung fehlgeschlagen") || e.starts_with("OAuth2 fehlgeschlagen: Token-Anfrage")
}

/// Hat der Server geantwortet und die Aktion abgelehnt (oder kann das Protokoll sie nicht)?
/// Nur dann ist ein weiterer Versuch zwecklos.
fn is_rejected(e: &str) -> bool {
    status::kind(e) == status::Kind::Server || e.starts_with("Noch nicht implementiert")
}

impl Engine {
    fn pending_key(account_id: &str) -> String {
        format!("{KEY}:{account_id}")
    }

    #[cfg(test)]
    pub fn pending_actions(&self, account_id: &str) -> R<Vec<Pending>> {
        Ok(self.queued(account_id)?.into_iter().map(|q| q.action).collect())
    }

    fn queued(&self, account_id: &str) -> R<Vec<Queued>> {
        let raw = self.stores.local.lock().unwrap().get_value(&Self::pending_key(account_id)).map_err(err)?;
        Ok(raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default())
    }

    fn set_pending(&self, account_id: &str, list: &[Queued]) -> R<()> {
        let json = serde_json::to_string(list).map_err(err)?;
        self.stores.local.lock().unwrap().set_value(&Self::pending_key(account_id), &json).map_err(err)
    }

    /// Ergebnis eines Server-Befehls: ohne Verbindung die Aktion für später merken und
    /// als erledigt melden (lokal ist sie schon wirksam).
    pub(super) fn defer(&self, account_id: &str, action: Pending, result: R<()>) -> R<()> {
        match result {
            Err(e) if is_offline(&e) => {
                let uid_validity = match action.folder_of_id() {
                    Some(f) => self.db(account_id)?.lock().unwrap().sync_state(account_id, f).map_err(err)?.map(|s| s.uid_validity),
                    None => None,
                };
                let _guard = self.pending_lock.lock().unwrap();
                let mut list = self.queued(account_id)?;
                list.push(Queued { action, uid_validity });
                self.set_pending(account_id, &list)
            }
            r => r,
        }
    }

    /// `false`: Der Server hat den Ordner neu nummeriert, die Aktion wurde nicht ausgeführt.
    async fn run_pending(&self, account_id: &str, queued: &Queued) -> R<bool> {
        let (a, validity) = (queued.action.clone(), queued.uid_validity);
        self.with_backend_on(account_id, Lane::Background, None, move |b| {
            let a = a.clone();
            Box::pin(async move {
                if let (Some(old), Some(folder)) = (validity, a.folder_of_id()) {
                    if b.uid_validity(folder).await?.is_some_and(|now| now != old) {
                        return Ok(false);
                    }
                }
                match &a {
                    Pending::Seen { folder, id, on } => b.set_seen(folder, id, *on).await,
                    Pending::Flagged { folder, id, on } => b.set_flagged(folder, id, *on).await,
                    Pending::FolderSeen { folder } => b.mark_folder_seen(folder).await,
                    Pending::Move { folder, id, target } => b.move_message(folder, id, target).await,
                    Pending::Delete { folder, id, trash } => b.delete(folder, id, trash.as_deref()).await,
                }?;
                Ok(true)
            })
        })
        .await
    }

    /// Gemerkte Aktionen der Reihe nach nachholen. Eine Aktion verschwindet erst aus der Liste,
    /// wenn der Server sie ausgeführt oder abgelehnt hat (etwa weil die Mail dort schon weg ist).
    /// Verworfen wird sie auch, wenn der Ordner neu nummeriert wurde; der folgende Abgleich
    /// lädt ihn dann ohnehin neu und zeigt den Stand des Servers.
    /// Bei allem anderen (kein Netz, Anmeldung abgelehnt, Schlüsselbund gesperrt) bleiben sie
    /// für den nächsten Versuch stehen. Gibt die Zahl nachgeholter Aktionen zurück.
    pub async fn replay_pending(&self, account_id: &str) -> R<usize> {
        // Ein gleichzeitiger Abgleich wartet hier, statt schon den alten Stand vom Server zu holen.
        let lock = self.replay_locks.lock().unwrap().entry(account_id.to_string()).or_default().clone();
        let _guard = lock.lock().await;
        let mut done = 0;
        while let Some(queued) = self.queued(account_id)?.into_iter().next() {
            match self.run_pending(account_id, &queued).await {
                Ok(true) => done += 1,
                Ok(false) => {}
                Err(e) if is_rejected(&e) => self.bring_back(account_id, &queued.action).await,
                Err(_) => break,
            }
            // Neue Aktionen kommen nur hinten dazu, vorn steht also noch die eben erledigte.
            let _guard = self.pending_lock.lock().unwrap();
            let mut list = self.queued(account_id)?;
            if list.first() == Some(&queued) {
                list.remove(0);
                self.set_pending(account_id, &list)?;
            }
        }
        Ok(done)
    }

    /// Der Server hat ein gemerktes Verschieben oder Löschen abgelehnt: Liegt die Mail dort noch
    /// im alten Ordner, wird sie auch lokal wieder angezeigt.
    async fn bring_back(&self, account_id: &str, action: &Pending) {
        let (Pending::Move { folder, id, .. } | Pending::Delete { folder, id, .. }) = action else { return };
        self.gone.lock().unwrap().remove(&(account_id.to_string(), folder.clone(), id.clone()));
        let found = self
            .with_backend_on(account_id, Lane::Background, None, |b| {
                let (f, ids) = (folder.clone(), vec![id.clone()]);
                Box::pin(async move { b.fetch_summaries(&f, &ids).await })
            })
            .await;
        if let (Ok(found), Ok(db)) = (found, self.db(account_id)) {
            let _ = db.lock().unwrap().upsert(&found);
        }
    }

    /// Vergisst alle gemerkten Aktionen eines Kontos (beim Entfernen).
    pub(super) fn forget_pending(&self, account_id: &str) -> R<()> {
        let _guard = self.pending_lock.lock().unwrap();
        self.stores.local.lock().unwrap().remove_value(&Self::pending_key(account_id)).map_err(err)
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
        assert!(is_rejected("Protokollfehler: Nachricht nicht mehr auf dem Server"));
        assert!(!is_rejected("Anmeldung fehlgeschlagen: falsches Passwort"));
        assert!(!is_rejected("Kein Passwort im Schlüsselbund gespeichert"));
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

        // Einträge aus älteren Versionen ohne UIDVALIDITY bleiben lesbar.
        let old: Vec<Queued> = serde_json::from_str(&json).unwrap();
        assert_eq!(old[1], Queued { action: list[1].clone(), uid_validity: None });
        let new = vec![Queued { action: list[0].clone(), uid_validity: Some(9) }];
        let back: Vec<Queued> = serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();
        assert_eq!(back, new);
    }
}
