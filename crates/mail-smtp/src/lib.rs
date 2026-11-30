//! SMTP-Versand (geplant: lettre mit STARTTLS/TLS, PLAIN/LOGIN/XOAUTH2).

use async_trait::async_trait;
use mail_core::*;

pub struct SmtpSender {
    pub server: ServerConfig,
    pub auth: AuthMethod,
}

#[async_trait]
impl MailSender for SmtpSender {
    async fn send(&self, _from: &Address, _to: &[Address], _raw: &[u8]) -> Result<()> {
        Err(MailError::NotImplemented("SMTP send"))
    }
}
