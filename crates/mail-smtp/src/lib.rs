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
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials as SmtpCredentials, Mechanism};
use lettre::transport::smtp::client::{AsyncSmtpConnection, TlsParameters};
use lettre::transport::smtp::extension::ClientId;
use lettre::{AsyncSmtpTransport, Tokio1Executor};
use mail_core::{Address, Credentials, Draft, Importance, MailError, MailSender, Result, Security, ServerConfig};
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
    build(from, draft, None)
}

/// Kopfzeile, an der ein gespeicherter Entwurf wiedererkannt wird.
pub const DRAFT_HEADER: &str = "X-Briefkarsten-Draft";

/// Entwurf zum Ablegen im Entwürfe-Ordner: Empfänger dürfen fehlen, Bcc bleibt
/// erhalten, und `draft_id` steht in der Kopfzeile [`DRAFT_HEADER`].
pub fn build_draft(from: &Address, draft: &Draft, draft_id: &str) -> Result<Vec<u8>> {
    if !draft_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || draft_id.is_empty() {
        return Err(MailError::Protocol("Ungültige Entwurfs-ID".into()));
    }
    let built = build(from, draft, Some(draft_id))?;
    let mut raw = format!("{DRAFT_HEADER}: {draft_id}\r\n").into_bytes();
    raw.extend_from_slice(&built.raw);
    Ok(raw)
}

