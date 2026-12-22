//! Integrationstest gegen einen echten IMAP-Server.
//!
//! Läuft nur, wenn `BRIEFKARSTEN_TEST_IMAP` gesetzt ist, Format:
//! `host:port:tls|starttls:benutzer:passwort`, z. B.
//! `BRIEFKARSTEN_TEST_IMAP=localhost:993:tls:tobi@example.org:geheim123 cargo test -p mail-imap`.
//! Der Server muss mindestens eine Nachricht im Posteingang haben.

use mail_core::*;
use mail_imap::ImapBackend;

/// Die Tests teilen sich ein Postfach; nacheinander laufen lassen.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn setup() -> Option<(Account, Credentials, Security)> {
    let spec = std::env::var("BRIEFKARSTEN_TEST_IMAP").ok()?;
    let mut p = spec.splitn(5, ':');
    let (host, port, sec, user, pass) = (p.next()?, p.next()?, p.next()?, p.next()?, p.next()?);
    let security = if sec == "starttls" { Security::StartTls } else { Security::Tls };
    let server = ServerConfig { host: host.into(), port: port.parse().ok()?, security };
    let account = Account {
        id: "test".into(),
        display_name: "Test".into(),
        email: user.into(),
        incoming: IncomingConfig::Imap(server.clone()),
        outgoing: server,
        auth: AuthMethod::Password { username: user.into() },
        offline_months: 0,
        aliases: Vec::new(),
        trash_days: 0,
        junk_days: 0,
    };
    Some((account, Credentials::Password { username: user.into(), password: pass.into() }, security))
}

#[tokio::test]
async fn sync_roundtrip() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.expect("Verbindung");

    let folders = imap.list_folders().await.expect("Ordner");
    let inbox = folders.iter().find(|f| f.role == FolderRole::Inbox).expect("Posteingang");
    assert!(inbox.total > 0);

    let first = imap.sync_folder(&inbox.path, None).await.expect("Erstabgleich");
    assert!(first.reset);
    assert_eq!(first.new_messages.len() as u32, inbox.total, "offline_months 0 lädt alles");
    let state = first.state.unwrap();
    assert_eq!(imap.uid_validity(&inbox.path).await.unwrap(), Some(state.uid_validity));

    // Zweiter Abgleich ohne Änderungen: nichts Neues, alle Flags bekannt.
    let second = imap.sync_folder(&inbox.path, Some(state)).await.expect("Folgeabgleich");
    assert!(!second.reset);
    assert!(second.new_messages.is_empty());
    assert_eq!(second.present_ids.len(), first.new_messages.len());

    // Gelesen-Status umschalten und zurücksetzen.
    let m = &first.new_messages[0];
    imap.set_seen(&inbox.path, &m.id, !m.seen).await.unwrap();
    let third = imap.sync_folder(&inbox.path, Some(state)).await.unwrap();
    let upd = third.flag_updates.iter().find(|u| u.id == m.id).unwrap();
    assert_eq!(upd.seen, !m.seen);
    imap.set_seen(&inbox.path, &m.id, m.seen).await.unwrap();

    let raw = imap.fetch_raw(&inbox.path, &m.id).await.expect("Nachricht laden");
    let body = mail_core::parse::parse_body(&raw).unwrap();
    assert!(body.text_body.is_some());

    // Abweichende UIDVALIDITY erzwingt einen vollständigen Neuabgleich.
    let stale = FolderSyncState { uid_validity: state.uid_validity.wrapping_add(1), last_uid: state.last_uid };
    assert!(imap.sync_folder(&inbox.path, Some(stale)).await.unwrap().reset);

    // APPEND in „Gesendet“ und beim nächsten Abgleich wiederfinden.
    let sent = folders.iter().find(|f| f.role == FolderRole::Sent).expect("Gesendet-Ordner");
    let before = imap.sync_folder(&sent.path, None).await.unwrap();
    let marker = format!("Append-Test {}", std::process::id());
    let raw = format!("From: a@example.org\r\nTo: b@example.org\r\nSubject: {marker}\r\n\r\nHallo\r\n");
    imap.append(&sent.path, raw.as_bytes(), true).await.expect("APPEND");
    let after = imap.sync_folder(&sent.path, before.state).await.unwrap();
    let new = after.new_messages.iter().find(|m| m.subject == marker).expect("abgelegte Nachricht");
    assert!(new.seen);

    imap.disconnect().await.unwrap();
}

