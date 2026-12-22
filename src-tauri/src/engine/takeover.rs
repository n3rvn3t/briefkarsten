//! Übernahme aus einem anderen Briefkarsten (der Testausgabe oder einer anderen Kopie): Konten samt Zugangsdaten und Zwischenspeicher,
//! Kontakte, Termine, Regeln und blockierte Absender. Der alte Datenordner wird nur gelesen.
//! Wo er liegt und wie seine Oberflächen-Einstellungen aussehen, klärt `crate::takeover`.

use super::{err, Engine, R};
use crate::cache;
use mail_auth::secrets::{self, SecretStore};
use mail_core::{Account, IncomingConfig};
use mail_store::Store;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Datenordner eines anderen Briefkarsten.
pub struct Source {
    pub dir: PathBuf,
    pub profile: String,
    pub secrets: Box<dyn SecretStore>,
}

/// Was übernommen wurde; die Oberfläche fasst es in einem Satz zusammen.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub path: String,
    /// Der alte Tresor braucht erst sein Master-Passwort; übernommen ist noch nichts.
    pub locked: bool,
    /// Quelle ist die Testausgabe „Briefkarsten Neu“.
    pub test: bool,
    /// Neu angelegte Konten.
    pub accounts: Vec<Account>,
    /// Adressen neuer Konten, deren Zugangsdaten fehlten: Sie brauchen eine neue Anmeldung.
    pub signed_out: Vec<String>,
    pub contacts: usize,
    pub events: usize,
    /// Mails, die dort im Postausgang geblieben sind.
    pub outbox: usize,
    /// Konten-ID dort → Konten-ID hier, auch für schon vorhandene Konten.
    pub ids: HashMap<String, String>,
    /// Einstellungen der Oberfläche als JSON, wie sie im alten `localStorage` standen.
    pub settings: Option<String>,
}

/// Dasselbe Postfach? Gleiche Adresse oder gleiche Anmeldung am gleichen Server.
fn same_mailbox(a: &Account, b: &Account) -> bool {
    let login = |x: &Account| {
        let (IncomingConfig::Imap(server) | IncomingConfig::Pop3 { server, .. }) = &x.incoming;
        (server.host.trim().to_lowercase(), x.auth.username().trim().to_lowercase())
    };
    a.email.trim().eq_ignore_ascii_case(b.email.trim()) || login(a) == login(b)
}

impl Engine {
    /// Übernimmt alles, was hier noch fehlt. Ein zweiter Aufruf ändert nichts mehr.
    pub fn take_over(&self, source: &Source) -> R<Report> {
        let mut report = Report { path: source.dir.display().to_string(), ..Default::default() };
        for old in crate::accounts::AccountFile::new(&source.dir).load()? {
            let known = self.accounts().into_iter().find(|a| same_mailbox(a, &old));
            let id = match known {
                Some(a) => {
                    if let Err(e) = self.take_rules(source, &old.id, &a.id) {
                        eprintln!("Regeln von {} nicht übernommen: {e}", old.id);
                    }
                    a.id
                }
                None => self.take_account(source, &old, &mut report)?,
            };
            report.ids.insert(old.id, id);
        }
        if let Err(e) = self.take_contacts(source, &mut report) {
            eprintln!("Kontakte und Termine nicht übernommen: {e}");
        }
        let key = mail_auth::safebrowsing::KEY_NAME;
        if let (Ok(None), Ok(Some(value))) = (self.secrets.get(key), source.secrets.get(key)) {
            self.secrets.set(key, &value).map_err(err)?;
        }
        Ok(report)
    }

    fn take_account(&self, source: &Source, old: &Account, report: &mut Report) -> R<String> {
        let mut account = old.clone();
        // Zufällige IDs treffen sich nur, wenn jemand den Datenordner kopiert hat.
        let taken = self.accounts().iter().any(|a| a.id == old.id);
        if taken {
            account.id = super::new_id();
        }
        // Zugangsdaten zuerst: Lässt sich der Schlüsselbund nicht lesen, bricht die Übernahme ab
        // und der nächste Start versucht es noch einmal.
        let password = secrets::load_password(source.secrets.as_ref(), &old.id).map_err(err)?;
        let token = secrets::load_refresh_token(source.secrets.as_ref(), &old.id).map_err(err)?;
        if let Some(p) = &password {
            secrets::store_password(self.secrets.as_ref(), &account.id, p).map_err(err)?;
        }
        if let Some(t) = &token {
            secrets::store_refresh_token(self.secrets.as_ref(), &account.id, t).map_err(err)?;
        }
        if password.is_none() && token.is_none() {
            report.signed_out.push(account.email.clone());
        }
        // Gespeicherte Mails mitnehmen. Scheitert das, lädt der Abgleich sie neu.
        if !taken {
            match self.take_cache(source, &old.id) {
                Ok(outbox) => report.outbox += outbox,
                Err(e) => eprintln!("Zwischenspeicher von {} nicht übernommen: {e}", old.id),
            }
        }
        // Erst jetzt steht das Konto in der Liste: Ein Abbruch vorher hinterlässt kein halbes Konto.
        let mut list = self.accounts.write().unwrap();
        let mut next = list.clone();
        next.push(account.clone());
        self.account_file.save(&next)?;
        *list = next;
        let id = account.id.clone();
        report.accounts.push(account);
        Ok(id)
    }

