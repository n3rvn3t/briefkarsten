//! Fehlerarten für die Statusanzeige. Fehler laufen im Rust-Teil als Text; hier wird
//! daraus die Art abgeleitet, an der die Oberfläche Farbe, Text und Meldung festmacht.
//! Die Texte stammen aus `MailError` und `AuthError`, deren Wortlaut daher fest ist.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Netz weg oder Server nicht erreichbar: ruhiger grauer Zustand, kein roter Fehler.
    Offline,
    /// Der Server hat sich nicht in der Frist gemeldet.
    Timeout,
    /// Passwort abgelehnt oder Anmeldung abgelaufen: wird nicht automatisch wiederholt.
    Auth,
    /// Zertifikat ungültig oder nicht vertrauenswürdig.
    Certificate,
    /// Der Server hat geantwortet, aber den Befehl abgelehnt.
    Server,
    /// Die Verbindung riss beim Senden ab; die Mail ist vielleicht schon angekommen.
    MaybeSent,
    /// Alles andere (lokale Fehler, Speicher …).
    Other,
}

/// Ordnet eine Fehlermeldung einer Art zu. Vorangestellte Ordnernamen („Spam: …“) stören nicht.
pub fn kind(message: &str) -> Kind {
    let m = message.to_lowercase();
    if m.contains("möglicherweise gesendet") {
        Kind::MaybeSent
    } else if m.contains("anmeldung fehlgeschlagen") || m.contains("abgelaufen oder wurde widerrufen") || m.contains("anmeldung abgelehnt") {
        Kind::Auth
    } else if m.contains("certificate") || m.contains("zertifikat") {
        Kind::Certificate
    } else if m.contains("zeitüberschreitung") && !m.contains("zeitüberschreitung bei ") {
        // „Zeitüberschreitung bei host:port“ kommt vom Verbindungsaufbau und heißt offline.
        Kind::Timeout
    } else if m.contains("verbindung fehlgeschlagen") || m.contains("oauth2 fehlgeschlagen: token-anfrage") {
        Kind::Offline
    } else if m.contains("protokollfehler") {
        Kind::Server
    } else {
        Kind::Other
    }
}

/// Betrifft der Fehler das ganze Konto (Netz, Anmeldung, Zertifikat, Frist)? Sonst gehört
/// er zu einem einzelnen Ordner oder einer einzelnen Aktion.
pub fn is_account_wide(k: Kind) -> bool {
    matches!(k, Kind::Offline | Kind::Timeout | Kind::Auth | Kind::Certificate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_core::MailError;

    #[test]
    fn arten_aus_den_fehlertexten() {
        let k = |e: MailError| kind(&e.to_string());
        assert_eq!(k(MailError::Connection("io: Network is unreachable".into())), Kind::Offline);
        assert_eq!(k(MailError::Connection("Zeitüberschreitung bei imap.example.org:993".into())), Kind::Offline);
        assert_eq!(k(MailError::Connection("Server antwortet nicht (Zeitüberschreitung)".into())), Kind::Timeout);
        assert_eq!(k(MailError::Connection("TLS: invalid peer certificate: UnknownIssuer".into())), Kind::Certificate);
        assert_eq!(k(MailError::Auth("no response: LOGIN failed".into())), Kind::Auth);
        assert_eq!(k(MailError::Protocol("no response: Mailbox doesn't exist".into())), Kind::Server);
        assert_eq!(k(MailError::MaybeSent("connection reset".into())), Kind::MaybeSent);
        assert_eq!(kind(&format!("Spam: {}", MailError::Protocol("x".into()))), Kind::Server);
        assert_eq!(kind("OAuth2 fehlgeschlagen: Token-Anfrage: error sending request"), Kind::Offline);
        assert_eq!(kind("Die Anmeldung ist abgelaufen oder wurde widerrufen, bitte neu anmelden (invalid_grant)"), Kind::Auth);
        assert_eq!(kind("Kein Passwort im Schlüsselbund gespeichert"), Kind::Other);
        assert!(is_account_wide(Kind::Offline) && !is_account_wide(Kind::Server));
    }
}
