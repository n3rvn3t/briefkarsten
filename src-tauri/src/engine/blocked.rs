//! Blockierte Absender: gilt für alle Konten. Neue Mails einer blockierten Adresse
//! (oder Domain, Eintrag mit „@“ vorn) landen beim Abgleich gelesen im Junk-Ordner
//! und lösen keine Benachrichtigung aus. Die Liste liegt verschlüsselt im lokalen Speicher.

use super::{err, Engine, R};
use mail_core::{FolderRole, MessageSummary};

pub(super) const KEY: &str = "blocked_senders";

/// Eintrag vereinheitlichen: Adresse oder `@domain`, klein geschrieben. `None` bei Unsinn.
pub fn normalize(entry: &str) -> Option<String> {
    let e = entry.trim().trim_matches(|c| c == '<' || c == '>').to_lowercase();
    let (local, domain) = e.rsplit_once('@')?;
    let ok_domain = domain.contains('.') && !domain.starts_with('.') && domain.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-');
    if !ok_domain || local.contains(char::is_whitespace) {
        return None;
    }
    Some(e)
}

/// Trifft die Liste diese Absenderadresse?
pub fn matches(list: &[String], email: &str) -> bool {
    let e = email.trim().to_lowercase();
    let domain = e.rsplit_once('@').map(|(_, d)| format!("@{d}"));
    list.iter().any(|b| *b == e || Some(b) == domain.as_ref())
}

impl Engine {
    pub fn blocked_senders(&self) -> R<Vec<String>> {
        let raw = self.stores.local.lock().unwrap().get_value(KEY).map_err(err)?;
        Ok(raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default())
    }

    pub fn set_blocked_senders(&self, list: Vec<String>) -> R<Vec<String>> {
        let mut clean: Vec<String> = list.iter().filter_map(|e| normalize(e)).collect();
        clean.sort();
        clean.dedup();
        let json = serde_json::to_string(&clean).map_err(err)?;
        self.stores.local.lock().unwrap().set_value(KEY, &json).map_err(err)?;
        Ok(clean)
    }

    /// Absender blockieren und vorhandene Mails von ihm aus allen Posteingängen in den
    /// jeweiligen Junk-Ordner verschieben. Gibt die Zahl verschobener Mails zurück.
    pub async fn block_sender(&self, entry: &str) -> R<usize> {
        let e = normalize(entry).ok_or("Keine gültige Adresse")?;
        let mut list = self.blocked_senders()?;
        list.push(e.clone());
        let list = self.set_blocked_senders(list)?;
        let mut moved = 0;
        for acc in self.accounts() {
            let Ok(folders) = self.folders(&acc.id) else { continue };
            let Some(inbox) = folders.iter().find(|f| f.role == FolderRole::Inbox) else { continue };
            let Ok(all) = self.messages(&acc.id, &inbox.path, 0, u32::MAX) else { continue };
            let hits: Vec<MessageSummary> = all.into_iter().filter(|m| matches(&list, &m.from.email)).collect();
            let (_, n) = self.apply_blocked(&acc.id, &inbox.path, hits).await;
            moved += n;
        }
        Ok(moved)
    }

    /// Blockierte Mails aus `messages` gelesen in den Junk-Ordner verschieben (ohne Junk-Ordner
    /// nur als gelesen markieren). Gibt die übrigen Mails und die Zahl der blockierten zurück.
    pub(super) async fn apply_blocked(&self, account_id: &str, folder: &str, messages: Vec<MessageSummary>) -> (Vec<MessageSummary>, usize) {
        let list = self.blocked_senders().unwrap_or_default();
        if list.is_empty() {
            return (messages, 0);
        }
        let junk = self.folders(account_id).ok().and_then(|f| f.into_iter().find(|f| f.role == FolderRole::Junk)).map(|f| f.path);
        let mut rest = Vec::new();
        let mut n = 0;
        for m in messages {
            if !matches(&list, &m.from.email) {
                rest.push(m);
                continue;
            }
            n += 1;
            if !m.seen {
                let _ = self.set_seen(account_id, folder, &m.id, true).await;
            }
            if let Some(j) = junk.as_deref().filter(|j| *j != folder) {
                let _ = self.move_message(account_id, folder, &m.id, j).await;
            }
        }
        (rest, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eintraege_und_treffer() {
        assert_eq!(normalize(" <Spam@Example.COM> ").as_deref(), Some("spam@example.com"));
        assert_eq!(normalize("@werbung.de").as_deref(), Some("@werbung.de"));
        assert_eq!(normalize("kein-at"), None);
        assert_eq!(normalize("a@b"), None);
        let list = vec!["spam@example.com".to_string(), "@werbung.de".to_string()];
        assert!(matches(&list, "SPAM@example.com"));
        assert!(matches(&list, "info@werbung.de"));
        assert!(!matches(&list, "info@news.werbung.de"));
        assert!(!matches(&list, "anna@example.com"));
    }
}
