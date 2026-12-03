# Briefkarsten

Schlanker Open-Source-Mailclient für Windows und Linux mit Outlook-artiger
Oberfläche, verschlüsseltem Offline-Speicher und automatischen Absender-Avataren.
Geschrieben in Rust (Tauri 2) mit einer Svelte-Oberfläche.
Aufbau: [ARCHITECTURE.md](ARCHITECTURE.md), Fahrplan: [ROADMAP.md](ROADMAP.md).

> **Testversion:** Briefkarsten ist noch in der Testphase. Fehler sind möglich,
> wichtige Mails bitte nicht nur hier verwalten.
>
> **Gmail:** „Mit Google anmelden“ funktioniert derzeit nicht. Die Google-Anmeldung
> ist noch nicht von Google freigegeben und nur für eingetragene Testkonten
> nutzbar. Andere Konten (IMAP mit Passwort, Microsoft) sind davon nicht betroffen.

![Briefkarsten](docs/screenshot.png)

## Herunterladen

Fertige Pakete stehen unter [Releases](../../releases):

| System | Datei |
|---|---|
| Windows | `…_x64-setup.exe` oder `…_x64_en-US.msi` (Installation), `Briefkarsten-portable-windows-x64.zip` (ohne Installation, Daten neben der EXE) |
| Linux | `.AppImage` (läuft überall), `.deb` (Debian, Ubuntu, Mint) |
| Arch Linux / CachyOS | `briefkarsten-…-x86_64.pkg.tar.zst` |

`SHA256SUMS.txt` enthält die Prüfsummen aller Dateien.

Vorabversionen (etwa `0.3.0-RC1`) stehen als „Pre-release“ unter Releases und
sind zum Testen gedacht. Die automatische Update-Suche bietet nur fertige
Versionen an.

Ab Version 0.2.0 sucht Briefkarsten selbst nach Updates. Unter
Einstellungen › Allgemein › Updates lässt sich wählen: **Aus**, **Benachrichtigen**
(Standard, Hinweis beim Start und alle 12 Stunden) oder **Automatisch** (im
Hintergrund laden und Signatur prüfen; installiert und neu gestartet wird erst,
wenn du in der Hinweisleiste „Jetzt neu starten“ wählst). Selbst aktualisieren können sich das Windows-Setup (`…_x64-setup.exe`) und
das AppImage; MSI, portable ZIP, `.deb` und Arch-Paket bekommen nur den Hinweis
mit Link zum Download. Dort steht auch die installierte Version.

## Funktionen

- **Konten:** IMAP und SMTP mit Passwort, Gmail per „Mit Google anmelden“ (derzeit
  nur für Testkonten, siehe oben),
  Microsoft (Outlook.com, Microsoft 365) per OAuth2 (Praxistest steht noch aus),
  mehrere Konten mit
  „Alle Posteingänge“
- **Lesen:** sichere HTML-Ansicht ohne Skripte, externe Bilder nur auf Wunsch,
  Linkprüfung beim Überfahren, Lesebereich rechts, unten oder aus,
  Unterhaltungsansicht, Kopfbereich bleibt beim Scrollen stehen, Zoom für den
  Mailtext (unten rechts; bei 100 % nur eine kleine Lupe, der Regler kommt beim Überfahren)
- **Liste:** Sortieren und Anordnen in einem Menü wie in Outlook, Schnellfilter
  Alle/Ungelesen/Markiert, Filter nach Tags (Mehrfachauswahl), Jahr bei
  älteren Mails
- **Ordnen:** Verschieben und Kopieren (auch per Drag & Drop), Archivieren mit
  einem Klick, Mehrfachauswahl mit Rückgängig, farbige Tags (auf dem
  Server gespeichert), Wiedervorlage, Regeln für neue Mails
- **Schreiben:** Antworten, Allen antworten, Weiterleiten (mit Anhängen),
  Schriftart und -größe, Editor maximieren oder in eigenem Fenster, Anhänge
  direkt öffnen und speichern, Signaturen je Konto (auch beim Antworten, je
  Konto einstellbar), Adressvorschläge, Postausgang für den Fall ohne Verbindung
