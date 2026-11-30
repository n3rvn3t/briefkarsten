//! Integrationstest gegen einen echten SMTP-Server.
//!
//! Läuft nur mit `BRIEFKARSTEN_TEST_SMTP=host:port:tls|starttls:benutzer:passwort:empfänger`.

use mail_core::*;
use mail_smtp::{build_message, SmtpSender};

fn setup() -> Option<(SmtpSender, String, String)> {
    let spec = std::env::var("BRIEFKARSTEN_TEST_SMTP").ok()?;
    let p: Vec<&str> = spec.splitn(6, ':').collect();
    let [host, port, sec, user, pass, rcpt] = p.as_slice() else { return None };
    let security = if *sec == "starttls" { Security::StartTls } else { Security::Tls };
    let sender = SmtpSender {
        server: ServerConfig { host: host.to_string(), port: port.parse().ok()?, security },
        credentials: Credentials::Password { username: user.to_string(), password: pass.to_string() },
    };
    Some((sender, user.to_string(), rcpt.to_string()))
}

#[tokio::test]
async fn send_and_reject_bad_password() {
    let Some((sender, user, rcpt)) = setup() else {
        eprintln!("BRIEFKARSTEN_TEST_SMTP nicht gesetzt, Test übersprungen");
        return;
    };
    sender.test().await.expect("Verbindung und Anmeldung");

    let draft = Draft {
        to: vec![Address { name: Some("Empfänger".into()), email: rcpt }],
        subject: format!("SMTP-Test {}", std::process::id()),
        text: "Hallo aus dem Integrationstest. Grüße!".into(),
        ..Default::default()
    };
    let m = build_message(&Address { name: Some("Test".into()), email: user.clone() }, &draft).unwrap();
    sender.send(&m.from, &m.recipients, &m.raw).await.expect("Versand");

    let wrong = SmtpSender {
        server: sender.server.clone(),
        credentials: Credentials::Password { username: user, password: "falsch".into() },
    };
    let r = wrong.send(&m.from, &m.recipients, &m.raw).await;
    assert!(matches!(r, Err(MailError::Auth(_))), "{r:?}");
}

/// XOAUTH2 beim Versand. Läuft nur mit
/// `BRIEFKARSTEN_TEST_SMTP_OAUTH=host:port:tls|starttls:benutzer:gültiges-token:empfänger`.
#[tokio::test]
async fn xoauth2_send() {
    let Ok(spec) = std::env::var("BRIEFKARSTEN_TEST_SMTP_OAUTH") else { return };
    let p: Vec<&str> = spec.splitn(6, ':').collect();
    let [host, port, sec, user, token, rcpt] = p.as_slice() else { panic!("Format") };
    let security = if *sec == "starttls" { Security::StartTls } else { Security::Tls };
    let server = ServerConfig { host: host.to_string(), port: port.parse().unwrap(), security };
    let sender = |t: &str| SmtpSender {
        server: server.clone(),
        credentials: Credentials::OAuth2 { username: user.to_string(), access_token: t.to_string() },
    };
    let draft = Draft {
        to: vec![Address { name: None, email: rcpt.to_string() }],
        subject: "XOAUTH2-Test".into(),
        text: "per OAuth gesendet".into(),
        ..Default::default()
    };
    let m = build_message(&Address { name: None, email: user.to_string() }, &draft).unwrap();
    sender(token).send(&m.from, &m.recipients, &m.raw).await.expect("Versand mit XOAUTH2");
    assert!(matches!(sender("ABGELAUFEN").send(&m.from, &m.recipients, &m.raw).await, Err(MailError::Auth(_))));
}
