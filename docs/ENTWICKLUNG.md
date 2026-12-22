# Briefkarsten: Entwicklung

Bauen, Anmeldung per OAuth2, Releases und Tests. Aufbau: [ARCHITECTURE.md](../ARCHITECTURE.md).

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

Die Download-Knöpfe oben in der README zeigen direkt auf die Dateien einer Version.
Nur bei fertigen Versionen die Versionsnummer dort mit anheben; Vorabversionen
(`0.3.6-RC1`) ändern die Knöpfe nicht, sie zeigen weiter auf die letzte fertige Version.

Versionsnummern steigen in kleinen Schritten: Fehlerbehebungen und kleinere
Neuerungen erhöhen die letzte Stelle (0.2.0 → 0.2.1), nur große Änderungen die
mittlere. Die Nummer wird vor jedem Release mit dem Maintainer abgesprochen.

Ein neuer Release entsteht über ein Tag: Version in `src-tauri/tauri.conf.json`,
`Cargo.toml`, `ui/package.json` (samt Lockfiles) und `packaging/arch/PKGBUILD` anheben, dann z. B. `git tag v0.2.0 && git push origin v0.2.0`.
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

### Testausgabe „Briefkarsten Neu“

Der Zweig mit dem neuen Design baut eine eigene App (Kennung `org.briefkarsten.neu`). Pakete ohne
Release entstehen über „Actions › Build › Run workflow“ mit diesem Zweig und ohne „Release“; sie
liegen danach als `briefkarsten-neu-windows`, `briefkarsten-neu-linux` und `briefkarsten-neu-arch`
auf der Seite des Laufs. Signiert wird nicht, weil sich diese Ausgabe nicht selbst aktualisiert.

Die Symbole in `src-tauri/icons` sind fertig gezeichnet. `tauri icon` nicht darauf anwenden, sonst
gehen die kleinen Größen verloren.

## CI-Secrets für die Anmeldung

Damit der CI-Build Google-Login enthält, den Inhalt von `oauth/google.json` als
Repository-Secret `GOOGLE_OAUTH_JSON` hinterlegen (für Microsoft entsprechend
`MICROSOFT_OAUTH_JSON`). Ohne Secret wird trotzdem gebaut, nur ohne diese Knöpfe.

## Arch-Paket selbst bauen

    cd packaging/arch && makepkg -si

## Tests

```sh
cargo test --workspace   # prüft die Rechtschreibung mit, falls hunspell-Wörterbücher installiert sind
# zusätzlich gegen einen echten IMAP-Server (z. B. lokales Dovecot):
BRIEFKARSTEN_TEST_IMAP=localhost:993:tls:benutzer:passwort cargo test -p mail-imap --test dovecot
BRIEFKARSTEN_TEST_SMTP=localhost:587:starttls:benutzer:passwort:empfaenger@example.org cargo test -p mail-smtp --test server
# XOAUTH2 mit einem gültigen Zugriffstoken:
BRIEFKARSTEN_TEST_IMAP_OAUTH=localhost:993:tls:benutzer:token cargo test -p mail-imap --test dovecot
BRIEFKARSTEN_TEST_SMTP_OAUTH=localhost:587:starttls:benutzer:token:empfaenger@example.org cargo test -p mail-smtp --test server
npm --prefix ui test      # Oberflächen-Logik (Editor, Statusanzeige, Minispiel …)
                          # minigame.bot.test.ts: Testspieler, prüft Runden ohne Schaden
```

Arbeitsspeicher messen (Linux, Dovecot mit Testmails, automatisiert über
tauri-driver): siehe [tools/speicher/README.md](../tools/speicher/README.md).

Schnappschuss der Mail-Auswertung (`crates/mail-core/fixtures/parse_snapshot.txt`)
nach gewollten Änderungen neu schreiben:
`UPDATE_SNAPSHOT=1 cargo test -p mail-core --test parse_snapshot`.
Die Online-Linkprüfung testet Normalisierung, Varianten (Beispiele aus Googles Doku) und das
Auswerten der Antwort in `crates/mail-auth/src/safebrowsing.rs`, den Zwischenspeicher der
Oberfläche in `ui/src/lib/safebrowsing.test.ts`; eine echte Abfrage an Google läuft in den
Tests nicht.