#[tokio::test]
async fn wrong_password_is_auth_error() {
    let Some((account, creds, _)) = setup() else { return };
    let Credentials::Password { username, .. } = creds else { return };
    let mut imap = ImapBackend::new(account, Credentials::Password { username, password: "falsch".into() });
    assert!(matches!(imap.connect().await, Err(MailError::Auth(_))));
}

/// XOAUTH2 mit einem Zugriffstoken. Läuft nur mit
/// `BRIEFKARSTEN_TEST_IMAP_OAUTH=host:port:tls|starttls:benutzer:gültiges-token`.
#[tokio::test]
async fn xoauth2_login() {
    let Ok(spec) = std::env::var("BRIEFKARSTEN_TEST_IMAP_OAUTH") else { return };
    let p: Vec<&str> = spec.splitn(5, ':').collect();
    let [host, port, sec, user, token] = p.as_slice() else { panic!("Format: host:port:tls:benutzer:token") };
    let security = if *sec == "starttls" { Security::StartTls } else { Security::Tls };
    let server = ServerConfig { host: host.to_string(), port: port.parse().unwrap(), security };
    let account = Account {
        id: "oauth".into(),
        display_name: "OAuth".into(),
        email: user.to_string(),
        incoming: IncomingConfig::Imap(server.clone()),
        outgoing: server,
        auth: AuthMethod::OAuth2 { provider: OAuthProvider::Google, username: user.to_string() },
        offline_months: 0,
        aliases: Vec::new(),
        trash_days: 0,
        junk_days: 0,
    };
    let creds = |t: &str| Credentials::OAuth2 { username: user.to_string(), access_token: t.to_string() };

    let mut imap = ImapBackend::new(account.clone(), creds(token));
    imap.connect().await.expect("XOAUTH2-Anmeldung");
    assert!(!imap.list_folders().await.unwrap().is_empty());
    imap.disconnect().await.unwrap();

    // Abgelaufenes Token: Anmeldefehler, danach mit neuem Token klappt es auf demselben Objekt.
    let mut imap = ImapBackend::new(account, creds("ABGELAUFEN"));
    assert!(matches!(imap.connect().await, Err(MailError::Auth(_))));
    imap.set_credentials(creds(token));
    imap.connect().await.expect("Anmeldung nach Token-Erneuerung");
}

/// Kennzeichnen, in den Papierkorb verschieben und dort endgültig löschen.
#[tokio::test]
async fn flag_and_delete() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.expect("Verbindung");
    let folders = imap.list_folders().await.unwrap();
    let inbox = folders.iter().find(|f| f.role == FolderRole::Inbox).unwrap().path.clone();
    let trash = folders.iter().find(|f| f.role == FolderRole::Trash).expect("Papierkorb").path.clone();

    let marker = format!("Loeschtest {}", std::process::id());
    let raw = format!("From: a@example.org\r\nTo: b@example.org\r\nSubject: {marker}\r\n\r\nweg damit\r\n");
    imap.append(&inbox, raw.as_bytes(), false).await.unwrap();
    let find = |sync: &FolderSync| sync.new_messages.iter().find(|m| m.subject == marker).map(|m| m.id.clone());

    let s = imap.sync_folder(&inbox, None).await.unwrap();
    let id = find(&s).expect("neue Nachricht im Posteingang");
    imap.set_flagged(&inbox, &id, true).await.unwrap();
    let s2 = imap.sync_folder(&inbox, s.state).await.unwrap();
    assert!(s2.flag_updates.iter().any(|u| u.id == id && u.flagged));

    imap.delete(&inbox, &id, Some(&trash)).await.unwrap();
    let s3 = imap.sync_folder(&inbox, s.state).await.unwrap();
    assert!(!s3.present_ids.contains(&id), "aus dem Posteingang verschwunden");

    let t = imap.sync_folder(&trash, None).await.unwrap();
    let tid = find(&t).expect("im Papierkorb");
    imap.delete(&trash, &tid, Some(&trash)).await.unwrap();
    let t2 = imap.sync_folder(&trash, t.state).await.unwrap();
    assert!(!t2.present_ids.contains(&tid), "endgültig gelöscht");
}

