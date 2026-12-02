//! Wiedervorlage: Mail bis zu einem Zeitpunkt in den Ordner „Wiedervorlage“
//! verschieben und danach zurückholen. Gemerkt wird nur die Message-ID samt
//! Herkunft und Zeitpunkt, verschlüsselt in der Kontodatei.

use super::{err, Changed, Engine, Notify, R};
use mail_core::FolderRole;
use serde::{Deserialize, Serialize};

const KEY: &str = "snoozed";
pub const FOLDER: &str = "Wiedervorlage";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snoozed {
    pub message_id: String,
    /// Ordner, in den die Mail zurückkommt.
    pub origin: String,
    /// Unix-Zeit in Sekunden.
    pub until: i64,
    #[serde(default)]
    pub subject: String,
}

/// Teilt in fällige und noch wartende Einträge.
fn split_due(list: Vec<Snoozed>, now: i64) -> (Vec<Snoozed>, Vec<Snoozed>) {
    list.into_iter().partition(|s| s.until <= now)
}

impl Engine {
    pub fn snoozed(&self, account_id: &str) -> R<Vec<Snoozed>> {
        let raw = self.db(account_id)?.lock().unwrap().get_value(KEY).map_err(err)?;
        Ok(raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default())
    }

    fn save_snoozed(&self, account_id: &str, list: &[Snoozed]) -> R<()> {
        let json = serde_json::to_string(list).map_err(err)?;
        self.db(account_id)?.lock().unwrap().set_value(KEY, &json).map_err(err)
    }

    /// Ordner „Wiedervorlage“ auf oberster Ebene, bei Bedarf angelegt.
    async fn snooze_folder(&self, account_id: &str) -> R<String> {
        let existing = self.folders(account_id)?.into_iter().find(|f| f.name == FOLDER);
        match existing {
            Some(f) => Ok(f.path),
            None => self.create_folder(account_id, None, FOLDER).await,
        }
    }

    /// Legt eine Mail bis `until` (Unix-Sekunden) zur Wiedervorlage.
    pub async fn snooze(&self, account_id: &str, folder: &str, id: &str, until: i64) -> R<String> {
        if until <= chrono::Utc::now().timestamp() {
            return Err("Der Zeitpunkt liegt in der Vergangenheit".into());
        }
        let target = self.snooze_folder(account_id).await?;
        if folder == target {
            return Err("Die Nachricht liegt schon in der Wiedervorlage".into());
        }
        let info = self.undo_info(account_id, folder, id, &target).await.ok_or("Ohne Message-ID lässt sich diese Nachricht nicht zurückholen")?;
        let subject = self.db(account_id)?.lock().unwrap().summary(account_id, folder, id).ok().flatten().map(|m| m.subject).unwrap_or_default();
        self.move_message(account_id, folder, id, &target).await?;
        let mut list = self.snoozed(account_id)?;
        list.retain(|s| s.message_id != info.message_id);
        list.push(Snoozed { message_id: info.message_id, origin: folder.into(), until, subject });
        self.save_snoozed(account_id, &list)?;
        Ok(target)
    }

    /// Für die Liste im Ordner „Wiedervorlage“: Nachrichten-ID → Zeitpunkt der Wiedervorlage.
    /// Die Message-ID kommt aus dem lokal gespeicherten Inhalt, sonst per Suche auf dem Server.
    pub async fn snooze_labels(&self, account_id: &str, folder: &str) -> R<Vec<(String, i64)>> {
        let list = self.snoozed(account_id)?;
        if list.is_empty() || !self.folders(account_id)?.iter().any(|f| f.name == FOLDER && f.path == folder) {
            return Ok(Vec::new());
        }
        let by_mid: std::collections::HashMap<&str, i64> = list.iter().map(|s| (s.message_id.as_str(), s.until)).collect();
        let summaries = self.db(account_id)?.lock().unwrap().list(account_id, folder, 500, 0).map_err(err)?;
        let mut out = Vec::new();
        let mut found = std::collections::HashSet::new();
        for m in &summaries {
            let raw = self.db(account_id)?.lock().unwrap().body(account_id, folder, &m.id).ok().flatten();
            if let Some(mid) = raw.as_deref().and_then(mail_core::parse::message_id) {
                if let Some(&until) = by_mid.get(mid.as_str()) {
                    out.push((m.id.clone(), until));
                    found.insert(mid);
                }
            }
        }
        // Noch nicht geladene Inhalte: einzeln auf dem Server suchen (die Wiedervorlage ist meist klein).
        for s in list.iter().filter(|s| !found.contains(&s.message_id)) {
            let (f, mid) = (folder.to_string(), s.message_id.clone());
            let ids = self
                .with_backend(account_id, |b| {
                    let (f, mid) = (f.clone(), mid.clone());
                    Box::pin(async move { b.find_by_header(&f, "Message-ID", &mid).await })
                })
                .await
                .unwrap_or_default();
            out.extend(ids.into_iter().map(|id| (id, s.until)));
        }
        Ok(out)
    }

    /// Holt fällige Mails zurück. Fehlt eine (von Hand verschoben), wird sie vergessen.
    pub async fn wake_snoozed(&self, account_id: &str, notify: &dyn Notify) -> R<usize> {
        let (due, mut waiting) = split_due(self.snoozed(account_id)?, chrono::Utc::now().timestamp());
        if due.is_empty() {
            return Ok(0);
        }
        let folders = self.folders(account_id)?;
        let Some(source) = folders.iter().find(|f| f.name == FOLDER).map(|f| f.path.clone()) else {
            self.save_snoozed(account_id, &waiting)?;
            return Ok(0);
        };
        let inbox = folders.iter().find(|f| f.role == FolderRole::Inbox).map(|f| f.path.clone());
        let mut back = 0;
        for s in due {
            let (src, mid) = (source.clone(), s.message_id.clone());
            let found = self
                .with_backend(account_id, |b| {
                    let (src, mid) = (src.clone(), mid.clone());
                    Box::pin(async move { b.find_by_header(&src, "Message-ID", &mid).await })
                })
                .await;
            let ids = match found {
                Ok(ids) => ids,
                Err(e) => {
                    // Verbindung weg: später erneut versuchen.
                    waiting.push(s);
                    notify.error(account_id, &format!("Wiedervorlage: {e}"));
                    continue;
                }
            };
            let Some(id) = ids.last() else { continue };
            let target = if folders.iter().any(|f| f.path == s.origin) { s.origin.clone() } else { inbox.clone().unwrap_or(s.origin.clone()) };
            match self.move_message(account_id, &source, id, &target).await {
                Ok(()) => back += 1,
                Err(e) => {
                    waiting.push(s);
                    notify.error(account_id, &format!("Wiedervorlage: {e}"));
                }
            }
        }
        self.save_snoozed(account_id, &waiting)?;
        if back > 0 {
            notify.changed(Changed { account_id: account_id.into(), folder: None });
        }
        Ok(back)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_split() {
        let s = |until| Snoozed { message_id: format!("m{until}"), origin: "INBOX".into(), until, subject: String::new() };
        let (due, wait) = split_due(vec![s(5), s(10), s(20)], 10);
        assert_eq!(due.iter().map(|x| x.until).collect::<Vec<_>>(), [5, 10]);
        assert_eq!(wait.len(), 1);
    }

    #[test]
    fn old_json_without_subject() {
        let v: Vec<Snoozed> = serde_json::from_str(r#"[{"message_id":"a","origin":"INBOX","until":1}]"#).unwrap();
        assert_eq!(v[0].subject, "");
    }
}