/// Kopfzeilen für die Wichtigkeit. Outlook liest `Importance` und `X-Priority`,
/// andere Programme teils nur `X-Priority` oder `Priority`; daher alle drei.
macro_rules! text_header {
    ($t:ident, $name:literal) => {
        #[derive(Clone)]
        struct $t(&'static str);
        impl lettre::message::header::Header for $t {
            fn name() -> lettre::message::header::HeaderName {
                lettre::message::header::HeaderName::new_from_ascii_str($name)
            }
            fn parse(_: &str) -> std::result::Result<Self, Box<dyn std::error::Error + Send + Sync>> {
                Err("nur zum Schreiben".into())
            }
            fn display(&self) -> lettre::message::header::HeaderValue {
                lettre::message::header::HeaderValue::new(Self::name(), self.0.to_string())
            }
        }
    };
}
text_header!(ImportanceHeader, "Importance");
text_header!(XPriorityHeader, "X-Priority");
text_header!(PriorityHeader, "Priority");

fn build(from: &Address, draft: &Draft, draft_id: Option<&str>) -> Result<BuiltMessage> {
    let mut b = lettre::Message::builder().from(mailbox(from)?).subject(draft.subject.clone());
    if draft_id.is_some() {
        // Ohne Empfänger gäbe es keinen Umschlag; für einen Entwurf genügt der Absender.
        let me: lettre::Address = from.email.parse().map_err(|e: lettre::address::AddressError| MailError::Protocol(e.to_string()))?;
        b = b.keep_bcc().envelope(Envelope::new(Some(me.clone()), vec![me]).map_err(|e| MailError::Protocol(e.to_string()))?);
    }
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
    match draft.importance {
        Importance::High => {
            b = b.header(ImportanceHeader("high")).header(XPriorityHeader("1 (Highest)")).header(PriorityHeader("urgent"));
        }
        Importance::Low => {
            b = b.header(ImportanceHeader("low")).header(XPriorityHeader("5 (Lowest)")).header(PriorityHeader("non-urgent"));
        }
        Importance::Normal => {}
    }
    b = b.user_agent(format!("Briefkarsten {}", env!("CARGO_PKG_VERSION")));
    let domain = from.email.rsplit_once('@').map(|(_, d)| d).unwrap_or("localhost");
    // Bei Entwürfen steht die Entwurfs-ID vorn: Daran erkennt die App ihre Fassungen auch auf
    // Servern, die eigene Kopfzeilen nicht behalten oder nicht durchsuchen (Outlook.com).
    let prefix = draft_id.map(|id| format!("{id}.")).unwrap_or_default();
    b = b.message_id(Some(format!("<{prefix}{}.{}@{}>", chrono_like_now(), random_hex(), domain)));

    let text = SinglePart::builder().header(ContentType::TEXT_PLAIN).body(draft.text.clone());
    let body = match &draft.html {
        Some(html) if !html.trim().is_empty() => {
            // Im Editor eingefügte Bilder stehen als data:-Adresse im HTML; viele
            // Mailprogramme zeigen die nicht an. Deshalb als eingebettete Teile (cid:).
            let (html, images) = inline_images(html, domain);
            let html_part = SinglePart::builder().header(ContentType::TEXT_HTML).body(html);
            let alt = MultiPart::alternative().singlepart(text.clone());
            Some(if images.is_empty() {
                alt.singlepart(html_part)
            } else {
                let mut related = MultiPart::related().singlepart(html_part);
                for img in images {
                    let ct = ContentType::parse(&img.mime).unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
                    related = related.singlepart(Attachment::new_inline(img.cid).body(img.data, ct));
                }
                alt.multipart(related)
            })
        }
        _ => None,
    };
    let message = if draft.attachments.is_empty() {
        match body {
            Some(alt) => b.multipart(alt),
            None => b.singlepart(text),
        }
    } else {
        let mut mixed = match body {
            Some(alt) => MultiPart::mixed().multipart(alt),
            None => MultiPart::mixed().singlepart(text),
        };
        for a in &draft.attachments {
            let data = B64.decode(a.data.as_bytes()).map_err(|e| MailError::Protocol(format!("Anhang „{}“: {e}", a.name)))?;
            let ct = ContentType::parse(&a.mime).unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
            mixed = mixed.singlepart(Attachment::new(a.name.clone()).body(data, ct));
        }
        b.multipart(mixed)
    }
    .map_err(|e| MailError::Protocol(e.to_string()))?;

    let envelope: &Envelope = message.envelope();
    let recipients = envelope.to().iter().map(|a| a.to_string()).collect();
    let from = envelope.from().map(|a| a.to_string()).unwrap_or_default();
    // `formatted()` lässt den Bcc-Header weg; die Bcc-Empfänger stehen nur im Umschlag.
    let raw = message.formatted();
    Ok(BuiltMessage { raw, from, recipients })
}

/// Ein aus dem HTML gelöstes Bild für `multipart/related`.
struct InlineImage {
    cid: String,
    mime: String,
    data: Vec<u8>,
}

/// Ersetzt `src="data:image/…;base64,…"` durch `cid:`-Verweise und liefert die Bilder.
/// Kaputte data:-Adressen bleiben unverändert stehen.
fn inline_images(html: &str, domain: &str) -> (String, Vec<InlineImage>) {
    const START: &str = "src=\"data:image/";
    let mut out = String::with_capacity(html.len().min(64 * 1024));
    let mut images = Vec::new();
    let mut rest = html;
    let tag = random_hex();
    while let Some(pos) = rest.find(START) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 5..]; // hinter src="
        let Some(end) = after.find('"') else {
            out.push_str(&rest[pos..]);
            rest = "";
            break;
        };
        let url = &after[..end];
        let parsed = url
            .strip_prefix("data:")
            .and_then(|u| u.split_once(";base64,"))
            .filter(|(mime, _)| mime.starts_with("image/") && mime.len() < 64 && !mime.contains(';'))
            .and_then(|(mime, b64)| B64.decode(b64.trim()).ok().map(|d| (mime.to_string(), d)));
        match parsed {
            Some((mime, data)) => {
                let cid = format!("bild{}.{tag}@{domain}", images.len() + 1);
                out.push_str(&format!("src=\"cid:{cid}\""));
                images.push(InlineImage { cid, mime, data });
            }
            None => out.push_str(&rest[pos..pos + 5 + end + 1]),
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    (out, images)
}

fn chrono_like_now() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
}

fn random_hex() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("Zufallsgenerator des Systems nicht verfügbar");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Frist für Verbindungsaufbau und jede einzelne Antwort des Servers.
const SMTP_TIMEOUT: Duration = Duration::from_secs(30);
/// Höchstdauer für die Übertragung einer Mail samt Anhängen.
const SEND_TIMEOUT: Duration = Duration::from_secs(180);

impl SmtpSender {
    fn auth(&self) -> (SmtpCredentials, Vec<Mechanism>) {
        match &self.credentials {
            Credentials::Password { username, password } => {
                (SmtpCredentials::new(username.clone(), password.clone()), vec![Mechanism::Plain, Mechanism::Login])
            }
            Credentials::OAuth2 { username, access_token } => {
                (SmtpCredentials::new(username.clone(), access_token.clone()), vec![Mechanism::Xoauth2])
            }
        }
    }