/// IDLE meldet eine neu abgelegte Nachricht.
#[tokio::test]
async fn idle_sees_new_mail() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut watcher = ImapBackend::new(account.clone(), creds.clone());
    let mut writer = ImapBackend::new(account, creds);
    writer.connect().await.unwrap();
    // Eigener Ordner, damit parallel laufende Tests im Posteingang nicht stören.
    let inbox = "Drafts".to_string();
    // Ohne Änderung läuft die Wartezeit ab.
    assert!(!watcher.idle(&inbox, std::time::Duration::from_secs(1)).await.unwrap());
    let waiting = tokio::spawn(async move { watcher.idle(&inbox, std::time::Duration::from_secs(20)).await });
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    writer.append("Drafts", b"From: a@example.org\r\nSubject: IDLE-Test\r\n\r\nhallo\r\n", true).await.unwrap();
    let started = std::time::Instant::now();
    assert!(waiting.await.unwrap().unwrap(), "IDLE hat die neue Nachricht gemeldet");
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

/// Volltextsuche auf dem Server, auch mit Umlauten.
#[tokio::test]
async fn server_search() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let marker = format!("Suchwort{}", std::process::id());
    let raw = format!("From: s@example.org\r\nSubject: Prüfung {marker}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nÄpfel und Birnen\r\n");
    imap.append("INBOX", raw.as_bytes(), true).await.unwrap();
    let hits = imap.search("INBOX", &marker, 50).await.unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].subject.contains("Prüfung"));
    let umlaut = imap.search("INBOX", "Äpfel", 50).await.unwrap();
    assert!(umlaut.iter().any(|m| m.id == hits[0].id), "Suche mit Umlaut im Text");
    assert!(imap.search("INBOX", "gibtesnicht-xyz-123", 50).await.unwrap().is_empty());
}

/// Ordner anlegen, Nachricht kopieren und verschieben, Ordner umbenennen und löschen.
#[tokio::test]
async fn move_copy_and_folders() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let pid = std::process::id();
    let (a, b, c) = (format!("Test-A-{pid}"), format!("Test-B-{pid}"), format!("Test-Ä-{pid}"));
    let a_utf7 = a.clone();
    imap.create_folder(&a).await.unwrap();
    imap.create_folder(&b).await.unwrap();
    let names: Vec<String> = imap.list_folders().await.unwrap().into_iter().map(|f| f.path).collect();
    assert!(names.contains(&a) && names.contains(&b), "Ordner angelegt: {names:?}");

    imap.append(&a, b"From: m@example.org\r\nSubject: Umzug\r\n\r\nx\r\n", false).await.unwrap();
    let s = imap.sync_folder(&a, None).await.unwrap();
    let id = s.new_messages[0].id.clone();
    imap.copy_message(&a, &id, &b).await.unwrap();
    imap.move_message(&a, &id, &b).await.unwrap();
    assert!(imap.sync_folder(&a, None).await.unwrap().new_messages.is_empty(), "aus A verschoben");
    assert_eq!(imap.sync_folder(&b, None).await.unwrap().new_messages.len(), 2, "Kopie und verschobene in B");

    // Umbenennen in einen Namen mit Umlaut (modified UTF-7 auf dem Draht).
    let c_wire = mail_imap::encode_utf7_imap(&c);
    imap.rename_folder(&b, &c_wire).await.unwrap();
    let folders = imap.list_folders().await.unwrap();
    let renamed = folders.iter().find(|f| f.path == c_wire).expect("umbenannt");
    assert_eq!(renamed.name, c);
    assert!(!folders.iter().any(|f| f.path == b));

    imap.delete_folder(&a_utf7).await.unwrap();
    imap.delete_folder(&c_wire).await.unwrap();
    let left: Vec<String> = imap.list_folders().await.unwrap().into_iter().map(|f| f.path).collect();
    assert!(!left.contains(&a) && !left.contains(&c_wire));
}

