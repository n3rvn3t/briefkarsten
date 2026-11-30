# Mailwerk

Schlanker Open-Source-Mailclient für Linux und Windows mit Outlook-artiger
Oberfläche und automatischen Absender-Avataren (Favicons). Geplant: IMAP,
POP3, SMTP und Microsoft OAuth2. Aufbau und Fahrplan: [ARCHITECTURE.md](ARCHITECTURE.md).

> Stand: IMAP lesend. Konten mit Passwort anlegen, Ordner und Mails abgleichen,
> lesen, Gelesen-Status zum Server zurückschreiben. Versand, OAuth2 und POP3 folgen.

![Mailwerk](docs/screenshot.png)

## Sicherheit

- Passwörter und der Cache-Schlüssel liegen nur im Schlüsselbund des Systems
  (Windows-Anmeldeinformationsverwaltung, unter Linux Secret Service wie GNOME Keyring oder KWallet).
- Der lokale Cache (`cache.db`) ist mit SQLCipher vollständig verschlüsselt (AES-256).
- `accounts.json` enthält nur Server und Benutzernamen.
- Verbindungen nur über TLS oder STARTTLS, Zertifikate werden gegen den Systemspeicher geprüft.

## Voraussetzungen

- Rust (stable) und Node.js 20+
- Linux: `libwebkit2gtk-4.1-dev build-essential libssl-dev librsvg2-dev libayatana-appindicator3-dev libdbus-1-dev perl`
- Windows: WebView2 (bei Windows 10/11 vorinstalliert), die MSVC-Build-Tools und Perl (z. B. Strawberry Perl), weil SQLCipher OpenSSL mitbaut

## Starten

```sh
npm install              # installiert auch ui/
npm run dev              # App mit Hot-Reload
npm run build            # Installer (deb/AppImage bzw. msi/exe)
npm run ui               # nur Oberfläche im Browser, mit Mock-Daten
```

## Tests

```sh
cargo test --workspace
# zusätzlich gegen einen echten IMAP-Server (z. B. lokales Dovecot):
MAILWERK_TEST_IMAP=localhost:993:tls:benutzer:passwort cargo test -p mail-imap --test dovecot
```

`tools/testmail/fill-maildir.py` füllt ein Maildir mit 40 Testnachrichten.

## Lizenz

MIT OR Apache-2.0
