# Mailwerk – Architekturplan

Arbeitstitel: **Mailwerk**. Ein schlanker, quelloffener Mailclient für Linux und Windows
mit Outlook-ähnlicher Oberfläche (Ordnerleiste, Mailliste, Lesebereich) und
automatischen Absender-Avataren aus Favicons, ähnlich wie bei eM Client.

## Technikwahl

| Bereich | Wahl | Begründung |
|---|---|---|
| App-Hülle | **Tauri 2** | Nutzt die System-WebView (WebView2 unter Windows, WebKitGTK unter Linux). Installer um 5–10 MB statt 80+ MB bei Electron, deutlich weniger RAM. |
| Backend | **Rust** (tokio) | Alle Protokolle, Speicherung und Netzwerk laufen nativ, das Frontend sieht nur fertige Daten. |
| Frontend | **Svelte 5 + Vite + TypeScript** | Kompiliert zu kleinem Vanilla-JS ohne Laufzeit-Framework, gut für eine schnelle, dichte Oberfläche. |
| Lizenz | MIT OR Apache-2.0 | Üblich im Rust-Umfeld. |

Qt wäre ähnlich schlank, macht moderne, Outlook-artige Oberflächen aber aufwendiger
und bringt Lizenzfragen mit. Electron scheidet wegen Größe und RAM aus.

## Crates (Cargo-Workspace)

```
mailwerk/
├── crates/
│   ├── mail-core     Gemeinsame Typen (Account, Folder, MessageSummary, Message),
│   │                 Trait `MailBackend` für Empfangsprotokolle, Fehler-Typen
│   ├── mail-imap     IMAP4rev1/rev2 über async-imap + tokio-rustls, IDLE, XOAUTH2
│   ├── mail-pop3     POP3 (async-pop), lokale Ordner, „Kopie auf Server lassen“
│   ├── mail-smtp     Versand über lettre (STARTTLS/SSL, PLAIN/LOGIN/XOAUTH2)
│   ├── mail-auth     Microsoft OAuth2 (Auth-Code + PKCE, Loopback-Redirect),
│   │                 Token-Refresh, Passwörter/Tokens im OS-Schlüsselbund (keyring)
│   ├── mail-store    Lokaler Cache in SQLite (rusqlite, gebündelt), Volltextsuche
│   │                 per FTS5, Rohmails als .eml auf der Platte
│   └── avatar        Absender-Avatare: Favicon der Domain (gecacht),
│                     Fallback Initialen mit stabiler Farbe
├── src-tauri/        Tauri-App: Commands, Sync-Tasks, Events ans Frontend
└── ui/               Svelte-Frontend (Drei-Spalten-Layout, Ribbon-Leiste)
```

Abhängigkeiten zeigen nur nach innen: Protokoll-Crates kennen `mail-core`,
`src-tauri` setzt alles zusammen. Jedes Crate ist einzeln testbar.

## Datenfluss

1. `src-tauri` startet pro Konto einen Sync-Task (IMAP oder POP3).
2. Neue Mails landen über `mail-store` in SQLite; die App sendet ein Event
   `mail://changed` ans Frontend.
3. Das Frontend fragt per Tauri-Command (`list_folders`, `list_messages`,
   `get_message`) nur ab, was sichtbar ist (virtuelle Liste).
4. Avatare: Das Frontend lädt `avatar://<domain>` über ein eigenes URI-Schema,
   das Rust aus dem Cache bedient oder einmalig das Favicon holt.
5. HTML-Mails werden in einem sandboxed iframe ohne Skripte angezeigt, externe
   Bilder erst nach Freigabe.

## Avatare im Detail

- Domain aus der Absenderadresse; für Freemailer (gmail.com, web.de, gmx.de,
  outlook.com …) keine Favicons, sondern Initialen, damit nicht jede
  Gmail-Mail das Google-Logo bekommt.
- Reihenfolge: BIMI-Logo (DNS-TXT `default._bimi`) → `https://<domain>/favicon.ico`
  bzw. `<link rel="icon">` aus der Startseite → Initialen.
- Cache in `<datenverzeichnis>/avatars/`, negativ-Ergebnisse 7 Tage gemerkt.
- Abruf ist datensparsam abschaltbar (Datenschutz: der Abruf verrät, dass man
  Mails einer Domain hat). Kein Dritt-Dienst wie Google-Favicon-API.

## Microsoft OAuth2

- Öffentliche Client-ID (eigene App-Registrierung in Entra ID, „Mobile & Desktop“).
- Scopes: `https://outlook.office.com/IMAP.AccessAsUser.All`,
  `https://outlook.office.com/POP.AccessAsUser.All`,
  `https://outlook.office.com/SMTP.Send`, `offline_access`.
- Login im System-Browser, Redirect auf `http://localhost:<port>`, PKCE.
- Refresh-Token im Schlüsselbund, Access-Token nur im Speicher.
- IMAP/POP3/SMTP authentifizieren dann per SASL `XOAUTH2`.

## Übernahmen aus Velo

Velo (Tauri 2 + Rust + React, Apache-2.0) wurde geprüft. Ergebnis: kein Fork,
sondern dieser schlanke Neubau, aus dem wir gezielt Bausteine übernehmen.
Übernommene Dateien behalten ihren Apache-2.0-Hinweis, bekommen einen
Änderungsvermerk und werden in `THIRD_PARTY.md` aufgeführt.

| Baustein aus Velo | Ziel bei uns | Anpassung |
|---|---|---|
| Rust-IMAP-Client inkl. XOAUTH2 (`src-tauri/src/imap/`) | `mail-imap` | native-tls → rustls, Sync-Logik nach Rust statt TypeScript, IDLE ergänzen |
| SMTP-Client (`src-tauri/src/smtp/`) | `mail-smtp` | auf Trait `MailSender` umstellen |
| Lokaler OAuth-PKCE-Server (`oauth.rs`) + Token-Refresh | `mail-auth` | Tenant `common` statt `consumers`, mitgelieferte Client-ID, Tokens im Schlüsselbund statt `velo.key` |
| Server-Autoerkennung (`autoDiscovery.ts`) | `mail-core::autoconfig` (Rust) | nach Rust portieren, um Mozilla-ISPDB/Autodiscover ergänzen |
| IMAP-Special-Use-Mapping (`folderMapper.ts`) | `mail-imap` → `FolderRole` | nach Rust portieren |
| Sichere HTML-Darstellung (DOMPurify + sandboxed iframe, externe Bilder blockieren) | `ui/` Lesebereich | nach Svelte übertragen |

Selbst gebaut wird, was Velo nicht hat: POP3 mit lokalen Ordnern,
Microsoft-365-Firmenkonten, Favicon-/BIMI-Avatare, Outlook-Ordnerbaum mit
Datumsgruppen, IMAP IDLE und die Synchronisation komplett im Rust-Teil
(läuft weiter, auch wenn das Fenster geschlossen ist und nur das Tray-Symbol bleibt).

## Meilensteine

1. **Grundgerüst** (dieser Stand): Workspace, Tauri-App, Drei-Spalten-UI mit
   Demo-Daten, Avatar-Logik mit Initialen-Fallback.
2. IMAP lesend + SQLite-Cache + Konto-Dialog (Passwort), IMAP-Client aus Velo portiert.
3. SMTP-Versand + Editor.
4. Microsoft OAuth2 für IMAP/SMTP.
5. POP3 mit lokalen Ordnern.
6. Favicon/BIMI-Abruf, Suche, Benachrichtigungen, Installer (MSI, AppImage/deb).
