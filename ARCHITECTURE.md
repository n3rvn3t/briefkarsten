# Briefkarsten – Architekturplan

Name: **Briefkarsten**, ein Wortspiel aus Briefkasten und Karsten. Ein schlanker, quelloffener Mailclient für Linux und Windows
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
briefkarsten/
├── crates/
│   ├── mail-core     Gemeinsame Typen (Account, Folder, MessageSummary, Message),
│   │                 Trait `MailBackend` für Empfangsprotokolle, Fehler-Typen
│   ├── mail-imap     IMAP4rev1/rev2 über async-imap + tokio-rustls, IDLE, XOAUTH2
│   ├── mail-pop3     POP3 (async-pop), lokale Ordner, „Kopie auf Server lassen“
│   ├── mail-smtp     Versand über lettre (STARTTLS/SSL, PLAIN/LOGIN/XOAUTH2)
│   ├── mail-auth     Google- und Microsoft-OAuth2 (Auth-Code + PKCE, Loopback-Redirect),
│   │                 Token-Refresh, Passwörter/Tokens im OS-Schlüsselbund (keyring)
│   ├── mail-store    Lokaler Cache, verschlüsselt mit SQLCipher; Ordner,
│   │                 Kopfdaten, Rohmails, später Volltextsuche (FTS5)
│   ├── mail-pst      Outlook-Datendateien lesen (Microsofts outlook-pst) und
│   │                 jede Mail als RFC 822 bauen; RTF-Körper → HTML (MS-OXRTFEX)
│   └── avatar        Absender-Avatare: Favicon der Domain (gecacht),
│                     Fallback Initialen mit stabiler Farbe
├── src-tauri/        Tauri-App: Commands, Sync-Tasks, Events ans Frontend
└── ui/               Svelte-Frontend (Drei-Spalten-Layout, Ribbon-Leiste)
```

Abhängigkeiten zeigen nur nach innen: Protokoll-Crates kennen `mail-core`,
`src-tauri` setzt alles zusammen. Jedes Crate ist einzeln testbar.

## Portable Windows-Version

Neben MSI/EXE-Installer gibt es eine ZIP-Datei mit `Briefkarsten.exe`. Unter
Windows ist die EXE immer portabel: Konfiguration und verschlüsselter Cache
liegen in `data\` neben der EXE (`src-tauri/src/paths.rs`). Ins Benutzerprofil
geht es nur, wenn der Ordner nicht beschreibbar ist (Programme), der
Deinstaller des Setups daneben liegt oder eine installierte Version dort schon
Daten hat. Auf anderen Systemen schaltet weiterhin `portable.txt` oder ein
`data`-Ordner den Modus ein.

Ein anderer Datenordner lässt sich in den Einstellungen wählen. Die Wahl wird
als `data.move` neben der EXE vorgemerkt; beim nächsten Start wird kopiert,
bevor irgendetwas geöffnet ist, und der Ort in `data.location` gemerkt (relativ,
wenn er im Ordner der EXE liegt). Der alte Ordner bleibt stehen. WebView-Profil
und `tmp` werden nicht kopiert. WebView2 ist bei Windows 10/11 vorhanden.

Auch die WebView-Daten (Cookies, Cache, WebView2-Profil) liegen dann in
`data\webview`, damit auf dem Rechner nichts zurückbleibt. Jede portable Kopie
bekommt eine zufällige Profil-ID (`data\profile.id`), damit sie nicht mit einer
installierten Version kollidiert.

Beim ersten Start wählt man, wo die Zugangsdaten liegen:

- **Master-Passwort** (für USB-Sticks): `data\vault.json` enthält Passwörter,
  Refresh-Tokens und den Cache-Schlüssel, verschlüsselt mit XChaCha20-Poly1305.
  Der Schlüssel wird mit Argon2id (64 MiB, 3 Durchläufe) aus dem Master-Passwort
  abgeleitet; die Kopfdaten sind als AAD an den Geheimtext gebunden. Bei jedem
  Start fragt Briefkarsten nach dem Passwort. Ohne Passwort keine Wiederherstellung.
- **Schlüsselbund des Rechners**: wie die installierte Version. Auf einem anderen
  Rechner fehlt der Schlüssel; der Cache wird dann verworfen und neu geladen,
  die Konten müssen neu angemeldet werden.

## Darstellung

Hell, Dunkel oder automatisch nach System, dazu wählbare Akzentfarben
(Blau, Violett, Grün, Orange, Rot, Petrol, Graphit). Umgesetzt über
CSS-Variablen, die Einstellung wird lokal gespeichert.

Modernere Optik: eine mitgelieferte Variable Font (z. B. Inter) statt der
Systemschrift-Kette und ein einheitliches, schlichtes und einfarbiges
Linien-Icon-Set als SVG in der Textfarbe (z. B.
Lucide oder Fluent UI System Icons, beide unter freier Lizenz) statt bunter Emojis.

## Menüs

- **Hauptmenü** (☰ links oben): Konto hinzufügen, Einstellungen, Darstellung.
- **Menüleiste (Ribbon) anpassbar**: Befehle ein- und ausblenden und sortieren,
  per Rechtsklick „Menüleiste anpassen …“. Gespeichert wird lokal je Profil.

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

## Sicherheit: Zugangsdaten und Mails

- **Zugangsdaten** (Passwörter, OAuth-Refresh-Tokens) liegen ausschließlich im
  Schlüsselbund des Betriebssystems: Windows-Anmeldeinformationsverwaltung,
  unter Linux Secret Service (GNOME Keyring/KWallet). Nie in Konfigurationsdateien.
- **Lokaler Cache** (Mailliste, Mailinhalte, Ordner, später Suchindex) ist eine
  mit **SQLCipher** komplett verschlüsselte SQLite-Datei (AES-256-CBC mit HMAC-SHA512
  je Seite). Der 256-Bit-Schlüssel wird beim ersten Start zufällig erzeugt und
  im Schlüsselbund abgelegt. Es gibt keine unverschlüsselten Mailkopien auf der Platte;
  `secure_delete` überschreibt gelöschte Daten.
- **Konto-Konfiguration** (`accounts.json`) enthält nur Server, Ports und
  Benutzernamen, keine Geheimnisse.
- **Netzwerk**: nur TLS oder STARTTLS, Klartext-Verbindungen werden abgelehnt.
  Zertifikate werden gegen den Zertifikatsspeicher des Systems geprüft.
- **HTML-Mails**: sandboxed iframe ohne Skripte, externe Inhalte erst nach Freigabe.

## Google (Gmail) und Microsoft OAuth2

Beide Anbieter laufen über denselben Ablauf in `mail-auth`: Login im
System-Browser, Authorization-Code mit PKCE, Redirect auf einen Loopback-Port,
danach SASL `XOAUTH2` für IMAP und SMTP.

| | Google (Gmail) | Microsoft |
|---|---|---|
| Endpunkte | `accounts.google.com/o/oauth2/v2/auth`, `oauth2.googleapis.com/token` | `login.microsoftonline.com/common/oauth2/v2.0/…` |
| Scope | `https://mail.google.com/` | siehe unten |
| Server | `imap.gmail.com:993`, `smtp.gmail.com:465` | `outlook.office365.com:993`, `smtp.office365.com:587` |
| Hinweis | Client-ID als „Desktop-App“; für die Veröffentlichung verlangt Google eine Prüfung des Scopes | Tenant `common` für private und Firmenkonten |