/// Entwurf speichern, ersetzen und verwerfen; wiedererkannt an der Kopfzeile.
#[tokio::test]
async fn drafts_replace_and_discard() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let id = format!("test-{}", std::process::id());
    let raw = |v: u32| format!("X-Briefkarsten-Draft: {id}\r\nFrom: t@example.org\r\nSubject: Entwurf {v}\r\n\r\nFassung {v}\r\n");

    imap.store_draft("Drafts", raw(1).as_bytes(), &[]).await.unwrap();
    let first = imap.find_by_header("Drafts", "X-Briefkarsten-Draft", &id).await.unwrap();
    assert_eq!(first.len(), 1);

    imap.store_draft("Drafts", raw(2).as_bytes(), &first).await.unwrap();
    let second = imap.find_by_header("Drafts", "X-Briefkarsten-Draft", &id).await.unwrap();
    assert_eq!(second.len(), 1, "alte Fassung ersetzt");
    assert_ne!(second, first);
    let body = String::from_utf8(imap.fetch_raw("Drafts", &second[0]).await.unwrap()).unwrap();
    assert!(body.contains("Fassung 2"));
    let s = imap.sync_folder("Drafts", None).await.unwrap();
    assert!(s.new_messages.iter().any(|m| m.id == second[0] && m.seen));

    imap.expunge("Drafts", &second).await.unwrap();
    assert!(imap.find_by_header("Drafts", "X-Briefkarsten-Draft", &id).await.unwrap().is_empty());
    assert!(imap.find_by_header("Drafts", "X-Briefkarsten-Draft", "gibt-es-nicht").await.unwrap().is_empty());
}

/// Wie im Editor: mehrere Fassungen nacheinander, am Ende verworfen. Der Server muss die eigene
/// Kopfzeile dafür weder durchsuchen noch behalten (so verhält sich Outlook.com).
#[tokio::test]
async fn drafts_without_header_search() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let id = format!("abcdef01-{}", std::process::id());
    let header = "X-Briefkarsten-Draft";
    let count = |s: mail_core::FolderSync| s.new_messages.len();
    let before = count(imap.sync_folder("Drafts", None).await.unwrap());
    let mut last: Vec<String> = Vec::new();
    for v in 1..=3 {
        let raw = format!("{header}: {id}\r\nMessage-ID: <{id}.{v}.ff@example.org>\r\nFrom: t@example.org\r\nSubject: Entwurf für {v}\r\n\r\nFassung {v}\r\n");
        let mut old = imap.find_draft("Drafts", header, &id).await.unwrap();
        old.extend(last.clone());
        old.sort();
        old.dedup();
        assert_eq!(old, last, "genau die vorige Fassung");
        last = imap.store_draft("Drafts", raw.as_bytes(), &old).await.unwrap().into_iter().collect();
        assert_eq!(last.len(), 1, "UID der neuen Fassung bekannt");
        assert_eq!(count(imap.sync_folder("Drafts", None).await.unwrap()), before + 1, "nie mehr als eine Fassung");
    }
    imap.expunge("Drafts", &last).await.unwrap();
    assert_eq!(count(imap.sync_folder("Drafts", None).await.unwrap()), before);
}