- **Suchen:** Sofortfilter, Volltext auf dem Server, Suche über alle Ordner,
  Operatoren wie `from:`, `has:attachment`, `after:`
- **Außerdem:** Drucken und als PDF speichern, Import von Outlook-Datendateien
  (.pst), lokaler Kalender mit Einladungen aus Mails (neue Termine per Ziehen im
  Zeitraster, Termine per Drag and Drop verschieben, Klick ins Ganztägig-Feld
  legt einen ganztägigen Termin an), Adressbuch,
  Befehlspalette (Strg+K), helles und dunkles Design mit Akzentfarben (Mails im
  dunklen Modus abgedunkelt, abschaltbar),
  Textgröße in Prozent, alle Menüs anpassbar, Desktop-Benachrichtigungen per IMAP IDLE, Hinweis auf neue Mails
  am Taskleisten-Symbol und auf Wunsch Weiterlaufen im Infobereich (Tray)
- **Sicherheit:** Zugangsdaten im Schlüsselbund des Systems oder in einem Tresor
  mit Master-Passwort, Offline-Speicher vollständig verschlüsselt (SQLCipher),
  nur TLS-Verbindungen, siehe [Sicherheit](#sicherheit)

POP3 ist erst als Grundgerüst vorhanden.

![Dunkles Design](docs/modern-dark.png)

## Mails und Ordner verwalten

Rechtsklick auf eine Mail öffnet ein Menü mit Antworten, Weiterleiten,
Gelesen/Ungelesen, Markieren, Verschieben, Kopieren, Junk und Löschen.
Mails lassen sich auch auf einen Ordner ziehen (mit Strg: kopieren).
Rechtsklick auf einen Ordner: Unterordner anlegen, umbenennen, verschieben,
löschen. Externe Bilder lassen sich je Absender oder Domain immer erlauben
(Einstellungen › Datenschutz).

Die obere Menüleiste enthält Neue E-Mail, Antworten, Allen antworten,
Weiterleiten, Löschen, Archivieren, Markieren, Gelesen/Ungelesen, Tag,
Wiedervorlage, Drucken/PDF und Senden/Empfangen. Unter Einstellungen › Menüs
(oder über das Zahnrad daneben) lassen sich alle Menüs anpassen: die obere
Menüleiste, die Symbolleiste im Lesebereich, die Schnellaktionen in der
Mailliste (unter anderem Tag) und die Schaltflächen der Mehrfachauswahl. Jedes
Menü lässt sich dort aufklappen. Je Eintrag: ein- oder ausblenden, umsortieren,
nur Symbol oder Symbol und Text. Beim Kontextmenü lassen sich Einträge ein- und
ausblenden und umsortieren. Das Hauptmenü (☰) führt zu Konten, PST-Import,
Tags, Regeln und den Einstellungen. Fast alles geht auch über
die Befehlspalette (Strg+K).

![Rechtsklick-Menü](docs/context-menu.png)

**Sortieren und Filtern:** Oben rechts über der Liste sitzt das Sortiermenü
(Anordnen nach Datum, Von, An, Betreff …, auf- oder absteigend, Unterhaltungen).
Links daneben filtern Alle, Ungelesen und Markiert die Liste sofort; ein
Rechtsklick darauf schaltet zwischen Text und Symbolen um. Das Etikett-Symbol
filtert nach einem oder mehreren Tags.

**Unterhaltungen:** „Als Unterhaltungen anzeigen“ im Sortiermenü fasst Mails mit gleichem Betreff (ohne „AW:“, „WG:“ usw.) im selben
Ordner zu einer Zeile zusammen. Der Zähler vor dem Betreff klappt die übrigen
Mails darunter auf. Gilt bei Sortierung nach Datum.

**Postausgang:** Ist der Postausgangsserver beim Senden nicht erreichbar, landet
die fertige Mail im Postausgang (verschlüsselt in der Kontodatei) und wird beim
nächsten Abgleich automatisch gesendet. Jedes Konto hat dafür einen Ordner
„Postausgang“ unter „Gesendet“, mit der Zahl wartender Mails. Er verhält sich
wie ein normaler Ordner: Die Liste zeigt Empfänger, Betreff und Zeit, eine
geöffnete Mail lässt sich mit „Jetzt senden“ sofort verschicken, mit
„Bearbeiten“ im Editor ändern (sie wird dabei nicht nebenher gesendet) oder mit
„Senden abbrechen“ entfernen. Lehnt der Server eine Mail ab (etwa unbekannter Empfänger), steht der
Grund dabei; nach drei Fehlversuchen wird sie nur noch per Hand erneut versucht.

**Regeln:** Einstellungen › Regeln (oder Rechtsklick aufs Konto). Je Regel:
Absender, Empfänger, Betreff enthält … und/oder „mit Anhang“, dann verschieben,
als gelesen markieren, markieren (Fähnchen). Regeln laufen beim Abgleich auf neue Mails
im Posteingang, auch bei geschlossenem Fenster, und liegen verschlüsselt in der
Kontodatei. „Jetzt auf Posteingang anwenden“ sortiert auch vorhandene Mails.

**Wiedervorlage:** Rechtsklick auf eine Mail › Wiedervorlage › Später heute,
Morgen, Am Wochenende, Nächste Woche oder In einem Monat. Die Mail wandert in
den Ordner „Wiedervorlage“ und kommt zum Zeitpunkt (beim nächsten Abgleich, also
spätestens nach fünf Minuten) zurück in ihren Ordner. Der Ordner trägt ein
Uhrensymbol, jede Mail darin zeigt, wann sie zurückkommt. Wird sie vorher von
Hand verschoben, bleibt sie dort.

**Lesen:** Aktionen, Betreff, Absender, Tags, Einladungen, Anhänge und
Hinweise bleiben oben stehen, nur der Mailtext scrollt. Unten rechts vergrößert
oder verkleinert ein Regler den Mailtext (50 bis 200 %), ein Klick auf die
Prozentzahl setzt ihn zurück. Die Größe der ganzen Oberfläche stellst du unter
Einstellungen › Darstellung › Textgröße ein.

**Schreiben:** Im Editor gibt es Schriftart (alle installierten Systemschriften) und -größe, Maximieren (die Liste
wird ausgeblendet) und ein eigenes Fenster für die Mail. Angehängte Dateien
lassen sich vor dem Senden mit einem Klick öffnen oder in Downloads speichern.
Ob die Signatur auch beim Antworten eingefügt wird, stellst du je Konto unter
Einstellungen › Konten ein.

**Tags:** Rechtsklick auf eine Mail › Tag. Tags sind farbige
Markierungen und liegen als IMAP-Schlüsselwörter auf dem Server, sind also auf
allen Geräten gleich. Die fünf Standard-Tags entsprechen den Schlagwörtern
von Thunderbird ($label1 bis $label5). Name und Farbe stellst du unter
Einstellungen › Tags ein, Regeln können Tags automatisch setzen.
Server, die keine eigenen Schlüsselwörter speichern, melden das beim Setzen.

**Drucken und PDF:** Strg+P, das Druckersymbol über der Mail oder Rechtsklick ›
„Drucken / als PDF …“. Gedruckt wird die Mail mit Kopf (Betreff, Von, An, Cc,
Datum, Anhänge). Als PDF speichern geht über den Druckdialog des Systems
(Windows: „Microsoft Print to PDF“, Linux: „In Datei drucken“). Externe Bilder
erscheinen nur, wenn sie für die Mail geladen wurden.

## Outlook-Datendateien (.pst) importieren

Hauptmenü › „PST-Datei importieren …“ (oder Rechtsklick auf ein IMAP-Konto).
Nach der Dateiauswahl zeigt Briefkarsten die Ordner der Datei mit der Zahl
ihrer Mails. Der Import lädt alle Mails in einen neuen Ordner
„PST-Import <Dateiname>“ des gewählten Kontos hoch, die Ordnerstruktur bleibt
darunter erhalten, Gelesen/Ungelesen ebenso. Bestehende Ordner werden nicht
angefasst. Kontakte, Termine und Aufgaben werden übersprungen. Unterstützt
werden Unicode-PST (Outlook 2003 und neuer) und ältere ANSI-Dateien;
gelesen wird mit Microsofts Bibliothek
[outlook-pst](https://github.com/microsoft/outlook-pst-rs) (MIT).

## Suche

Tippen im Suchfeld filtert die angezeigte Liste sofort. **Eingabe** sucht
im aktuellen Ordner auf dem Server (Volltext, bei Gmail mit der Gmail-Suche),
**Umschalt+Eingabe** sucht in allen zwischengespeicherten Ordnern aller Konten.
Treffer zeigen ihren Ordner; **Esc** oder „Suche beenden“ führt zurück.

Operatoren grenzen ein, im Sofortfilter, in der Serversuche und in allen Ordnern
(beim Klick ins Suchfeld erscheint eine Übersicht zum Anklicken):

| Operator | Bedeutung |
|---|---|
| `from:anna` / `von:` | Absender enthält „anna“ |
| `to:tobi` / `an:` | Empfänger enthält „tobi“ |
| `subject:"Rechnung März"` / `betreff:` | Betreff enthält den Text |
| `has:attachment` / `hat:anhang` | nur Mails mit Anhang |
| `is:unread`, `is:read`, `is:flagged` | ungelesen, gelesen, markiert |
| `after:2024-01-01`, `before:31.03.2024` | ab bzw. vor einem Tag |
| `-wort` | Wort darf nicht vorkommen |

Bei Gmail wird die Anfrage in Gmails eigene Suchsprache übersetzt.

![Suche in allen Ordnern](docs/search.png)

Gelesen und Markierung aus anderen Programmen kommen für den Posteingang
per IMAP IDLE an, für den angezeigten Ordner außerdem beim Öffnen, wenn das
Fenster in den Vordergrund kommt, und alle zwei Minuten.

## Sicherheit

- Passwörter und die Cache-Schlüssel liegen nur im Schlüsselbund des Systems
  (Windows-Anmeldeinformationsverwaltung, unter Linux Secret Service wie GNOME Keyring oder KWallet).
- Der Offline-Cache liegt je Konto in einer eigenen Datei (`cache/mail-<konto>.db`) mit eigenem,
  zufälligem 256-Bit-Schlüssel; Kontakte und Kalender in `cache/local.db`. Alle Dateien sind mit
  SQLCipher 4 vollständig verschlüsselt (AES-256, HMAC-SHA512 je Seite). Wird ein Konto entfernt,
  werden Datei und Schlüssel gelöscht.
- `accounts.json` enthält nur Server und Benutzernamen.
- Verbindungen nur über TLS oder STARTTLS, Zertifikate werden gegen den Systemspeicher geprüft.
- HTML-Mails werden vor der Anzeige bereinigt (keine Skripte, Formulare, eingebetteten
  Rahmen) und in einem abgeschotteten Rahmen mit eigener Content-Security-Policy
  (`default-src 'none'`) gezeigt. Skripte aus Mails laufen damit nie, auch nicht unter Linux,
  wo der Rahmen für die Linkprüfung Ereignis-Handler der Oberfläche zulassen muss.
- Ein losgelöstes Editor-Fenster bekommt seinen Inhalt nur im Arbeitsspeicher übergeben.
- Updates werden nur installiert, wenn ihre Signatur zum öffentlichen Schlüssel in
  `src-tauri/updater.pub` passt. Der private Schlüssel liegt nur als GitHub-Secret vor.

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

## Anmeldung mit Google und Microsoft (OAuth2)

Die Client-IDs kommen nicht ins Repository. Beim Bauen werden sie so eingebunden:

- `oauth/google.json`: die JSON-Datei aus der Google Cloud Console
  (OAuth-Client vom Typ „Desktop-App“), unverändert hineinkopieren,
- `oauth/microsoft.json`: `{ "client_id": "…" }` aus der App-Registrierung in Entra ID,
- oder als Umgebungsvariablen `BRIEFKARSTEN_GOOGLE_CLIENT_ID`,
  `BRIEFKARSTEN_GOOGLE_CLIENT_SECRET`, `BRIEFKARSTEN_MICROSOFT_CLIENT_ID` (z. B. CI-Secrets).

Der Ordner `oauth/` ist per `.gitignore` ausgeschlossen. Ohne Client-ID sind die
Anmelde-Knöpfe ausgegraut, die Passwort-Anmeldung geht weiterhin.

### Microsoft-App registrieren (kostenlos, für outlook.com, hotmail, live)

Ein rein privates Microsoft-Konto kann keine Apps registrieren (Fehler AADSTS16000,
es fehlt ein Verzeichnis). Nötig ist ein Konto in einem Microsoft-Entra-Verzeichnis,
etwa ein Arbeits-, Schul- oder Vereinskonto mit Microsoft 365, ein Gastzugang mit der
Rolle „Anwendungsentwickler“ oder ein kostenloses Azure-Konto. Die registrierte App
funktioniert danach für alle privaten Konten.

1. https://entra.microsoft.com öffnen und mit diesem Konto anmelden.
2. **Anwendungen › App-Registrierungen › Neue Registrierung**, Name „Briefkarsten“.
3. **Unterstützte Kontotypen**: „Konten in einem beliebigen Organisationsverzeichnis
   und persönliche Microsoft-Konten“. Wer nur „Persönliche Microsoft-Konten“ wählt,
   trägt in `microsoft.json` zusätzlich `"tenant": "consumers"` ein.
4. **Umleitungs-URI**: Plattform „Öffentlicher Client/nativ (mobil und Desktop)“,
   `http://localhost`. Danach unter **Authentifizierung** noch `http://127.0.0.1`
   hinzufügen. Den Port wählt die App beim Anmelden selbst, Microsoft ignoriert ihn.
5. **API-Berechtigungen › Microsoft Graph › Delegiert**: `IMAP.AccessAsUser.All`,
   `SMTP.Send`, `offline_access`, `openid`, `email`.
6. Die **Anwendungs-ID (Client)** in der App unter **Einstellungen › Konten › Eigene
   Microsoft-App** eintragen (gespeichert in `oauth.json` im Datenordner) oder für
   den Build in `oauth/microsoft.json`: `{ "client_id": "…" }`. Ein geheimer
   Clientschlüssel ist nicht nötig (PKCE).

Private Konten verbinden sich mit `outlook.office365.com` (IMAP) und
`smtp-mail.outlook.com` (SMTP), Firmenkonten mit `smtp.office365.com`.

## Releases

Versionsnummern steigen in kleinen Schritten: Fehlerbehebungen und kleinere
Neuerungen erhöhen die letzte Stelle (0.2.0 → 0.2.1), nur große Änderungen die
mittlere. Die Nummer wird vor jedem Release mit dem Maintainer abgesprochen.

Ein neuer Release entsteht über ein Tag: Version in `src-tauri/tauri.conf.json`
und `Cargo.toml` anheben, dann z. B. `git tag v0.2.0 && git push origin v0.2.0`.
Die CI baut alle Pakete und legt unter „Releases“ einen Eintrag mit portablem ZIP,
MSI, Setup-EXE, AppImage, deb, Arch-Paket und `SHA256SUMS.txt` an. Passt das Tag
nicht zur Version, bricht der Release ab.

Ohne Kommandozeile geht es auch per Hand: auf GitHub unter „Actions › Build ›
Run workflow“ den Zweig `main` wählen und „Release“ ankreuzen. Das Tag entsteht
dann aus der Version in `tauri.conf.json`. Ein auf github.com schon angelegtes
Release bekommt die Dateien nachträglich angehängt.
Bricht nur der letzte Schritt „release“ ab (etwa weil die Actions-Minuten
aufgebraucht waren), genügt später auf der Seite des Laufs „Re-run failed jobs“;
die schon gebauten Pakete werden wiederverwendet.

Für das Auto-Update braucht die CI die Secrets `TAURI_SIGNING_PRIVATE_KEY` und
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (erzeugt mit `npx @tauri-apps/cli signer generate`);
der öffentliche Schlüssel gehört nach `src-tauri/updater.pub`. Dann signiert sie Setup
und AppImage und legt `latest.json` ins Release. Die App fragt immer das neueste
reguläre Release ab.

Vorabversionen bekommen eine Version mit Bindestrich, etwa `0.3.0-RC1`. Die CI legt
sie als „Pre-release“ an, ohne `latest.json`, damit das Auto-Update sie nicht
verteilt. Unter Windows entsteht dann nur das Setup, denn das MSI kennt nur rein
numerische Versionen; das Arch-Paket heißt `0.3.0rc1` und sortiert vor `0.3.0`.

Pull Requests und Pushes auf `main` prüfen nur unter Linux (Oberfläche, Tests,
Sicherheitsprüfung). Windows- und Arch-Pakete baut die CI nur bei einem Release
oder per „Run workflow“, um Actions-Minuten zu sparen.

## Arch Linux / CachyOS

Der CI-Build erzeugt zusätzlich ein natives Paket `briefkarsten-<version>-1-x86_64.pkg.tar.zst`
(Artefakt `briefkarsten-arch`). Installieren mit:

    sudo pacman -U briefkarsten-*.pkg.tar.zst

Selbst bauen geht aus dem Repository heraus:

    cd packaging/arch && makepkg -si

Für den Schlüsselbund braucht es unter KDE Plasma `kwallet` (bei CachyOS meist
schon da), unter GNOME `gnome-keyring`. Alternativ den Tresor mit Master-Passwort
nutzen.

## Portable Windows-Version

Der GitHub-Actions-Build (`.github/workflows/build.yml`) erzeugt
`Briefkarsten-portable-windows-x64.zip`: entpacken, `Briefkarsten.exe` starten.
Die EXE ist immer portabel: Alle Daten liegen in `data\` daneben, eine
`portable.txt` ist nicht nötig. Unter Einstellungen › Datenschutz lässt sich ein
anderer Datenordner wählen; Briefkarsten kopiert die Daten beim Neustart dorthin. Beim ersten Start wählt man zwischen Master-Passwort
(funktioniert auf jedem Rechner) und dem Windows-Schlüsselbund. Voraussetzung ist
die WebView2-Laufzeit, die bei Windows 10 und 11 dabei ist.

Damit der CI-Build Google-Login enthält, den Inhalt von `oauth/google.json` als
Repository-Secret `GOOGLE_OAUTH_JSON` hinterlegen (für Microsoft entsprechend
`MICROSOFT_OAUTH_JSON`). Ohne Secret wird trotzdem gebaut, nur ohne diese Knöpfe.

## Benachrichtigungen unter Windows

Windows zeigt Benachrichtigungen nur für Apps mit registrierter AppUserModelID.
Briefkarsten trägt sie beim Start unter
`HKCU\Software\Classes\AppUserModelId\org.briefkarsten.app` ein (Name und Symbol,
keine Administratorrechte). Unter Einstellungen › Darstellung lässt sich eine
Probe-Benachrichtigung senden.

## Tests

```sh
cargo test --workspace
# zusätzlich gegen einen echten IMAP-Server (z. B. lokales Dovecot):
BRIEFKARSTEN_TEST_IMAP=localhost:993:tls:benutzer:passwort cargo test -p mail-imap --test dovecot
BRIEFKARSTEN_TEST_SMTP=localhost:587:starttls:benutzer:passwort:empfaenger@example.org cargo test -p mail-smtp --test server
# XOAUTH2 mit einem gültigen Zugriffstoken:
BRIEFKARSTEN_TEST_IMAP_OAUTH=localhost:993:tls:benutzer:token cargo test -p mail-imap --test dovecot
BRIEFKARSTEN_TEST_SMTP_OAUTH=localhost:587:starttls:benutzer:token:empfaenger@example.org cargo test -p mail-smtp --test server
npm --prefix ui test      # Editor-Logik (Antworten, Adressen, Klartext)
```

`tools/testmail/fill-maildir.py` füllt ein Maildir mit 40 Testnachrichten.

## Lizenz

MIT OR Apache-2.0
