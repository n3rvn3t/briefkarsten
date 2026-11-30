//! SMTP-Versand mit `lettre`.
//!
//! - Nur verschlüsselt: implizites TLS (465) oder STARTTLS (587, Pflicht).
//! - Zertifikatsprüfung über den Zertifikatsspeicher des Systems.
//! - Anmeldung per PLAIN/LOGIN (Passwort) oder XOAUTH2 (Google, Microsoft).
//! - `build_message` erzeugt die RFC-5322-Nachricht aus einem [`Draft`],
//!   damit dieselben Bytes gesendet und im Ordner „Gesendet“ abgelegt werden.

use async_trait::async_trait;
use lettre::address::Envelope;
use lettre::message::header::ContentType;
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials as SmtpCredentials, Mechanism};
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use mail_core::{Address, Credentials, Draft, MailError, MailSender, Result, Security, ServerConfig};
use std::time::Duration;

pub struct SmtpSender {
    pub server: ServerConfig,
    pub credentials: Credentials,
}

/// Eine fertig erzeugte Nachricht samt Umschlag-Empfängern.
pub struct BuiltMessage {
    pub raw: Vec<u8>,
    pub from: String,
    /// To, Cc und Bcc. Bcc steht nur hier, nicht in `raw`.
    pub recipients: Vec<String>,
}

fn mailbox(a: &Address) -> Result<Mailbox> {
    let email = a.email.trim().parse().map_err(|e| MailError::Protocol(format!("Ungültige Adresse „{}“: {e}", a.email)))?;
    Ok(Mailbox::new(a.name.clone().filter(|n| !n.trim().is_empty()), email))
}

fn angle(id: &str) -> String {
    format!("<{}>", id.trim_matches(|c| c == '<' || c == '>'))
}

pub fn build_message(from: &Address, draft: &Draft) -> Result<BuiltMessage> {
    if draft.to.is_empty() && draft.cc.is_empty() && draft.bcc.is_empty() {
        return Err(MailError::Protocol("Bitte mindestens einen Empfänger angeben".into()));
    }
    let mut b = lettre::Message::builder().from(mailbox(from)?).subject(draft.subject.clone());
    for a in &draft.to {
        b = b.to(mailbox(a)?);
    }
    for a in &draft.cc {
        b = b.cc(mailbox(a)?);
    }
    for a in &draft.bcc {
        b = b.bcc(mailbox(a)?);
    }
    if let Some(id) = &draft.in_reply_to {
        b = b.in_reply_to(angle(id));
        let mut refs: Vec<String> = draft.references.iter().map(|r| angle(r)).collect();
        if !refs.contains(&angle(id)) {
            refs.push(angle(id));
        }
        b = b.references(refs.join(" "));
    }
    b = b.user_agent(format!("Briefkarsten {}", env!("CARGO_PKG_VERSION")));
    let domain = from.email.rsplit_once('@').map(|(_, d)| d).unwrap_or("localhost");
    b = b.message_id(Some(format!("<{}.{}@{}>", chrono_like_now(), random_hex(), domain)));

    let text = SinglePart::builder().header(ContentType::TEXT_PLAIN).body(draft.text.clone());
    let message = match &draft.html {
        Some(html) if !html.trim().is_empty() => b.multipart(
            MultiPart::alternative()
                .singlepart(text)
                .singlepart(SinglePart::builder().header(ContentType::TEXT_HTML).body(html.clone())),
        ),
        _ => b.singlepart(text),
    }
    .map_err(|e| MailError::Protocol(e.to_string()))?;

    let envelope: &Envelope = message.envelope();
    let recipients = envelope.to().iter().map(|a| a.to_string()).collect();
    let from = envelope.from().map(|a| a.to_string()).unwrap_or_default();
    // `formatted()` lässt den Bcc-Header weg; die Bcc-Empfänger stehen nur im Umschlag.
    let raw = message.formatted();
    Ok(BuiltMessage { raw, from, recipients })
}

fn chrono_like_now() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
}

fn random_hex() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("Zufallsgenerator des Systems nicht verfügbar");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