    /// Datei des Kontos kopieren. Der Postausgang bleibt dort, sonst
    /// gingen wartende und geplante Mails zweimal hinaus. Gibt deren Zahl zurück.
    fn take_cache(&self, source: &Source, id: &str) -> R<usize> {
        let path = source.dir.join("cache").join(cache::account_file(id));
        let Some(key) = secrets::existing_cache_key(source.secrets.as_ref(), &cache::account_key_name(&source.profile, id)).map_err(err)? else {
            return Ok(0);
        };
        if !path.is_file() {
            return Ok(0);
        }
        self.stores.adopt(id, &path, &key)?;
        let db = self.db(id)?;
        let mut db = db.lock().unwrap();
        let waiting = db.outbox().map_err(err)?;
        for item in &waiting {
            db.outbox_remove(item.id).map_err(err)?;
        }
        Ok(waiting.len())
    }

    /// Schon vorhandenes Konto: nur die Regeln, und nur, wenn es hier noch keine gibt.
    fn take_rules(&self, source: &Source, old_id: &str, id: &str) -> R<()> {
        if !self.rules(id)?.is_empty() {
            return Ok(());
        }
        let name = cache::account_key_name(&source.profile, old_id);
        let path = source.dir.join("cache").join(cache::account_file(old_id));
        let Some(key) = secrets::existing_cache_key(source.secrets.as_ref(), &name).map_err(err)? else { return Ok(()) };
        if !path.is_file() {
            return Ok(());
        }
        if let Some(rules) = mail_store::foreign_value(&path, &key, super::rules::KEY).map_err(err)? {
            self.db(id)?.lock().unwrap().set_value(super::rules::KEY, &rules).map_err(err)?;
        }
        Ok(())
    }

    /// Kontakte, Termine und blockierte Absender zusammenführen.
    fn take_contacts(&self, source: &Source, report: &mut Report) -> R<()> {
        let path = source.dir.join("cache").join("local.db");
        let Some(key) = secrets::existing_cache_key(source.secrets.as_ref(), &format!("{}:local", source.profile)).map_err(err)? else {
            return Ok(());
        };
        if !path.is_file() {
            return Ok(());
        }
        let copy = self.stores.temp_copy(&path, &key)?;
        let old = Store::open(&copy.0, &key).map_err(err)?;
        (report.contacts, report.events) = self.stores.local.lock().unwrap().merge_local(&old).map_err(err)?;
        let blocked = old.get_value(super::blocked::KEY).map_err(err)?.and_then(|r| serde_json::from_str::<Vec<String>>(&r).ok()).unwrap_or_default();
        let mut have: HashSet<String> = self.blocked_senders()?.into_iter().collect();
        let before = have.len();
        have.extend(blocked);
        if have.len() > before {
            self.set_blocked_senders(have.into_iter().collect())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::AccountFile;
    use crate::cache::Stores;
    use mail_auth::secrets::MemoryStore;
    use mail_core::{AuthMethod, Contact, Security, ServerConfig};
    use std::path::Path;
    use std::sync::Arc;

    fn account(id: &str, email: &str) -> Account {
        let server = |host: &str| ServerConfig { host: host.into(), port: 993, security: Security::Tls };
        Account {
            id: id.into(),
            display_name: email.into(),
            email: email.into(),
            incoming: IncomingConfig::Imap(server("imap.x.de")),
            outgoing: server("smtp.x.de"),
            auth: AuthMethod::Password { username: email.into() },
            offline_months: 0,
            aliases: Vec::new(),
            trash_days: 0,
            junk_days: 0,
        }
    }

    fn engine(dir: &Path, profile: &str, secrets: Arc<MemoryStore>) -> Engine {
        std::fs::create_dir_all(dir).unwrap();
        Engine::new(Stores::open(dir, profile, secrets.clone()).unwrap(), AccountFile::new(dir), secrets).unwrap()
    }

    /// Alle Dateien samt Inhalt, um zu prüfen, dass dort nichts passiert.
    fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() { out.extend(files(&e.path())) } else { out.push((e.path(), std::fs::read(e.path()).unwrap())) }
        }
        out.sort();
        out
    }

