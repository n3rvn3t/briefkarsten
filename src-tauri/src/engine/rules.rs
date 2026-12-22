//! Regeln je Konto: gespeichert verschlüsselt in der Kontodatei, angewendet auf
//! neue Mails im Posteingang (beim Abgleich) oder auf Wunsch auf den ganzen Posteingang.

use super::{err, Engine, R};
use mail_core::rules::{evaluate, Rule};
use mail_core::{FolderRole, MessageSummary};

pub(super) const KEY: &str = "rules";

impl Engine {
    pub fn rules(&self, account_id: &str) -> R<Vec<Rule>> {
        let raw = self.db(account_id)?.lock().unwrap().get_value(KEY).map_err(err)?;
        Ok(raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default())
    }

    pub fn set_rules(&self, account_id: &str, mut rules: Vec<Rule>) -> R<()> {
        let folders = self.folders(account_id)?;
        for (i, r) in rules.iter_mut().enumerate() {
            if r.id.trim().is_empty() {
                r.id = format!("r{}-{i}", chrono::Utc::now().timestamp_millis());
            }
            if !r.move_to.is_empty() && !folders.iter().any(|f| f.path == r.move_to) {
                return Err(format!("Regel „{}“: Der Zielordner existiert nicht mehr", r.name));
            }
            r.category = r.category.trim().to_string();
            if !r.category.is_empty() && !mail_core::valid_keyword(&r.category) {
                return Err(format!("Regel „{}“: Ungültiger Tag", r.name));
            }
        }
        let json = serde_json::to_string(&rules).map_err(err)?;
        self.db(account_id)?.lock().unwrap().set_value(KEY, &json).map_err(err)
    }

    /// Wendet die Regeln auf `messages` (aus `folder`) an. Gibt die Mails zurück,
    /// die danach noch ungelesen im Ordner liegen (für Benachrichtigungen),
    /// und die Zahl der Mails, auf die eine Regel gegriffen hat.
    pub(super) async fn apply_rules(&self, account_id: &str, folder: &str, messages: Vec<MessageSummary>) -> (Vec<MessageSummary>, usize) {
        let rules = self.rules(account_id).unwrap_or_default();
        if rules.iter().all(|r| !r.enabled) {
            return (messages, 0);
        }
        let mut remaining = Vec::new();
        let mut hits = 0;
        for m in messages {
            let o = evaluate(&rules, &m);
            if o.is_empty() {
                remaining.push(m);
                continue;
            }
            hits += 1;
            // Fehler einzelner Aktionen brechen den Abgleich nicht ab.
            if o.mark_read && !m.seen {
                let _ = self.set_seen(account_id, folder, &m.id, true).await;
            }
            if o.flag && !m.flagged {
                let _ = self.set_flagged(account_id, folder, &m.id, true).await;
            }
            for k in o.categories.iter().filter(|k| !m.keywords.iter().any(|x| x.eq_ignore_ascii_case(k))) {
                let _ = self.set_keyword(account_id, folder, &m.id, k, true).await;
            }
            let moved = match o.move_to.as_deref() {
                Some(t) if t != folder => self.move_message(account_id, folder, &m.id, t).await.is_ok(),
                _ => false,
            };
            if !moved && !o.mark_read {
                remaining.push(m);
            }
        }
        (remaining, hits)
    }

    /// „Regeln jetzt anwenden“: auf alle Mails im Posteingang. Anzahl betroffener Mails.
    pub async fn run_rules(&self, account_id: &str) -> R<usize> {
        let inbox = self.folders(account_id)?.into_iter().find(|f| f.role == FolderRole::Inbox).ok_or("Kein Posteingang gefunden")?;
        let all = self.messages(account_id, &inbox.path, 0, u32::MAX)?;
        let (_, hits) = self.apply_rules(account_id, &inbox.path, all).await;
        Ok(hits)
    }
}
