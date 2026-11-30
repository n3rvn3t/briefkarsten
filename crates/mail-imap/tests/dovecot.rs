//! Integrationstest gegen einen echten IMAP-Server.
//!
//! Läuft nur, wenn `BRIEFKARSTEN_TEST_IMAP` gesetzt ist, Format:
//! `host:port:tls|starttls:benutzer:passwort`, z. B.
//! `BRIEFKARSTEN_TEST_IMAP=localhost:993:tls:tobi@example.org:geheim123 cargo test -p mail-imap`.
//! Der Server muss mindestens eine Nachricht im Posteingang haben.

use mail_core::*;
use mail_imap::ImapBackend;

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
    };
    Some((account, Credentials::Password { username: user.into(), password: pass.into() }, security))
}

#[tokio::test]
async fn sync_roundtrip() {
    let Some((account, creds, _)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_IMAP nicht gesetzt, Test übersprungen");
        return;
    };
    let mut imap = ImapBackend::new(account, creds);
    imap.connect().await.expect("Verbindung");

    let folders = imap.list_folders().await.expect("Ordner");
    let inbox = folders.iter().find(|f| f.role == FolderRole::Inbox).expect("Posteingang");
    assert!(inbox.total > 0);

    let first = imap.sync_folder(&inbox.path, None).await.expect("Erstabgleich");
    assert!(first.reset);
    assert_eq!(first.new_messages.len() as u32, inbox.total.min(mail_imap::INITIAL_WINDOW));
    let state = first.state.unwrap();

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