    /// Reicht einen geteilten Speicher als Quelle durch.
    struct Shared(Arc<MemoryStore>);
    impl SecretStore for Shared {
        fn get(&self, name: &str) -> Result<Option<String>, mail_auth::AuthError> {
            self.0.get(name)
        }
        fn set(&self, _: &str, _: &str) -> Result<(), mail_auth::AuthError> {
            panic!("der alte Schlüsselbund darf nicht beschrieben werden")
        }
        fn delete(&self, _: &str) -> Result<(), mail_auth::AuthError> {
            panic!("der alte Schlüsselbund darf nicht beschrieben werden")
        }
    }

    #[test]
    fn uebernimmt_was_fehlt_und_laesst_das_alte_unveraendert() {
        let root = std::env::temp_dir().join(format!("bk-takeover-{}", new_dir()));
        let (old_dir, new_dir) = (root.join("alt"), root.join("neu"));
        let (old_keys, new_keys) = (Arc::new(MemoryStore::default()), Arc::new(MemoryStore::default()));
        let contact = |email: &str| Contact { id: 0, name: String::new(), email: email.into(), phone: String::new(), note: String::new() };
        {
            std::fs::create_dir_all(&old_dir).unwrap();
            AccountFile::new(&old_dir).save(&[account("a1", "eins@x.de"), account("b2", "Zwei@x.de"), account("c3", "drei@x.de")]).unwrap();
            let old = engine(&old_dir, "default", old_keys.clone());
            secrets::store_password(old_keys.as_ref(), "a1", "geheim").unwrap();
            secrets::store_password(old_keys.as_ref(), "b2", "alt").unwrap();
            let db = old.db("a1").unwrap();
            db.lock().unwrap().outbox_add("eins@x.de", &["x@y.de".into()], "Geplant", b"raw", 42).unwrap();
            db.lock().unwrap().set_value(super::super::rules::KEY, "[]").unwrap();
            old.db("b2").unwrap().lock().unwrap().set_value(super::super::rules::KEY, r#"[{"id":"r1","name":"Test","enabled":true}]"#).unwrap();
            old.save_contact(&contact("anna@x.de")).unwrap();
            old.save_contact(&contact("bert@x.de")).unwrap();
            old.set_blocked_senders(vec!["spam@x.de".into()]).unwrap();
        }
        let before = files(&old_dir);

        std::fs::create_dir_all(&new_dir).unwrap();
        AccountFile::new(&new_dir).save(&[account("neu", "zwei@x.de")]).unwrap();
        let new = engine(&new_dir, "portable-1", new_keys.clone());
        secrets::store_password(new_keys.as_ref(), "neu", "neu").unwrap();
        new.save_contact(&contact("ANNA@x.de")).unwrap();
        new.set_blocked_senders(vec!["@werbung.de".into()]).unwrap();
        let source = Source { dir: old_dir.clone(), profile: "default".into(), secrets: Box::new(Shared(old_keys)) };
        let r = new.take_over(&source).unwrap();

        assert_eq!(r.accounts.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), ["a1", "c3"]);
        assert_eq!(r.ids["b2"], "neu", "vorhandenes Konto wird zugeordnet, nicht verdoppelt");
        assert_eq!(r.signed_out, ["drei@x.de"]);
        assert_eq!((r.contacts, r.events, r.outbox), (1, 0, 1));
        assert_eq!(secrets::load_password(new_keys.as_ref(), "a1").unwrap().as_deref(), Some("geheim"));
        assert_eq!(secrets::load_password(new_keys.as_ref(), "neu").unwrap().as_deref(), Some("neu"));
        assert!(new.db("a1").unwrap().lock().unwrap().outbox().unwrap().is_empty(), "geplante Mails gehen nicht doppelt hinaus");
        assert!(new.db("neu").unwrap().lock().unwrap().get_value(super::super::rules::KEY).unwrap().unwrap().contains("Test"));
        assert_eq!(new.blocked_senders().unwrap(), ["@werbung.de", "spam@x.de"]);
        assert!(files(&old_dir) == before, "der alte Datenordner bleibt, wie er war");

        // Noch einmal: nichts doppelt. Und nach einem Neustart sind die Konten da und lesbar.
        let again = new.take_over(&source).unwrap();
        assert!(again.accounts.is_empty());
        assert_eq!((again.contacts, again.ids.len()), (0, 3));
        drop(new);
        let new = engine(&new_dir, "portable-1", new_keys);
        assert_eq!(new.accounts().len(), 3);
        assert!(!new_dir.join("cache/mail-a1.db.defekt").exists(), "Schlüssel passt zur kopierten Datei");
        let _ = std::fs::remove_dir_all(&root);
    }

    fn new_dir() -> String {
        super::super::new_id()
    }
}