impl SmtpSender {
    fn transport(&self) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
        let host = self.server.host.trim();
        let builder = match self.server.security {
            Security::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(host),
            Security::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host),
        }
        .map_err(|e| MailError::Connection(e.to_string()))?;
        let (creds, mechanisms) = match &self.credentials {
            Credentials::Password { username, password } => {
                (SmtpCredentials::new(username.clone(), password.clone()), vec![Mechanism::Plain, Mechanism::Login])
            }
            Credentials::OAuth2 { username, access_token } => {
                (SmtpCredentials::new(username.clone(), access_token.clone()), vec![Mechanism::Xoauth2])
            }
        };
        Ok(builder
            .port(self.server.port)
            .credentials(creds)
            .authentication(mechanisms)
            .timeout(Some(Duration::from_secs(30)))
            .build())
    }

    /// Prüft Verbindung und Anmeldung, ohne etwas zu senden.
    pub async fn test(&self) -> Result<()> {
        match self.transport()?.test_connection().await {
            Ok(true) => Ok(()),
            Ok(false) => Err(MailError::Connection("SMTP-Server antwortet nicht".into())),
            Err(e) => Err(map_err(e)),
        }
    }
}

fn map_err(e: lettre::transport::smtp::Error) -> MailError {
    let text = e.to_string();
    if e.is_permanent() && (text.contains("535") || text.to_lowercase().contains("auth")) {
        MailError::Auth(text)
    } else if e.is_permanent() || e.is_transient() {
        MailError::Protocol(text)
    } else {
        MailError::Connection(text)
    }
}

#[async_trait]
impl MailSender for SmtpSender {
    async fn send(&self, from: &str, recipients: &[String], raw: &[u8]) -> Result<()> {
        let from = from.parse().map_err(|e| MailError::Protocol(format!("Absender: {e}")))?;
        let to = recipients
            .iter()
            .map(|r| r.parse().map_err(|e| MailError::Protocol(format!("Empfänger {r}: {e}"))))
            .collect::<Result<Vec<_>>>()?;
        let envelope = Envelope::new(Some(from), to).map_err(|e| MailError::Protocol(e.to_string()))?;
        self.transport()?.send_raw(&envelope, raw).await.map(|_| ()).map_err(map_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(name: Option<&str>, email: &str) -> Address {
        Address { name: name.map(Into::into), email: email.into() }
    }

    #[test]
    fn builds_reply_with_bcc_only_in_envelope() {
        let draft = Draft {
            to: vec![addr(Some("Anna Müller"), "anna@firma.de")],
            cc: vec![addr(None, "chef@firma.de")],
            bcc: vec![addr(None, "geheim@example.org")],
            subject: "AW: Treffen".into(),
            text: "Passt, bis Donnerstag.\n".into(),
            html: Some("<p>Passt, bis <b>Donnerstag</b>.</p>".into()),
            in_reply_to: Some("abc@firma.de".into()),
            references: vec!["r1@x".into()],
        };
        let m = build_message(&addr(Some("Tobi"), "tobi@example.org"), &draft).unwrap();
        let raw = String::from_utf8_lossy(&m.raw);
        assert!(raw.contains("In-Reply-To: <abc@firma.de>"));
        assert!(raw.contains("References: <r1@x> <abc@firma.de>"));
        assert!(raw.contains("multipart/alternative"));
        assert!(!raw.to_lowercase().contains("bcc"), "Bcc darf nicht in der Nachricht stehen");
        assert!(!raw.contains("geheim@example.org"));
        assert_eq!(m.recipients.len(), 3);
        assert!(m.recipients.contains(&"geheim@example.org".to_string()));
        assert_eq!(m.from, "tobi@example.org");

        let parsed = mail_core::parse::parse_body(&m.raw).unwrap();
        assert_eq!(parsed.to[0].name.as_deref(), Some("Anna Müller"));
        assert!(parsed.text_body.unwrap().contains("Passt, bis Donnerstag."));
    }

    #[test]
    fn needs_recipient_and_valid_address() {
        let from = addr(None, "tobi@example.org");
        assert!(build_message(&from, &Draft { subject: "x".into(), ..Default::default() }).is_err());
        let bad = Draft { to: vec![addr(None, "kein-at-zeichen")], ..Default::default() };
        assert!(build_message(&from, &bad).is_err());
    }
}