#[tokio::test]
async fn move_and_find_again_by_message_id() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let mid = format!("undo-{}@briefkarsten.test", std::process::id());
    let raw = format!("Message-ID: <{mid}>\r\nFrom: t@example.org\r\nSubject: Rückgängig\r\n\r\nText\r\n");
    imap.append("INBOX", raw.as_bytes(), false).await.unwrap();
    let ids = imap.find_by_header("INBOX", "Message-ID", &mid).await.unwrap();
    assert_eq!(ids.len(), 1);
    assert_eq!(imap.message_id("INBOX", &ids[0]).await.unwrap().as_deref(), Some(mid.as_str()));

    // Verschieben und über die Message-ID im Ziel wiederfinden, dann zurück.
    imap.move_message("INBOX", &ids[0], "Trash").await.unwrap();
    let moved = imap.find_by_header("Trash", "Message-ID", &mid).await.unwrap();
    assert_eq!(moved.len(), 1);
    imap.move_message("Trash", &moved[0], "INBOX").await.unwrap();
    let back = imap.find_by_header("INBOX", "Message-ID", &mid).await.unwrap();
    assert_eq!(back.len(), 1);
    assert!(imap.find_by_header("Trash", "Message-ID", &mid).await.unwrap().is_empty());
    imap.expunge("INBOX", &back).await.unwrap();
}

#[tokio::test]
async fn fetch_older_pages_backwards() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let folder = format!("Aelter{}", std::process::id());
    imap.create_folder(&folder).await.unwrap();
    for i in 1..=3 {
        imap.append(&folder, format!("From: t@example.org\r\nSubject: Nr {i}\r\n\r\nText\r\n").as_bytes(), true).await.unwrap();
    }
    let s = imap.sync_folder(&folder, None).await.unwrap();
    let mut uids: Vec<u32> = s.new_messages.iter().map(|m| m.id.parse().unwrap()).collect();
    uids.sort_unstable();
    assert_eq!(uids.len(), 3);

    // Die neueste ist „bekannt“; die nächstältere kommt zuerst, dann der Rest.
    let now = chrono::Utc::now();
    let mut known: std::collections::HashSet<String> = [uids[2].to_string()].into();
    let older = imap.fetch_older(&folder, now, &known, 1).await.unwrap();
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, uids[1].to_string());
    assert_eq!(older[0].subject, "Nr 2");
    known.insert(uids[1].to_string());
    let rest = imap.fetch_older(&folder, now, &known, 10).await.unwrap();
    assert_eq!(rest.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(), ["Nr 1"]);
    known.insert(uids[0].to_string());
    assert!(imap.fetch_older(&folder, now, &known, 10).await.unwrap().is_empty());
    imap.delete_folder(&folder).await.unwrap();
}

/// Mit begrenztem Offline-Zeitraum nennt auch ein Folgeabgleich, was lokal da sein sollte.
/// Eine frisch abgelegte Mail mit altem Datum gehört nicht dazu, weil sie lokal aufgeräumt wird.
#[tokio::test]
async fn folgeabgleich_nennt_mails_im_offline_zeitraum() {
    let Some((mut account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let _serial = SERIAL.lock().await;
    account.offline_months = 1;
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.unwrap();
    let folder = format!("Zeitraum{}", std::process::id());
    imap.create_folder(&folder).await.unwrap();
    let now = chrono::Utc::now();
    for (subject, days) in [("Neu", 2), ("Alt", 400)] {
        let date = (now - chrono::Duration::days(days)).to_rfc2822();
        let raw = format!("From: t@example.org\r\nSubject: {subject}\r\nDate: {date}\r\n\r\nText\r\n");
        imap.append(&folder, raw.as_bytes(), true).await.unwrap();
    }
    let first = imap.sync_folder(&folder, None).await.unwrap();
    let new = first.new_messages.iter().find(|m| m.subject == "Neu").unwrap();
    let next = imap.sync_folder(&folder, first.state).await.unwrap();
    assert_eq!(next.present_ids.len(), 2);
    assert_eq!(next.fill_ids, [new.id.clone()]);
    imap.delete_folder(&folder).await.unwrap();
}