    /// Verbindung aufbauen, verschlüsseln und anmelden. Scheitert hier etwas, ist sicher
    /// nichts gesendet worden.
    async fn open(&self) -> Result<AsyncSmtpConnection> {
        let host = self.server.host.trim();
        let tls = TlsParameters::new(host.into()).map_err(|e| MailError::Connection(e.to_string()))?;
        let hello = ClientId::default();
        let wrapper = self.server.security == Security::Tls;
        let mut conn = AsyncSmtpConnection::connect_tokio1(
            (host, self.server.port),
            Some(SMTP_TIMEOUT),
            &hello,
            wrapper.then(|| tls.clone()),
            None,
        )
        .await
        .map_err(map_err)?;
        if !wrapper {
            // STARTTLS ist Pflicht: Ohne bricht der Versand ab, bevor Zugangsdaten fließen.
            conn.starttls(tls, &hello).await.map_err(map_err)?;
        }
        let (creds, mechanisms) = self.auth();
        conn.auth(&mechanisms, &creds).await.map_err(map_err)?;
        Ok(conn)
    }

    fn transport(&self) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
        let host = self.server.host.trim();
        let builder = match self.server.security {
            Security::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(host),
            Security::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host),
        }
        .map_err(|e| MailError::Connection(e.to_string()))?;
        let (creds, mechanisms) = self.auth();
        Ok(builder
            .port(self.server.port)
            .credentials(creds)
            .authentication(mechanisms)
            .timeout(Some(SMTP_TIMEOUT))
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
    } else if e.is_permanent() || e.is_transient() || e.is_client() || e.is_response() {
        // Der Server hat geantwortet, oder die Mail passt nicht (etwa Umlaute ohne SMTPUTF8).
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
        let mut conn = self.open().await?;
        // Ab hier kann die Mail schon beim Server liegen: Reißt die Verbindung jetzt ab,
        // heißt das „möglicherweise gesendet“, damit der Postausgang nicht doppelt sendet.
        let sent = tokio::time::timeout(SEND_TIMEOUT, conn.send(&envelope, raw)).await;
        let result = match sent {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(e)) => match map_err(e) {
                MailError::Connection(t) => Err(MailError::MaybeSent(t)),
                other => Err(other),
            },
            Err(_) => Err(MailError::MaybeSent("Server antwortet nicht (Zeitüberschreitung)".into())),
        };
        if result.is_ok() {
            let _ = tokio::time::timeout(Duration::from_secs(5), conn.quit()).await;
        } else {
            let _ = tokio::time::timeout(Duration::from_secs(5), conn.abort()).await;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(name: Option<&str>, email: &str) -> Address {
        Address { name: name.map(Into::into), email: email.into() }
    }

    #[test]
    fn wichtigkeit_steht_in_den_kopfzeilen() {
        for (imp, want) in [(Importance::High, "Importance: high"), (Importance::Low, "Importance: low")] {
            let draft = Draft { to: vec![addr(None, "anna@firma.de")], subject: "x".into(), text: "y".into(), importance: imp, ..Default::default() };
            let m = build_message(&addr(None, "tobi@example.org"), &draft).unwrap();
            let raw = String::from_utf8_lossy(&m.raw);
            assert!(raw.contains(want), "{raw}");
            assert_eq!(mail_core::parse::parse_header(&m.raw).unwrap().importance, imp);
        }
        let plain = Draft { to: vec![addr(None, "anna@firma.de")], subject: "x".into(), text: "y".into(), ..Default::default() };
        let raw = build_message(&addr(None, "tobi@example.org"), &plain).unwrap().raw;
        assert!(!String::from_utf8_lossy(&raw).contains("Importance:"));
    }

    #[test]
    fn builds_reply_with_bcc_only_in_envelope() {
        let draft = Draft {
            from: None,
            to: vec![addr(Some("Anna Müller"), "anna@firma.de")],
            cc: vec![addr(None, "chef@firma.de")],
            bcc: vec![addr(None, "geheim@example.org")],
            subject: "AW: Treffen".into(),
            text: "Passt, bis Donnerstag.\n".into(),
            html: Some("<p>Passt, bis <b>Donnerstag</b>.</p>".into()),
            in_reply_to: Some("abc@firma.de".into()),
            references: vec!["r1@x".into()],
            attachments: vec![],
            importance: Default::default(),
        };
        let m = build_message(&addr(Some("Tobi"), "tobi@example.org"), &draft).unwrap();
        let raw = String::from_utf8_lossy(&m.raw);
        assert!(raw.contains("In-Reply-To: <abc@firma.de>"));
        assert!(raw.contains("References: <r1@x> <abc@firma.de>"));
        assert!(raw.contains("multipart/alternative"));
        // Nur Kopfzeilen prüfen: zufällige MIME-Grenzen oder Message-IDs können „bcc“ enthalten.
        assert!(!raw.lines().any(|l| l.to_ascii_lowercase().starts_with("bcc:")), "Bcc darf nicht in der Nachricht stehen");
        assert!(!raw.contains("geheim@example.org"));
        assert_eq!(m.recipients.len(), 3);
        assert!(m.recipients.contains(&"geheim@example.org".to_string()));
        assert_eq!(m.from, "tobi@example.org");

        let parsed = mail_core::parse::parse_body(&m.raw).unwrap();
        assert_eq!(parsed.to[0].name.as_deref(), Some("Anna Müller"));
        assert!(parsed.text_body.unwrap().contains("Passt, bis Donnerstag."));
    }

    #[test]
    fn eingefuegte_bilder_werden_eingebettet() {
        // 1×1-PNG
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
        let draft = Draft {
            to: vec![addr(None, "anna@firma.de")],
            subject: "Foto".into(),
            text: "Foto".into(),
            html: Some(format!("<p>Hier:</p><img src=\"data:image/png;base64,{png}\" style=\"max-width: 100%;\"><img src=\"data:image/png;base64,kaputt!\">")),
            ..Default::default()
        };
        let m = build_message(&addr(None, "tobi@example.org"), &draft).unwrap();
        let raw = String::from_utf8_lossy(&m.raw);
        assert!(raw.contains("multipart/related"));
        assert!(raw.contains("Content-Disposition: inline"));
        assert!(raw.contains("Content-ID: <bild1."));
        let parsed = mail_core::parse::parse_body(&m.raw).unwrap();
        let html = parsed.html_body.unwrap();
        assert!(html.contains("src=\"cid:bild1."), "{html}");
        // Kaputte data:-Adresse bleibt stehen, statt die Mail zu verderben.
        assert!(html.contains("base64,kaputt!"));
        assert!(!html.contains(png));
    }

    #[test]
    fn draft_without_recipients_keeps_bcc_and_id() {
        let d = Draft {
            bcc: vec![addr(None, "geheim@example.org")],
            subject: "Halb fertig".into(),
            text: "Erster Gedanke".into(),
            ..Default::default()
        };
        let raw = build_draft(&addr(Some("Tobi"), "tobi@example.org"), &d, "abc-123").unwrap();
        let text = String::from_utf8_lossy(&raw);
        assert!(text.starts_with("X-Briefkarsten-Draft: abc-123\r\n"));
        assert!(text.contains("Bcc: geheim@example.org"));
        let body = mail_core::parse::parse_body(&raw).unwrap();
        assert!(body.preview.contains("Erster Gedanke"));
        assert!(build_draft(&addr(None, "tobi@example.org"), &d, "x\r\nBcc: böse").is_err());
        assert!(build_message(&addr(None, "tobi@example.org"), &Draft::default()).is_err());
    }

    #[test]
    fn attachments_roundtrip_through_parser() {
        let draft = Draft {
            to: vec![addr(None, "anna@firma.de")],
            subject: "Bericht".into(),
            text: "Anbei.".into(),
            html: Some("<p>Anbei.</p>".into()),
            attachments: vec![mail_core::OutgoingAttachment {
                name: "Bericht Ä.pdf".into(),
                mime: "application/pdf".into(),
                data: B64.encode(b"%PDF-1.4 test"),
            }],
            ..Default::default()
        };
        let built = build_message(&addr(None, "tobi@example.org"), &draft).unwrap();
        let body = mail_core::parse::parse_body(&built.raw).unwrap();
        assert_eq!(body.text_body.as_deref().map(str::trim), Some("Anbei."));
        assert_eq!(body.attachments.len(), 1);
        assert_eq!(body.attachments[0].name, "Bericht Ä.pdf");
        let (_, mime, data) = mail_core::parse::attachment_data(&built.raw, body.attachments[0].part).unwrap();
        assert_eq!((mime.as_str(), data.as_slice()), ("application/pdf", &b"%PDF-1.4 test"[..]));
    }

    #[test]
    fn needs_recipient_and_valid_address() {
        let from = addr(None, "tobi@example.org");
        assert!(build_message(&from, &Draft { subject: "x".into(), ..Default::default() }).is_err());
        let bad = Draft { to: vec![addr(None, "kein-at-zeichen")], ..Default::default() };
        assert!(build_message(&from, &bad).is_err());
    }
}