Die Phishing-Prüfung hat eigene Tests in `crates/mail-core/src/phishing.rs`,
der Favicon-Cache in `src-tauri/src/favicons.rs`, das Absenderbild der
Benachrichtigungen in `src-tauri/src/notify_avatar.rs`, die Wichtigkeit in
`crates/mail-core/src/parse.rs` und `crates/mail-smtp/src/lib.rs`, die gemerkte Fensterlage
(Monitorprüfung, Datei) in `src-tauri/src/winstate.rs`, das Anpassen der Ordner-Gesamtzahl in
`crates/mail-store/src/lib.rs`. Seit 0.3.6 kommen dazu: Hauptdomain fürs Logo in
`crates/avatar/src/lib.rs`, Symbolsuche auf der Startseite und erlaubte Adressen in
`src-tauri/src/favicons.rs`, DMARC-Bestätigung (`sender_verified`) in
`crates/mail-core/src/phishing.rs`, List-Unsubscribe in `crates/mail-core/src/parse.rs`,
blockierte Absender in `src-tauri/src/engine/blocked.rs`, die Offline-Warteschlange in
`src-tauri/src/engine/offline.rs` und `engine.rs` (Test `offline_aktion_wird_nachgeholt`
mit einem Backend, das ohne Netz nicht verbindet), Postausgang mit Sendezeitpunkt in
`crates/mail-store/src/lib.rs` und die Desktop-Dateien für den Taskleisten-Zähler in
`src-tauri/src/tray.rs`, die Fehlerarten für die Statusanzeige in
`src-tauri/src/engine/status.rs` und „möglicherweise gesendet“ (`outbox_stop`) in
`crates/mail-store/src/lib.rs`. Seit 0.4 prüft `engine.rs` mit nachgestelltem Server, dass
eine Mail auf allen Sendewegen zugleich nur einmal rausgeht, dass abgelehntes Verschieben die
Mail zurückbringt, der Abgleich Fehlendes nachholt und gemerkte Aktionen nach einer neuen
UIDVALIDITY verfallen; `cache.rs` prüft das Beiseitelegen
unlesbarer Dateien und `lib.rs`, dass die Liste riskanter Anhänge zu `attachments.ts` passt.
Den Offline-Zeitraum im Folgeabgleich prüft `crates/mail-imap/tests/dovecot.rs` am echten Server,
ebenso, dass von einem Entwurf nie mehr als eine Fassung liegen bleibt (`drafts_without_header_search`);
`engine.rs` prüft dasselbe mit einem Server, dessen Suche nichts findet. In der Oberfläche
prüft `settings.test.ts` unter anderem die Zähler je Ordner (Standard „Entwürfe“ = alle). Weiter
prüfen `darkmail.test.ts` (dunkler Modus für Mails, mit jsdom), `avatar.test.ts`
(gleiche Avatare wie das Rust-Crate), `quit.test.ts` (Beenden mit Rückfrage) und
`dialogbox.test.ts` (Einstellungsfenster verschieben und an Rändern und Ecken vergrößern), `snooze.test.ts` (Zeiten für
Später senden und „Ohne Antwort erinnern“) und `linkcheck.test.ts` (auch `splitUrl` für die
Linkleiste); `darkmail.test.ts` prüft zudem moderne Farbangaben (oklch, lab …) und das
Erkennen schon dunkler Mails, helle Inseln darin und den durchsichtigen Seitenhintergrund. `syncstatus.test.ts` prüft die Statusanzeige: offline grau
statt rot, Ordnerfehler ohne roten Ring, Fehler bis zur nächsten Antwort des Servers und
jede Meldung nur einmal. `folders.test.ts` prüft auch die eigene Reihenfolge der Ordner,
`tooltip.test.ts` Lage und Wegfall der Kurzhinweise, `accounts.test.ts` die Kontenauswahl. Das
Aufteilen langer Werte im Schlüsselbund prüft `crates/mail-auth/src/secrets.rs` mit einem Speicher,
der wie Windows höchstens 2560 Byte annimmt. Die Übernahme aus dem bisherigen Briefkarsten prüfen
`src-tauri/src/engine/takeover.rs` (nichts doppelt, alter Ordner Byte für Byte gleich),
`src-tauri/src/takeover.rs` (LevelDB, Suche nach dem alten Programm), `crates/mail-store/src/lib.rs`
(Kopie einer geöffneten Datenbank) und `takeover.test.ts` (Einstellungen zusammenführen);
`reorder.test.ts` prüft das Sortieren per Ziehen, `portal.test.ts` die Lage der schwebenden Leiste.

Die Mock-Daten im Browser-Modus enthalten eine Mail mit hoher und eine mit niedriger
Wichtigkeit; „Beenden“ im Menü neben „Neue Mail“ zeigt dort die Rückfrage, weil der Mock-Postausgang
zwei Mails hat.

Die Adresse `http://localhost:5173/?uebernahme` zeigt die Meldung nach der Übernahme aus dem bisherigen
Briefkarsten, `?uebernahme=tresor` die Frage nach dessen Master-Passwort.

Im Browser-Modus (`npm --prefix ui run dev`) lassen sich Ereignisse nachstellen,
etwa für die Statusanzeige:
`bkEmit("mail://sync", { account_id: "demo", running: true })` oder
`bkEmit("mail://error", { account_id: "demo", message: "keine Verbindung", kind: "offline" })`,
`bkEmit("mail://error", { account_id: "demo", message: "Protokollfehler: no response", kind: "server", folder: "INBOX" })`
oder `bkEmit("mail://online", { account_id: "demo" })`.
Die Mock-Mail „Ihr Paket kommt heute“ zeigt den Phishing-Hinweis, beim Überfahren
ihrer Links die Linkleiste in allen drei Stufen. Ist unter Einstellungen › Datenschutz die
Online-Prüfung an, antwortet der Mock nach 900 ms (änderbar mit `window.bkMockDelay`) und
meldet die Adresse mit `secure-login.xyz` als Phishing. Die GitHub-Mail bietet „Abbestellen“ an,
im Mock-Postausgang liegt eine geplante Mail.

`tools/testmail/fill-maildir.py` füllt ein Maildir mit 40 Testnachrichten.