Bis OAuth fertig ist, geht Gmail bereits per IMAP mit einem App-Passwort.

## Microsoft OAuth2 im Detail

- Öffentliche Client-ID (eigene App-Registrierung in Entra ID, „Mobile & Desktop“).
- Scopes: `https://outlook.office.com/IMAP.AccessAsUser.All`,
  `https://outlook.office.com/POP.AccessAsUser.All`,
  `https://outlook.office.com/SMTP.Send`, `offline_access`.
- Login im System-Browser, Redirect auf `http://localhost:<port>`, PKCE.
- Refresh-Token im Schlüsselbund, Access-Token nur im Speicher.
- IMAP/POP3/SMTP authentifizieren dann per SASL `XOAUTH2`.

## PST-Import

`mail-pst` öffnet die Datei mit Microsofts `outlook-pst` (MIT, nur lesend) und
geht die Ordner unterhalb des sichtbaren Wurzelordners durch. Jede Mail wird aus
ihren MAPI-Eigenschaften neu als MIME-Nachricht gebaut: Sind die originalen
Transport-Kopfzeilen gespeichert, bleiben sie (ohne `Content-*`) erhalten; sonst
entstehen From/To/Cc/Subject/Date/Message-ID aus den Eigenschaften. Text, HTML
(oder aus RTF zurückgewonnenes HTML), eingebettete Bilder (`cid:`), Anhänge und
angehängte Mails werden übernommen. Werte aus der Datei werden vor dem Einsetzen
in Kopfzeilen von Steuerzeichen befreit.

Die Bibliothek ist `Rc`-basiert; das Lesen läuft deshalb in einem eigenen
Thread und reicht die Mails über einen kleinen Kanal an die Engine weiter, die
sie per IMAP APPEND hochlädt. Der Dateipfad bleibt auf der Rust-Seite; die
WebView bekommt nur Namen und Ordnervorschau. Tests nutzen kleine Beispieldateien
in `crates/mail-pst/tests/data` und prüfen, dass beschädigte Dateien nur Fehler
liefern.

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

1. **Grundgerüst**: Workspace, Tauri-App, Drei-Spalten-UI mit
   Demo-Daten, Avatar-Logik mit Initialen-Fallback.
2. IMAP lesend + SQLite-Cache + Konto-Dialog (Passwort), IMAP-Client aus Velo portiert.
3. SMTP-Versand + Editor (Neue E-Mail, Antworten, Allen antworten, Weiterleiten).
4. OAuth2 für Google (Gmail) und Microsoft, IMAP und SMTP.
5. POP3 mit lokalen Ordnern.
6. Portable Windows-ZIP und Installer (MSI, AppImage/deb).
7. Akzentfarben, moderne Schrift und Icons, anpassbare Menüleiste.
8. Favicon/BIMI-Abruf, Suche, Benachrichtigungen, sichere HTML-Ansicht.

Die weitere Planung nach Phasen steht in [ROADMAP.md](ROADMAP.md).
