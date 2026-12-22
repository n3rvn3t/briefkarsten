<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="112" alt="Briefkarsten-Logo">
</p>
<h1 align="center">Briefkarsten</h1>
<p align="center">
  Schlanker Open-Source-Mailclient für Windows und Linux, mit ruhiger, klassisch aufgebauter Oberfläche,<br>
  verschlüsseltem Offline-Speicher und automatischen Absender-Logos.
</p>

<p align="center">
  <a href="https://github.com/n3rvn3t/briefkarsten/releases/download/v0.3.6/Briefkarsten_0.3.6_x64-setup.exe"><img src="https://img.shields.io/badge/Windows-Setup-0f6cbd?style=for-the-badge&logo=windows&logoColor=white" alt="Windows-Setup herunterladen"></a>
  <a href="https://github.com/n3rvn3t/briefkarsten/releases/download/v0.3.6/Briefkarsten-portable-windows-x64.zip"><img src="https://img.shields.io/badge/Windows-Portable-0f6cbd?style=for-the-badge&logo=windows&logoColor=white" alt="Portable Windows-Version herunterladen"></a>
</p>
<p align="center">
  <a href="https://github.com/n3rvn3t/briefkarsten/releases/download/v0.3.6/Briefkarsten_0.3.6_amd64.AppImage"><img src="https://img.shields.io/badge/Linux-AppImage-f2a100?style=for-the-badge&logo=linux&logoColor=white" alt="Linux-AppImage herunterladen"></a>
  <a href="https://github.com/n3rvn3t/briefkarsten/releases/download/v0.3.6/Briefkarsten_0.3.6_amd64.deb"><img src="https://img.shields.io/badge/Debian%20%2F%20Ubuntu-.deb-a80030?style=for-the-badge&logo=debian&logoColor=white" alt="Debian-Paket herunterladen"></a>
  <a href="https://github.com/n3rvn3t/briefkarsten/releases/download/v0.3.6/briefkarsten-0.3.6-1-x86_64.pkg.tar.zst"><img src="https://img.shields.io/badge/Arch%20%2F%20CachyOS-pkg-1793d1?style=for-the-badge&logo=archlinux&logoColor=white" alt="Arch-Paket herunterladen"></a>
</p>
<p align="center">
  Version 0.3.6 · <a href="../../releases">Alle Versionen</a> · <a href="docs/ANLEITUNG.md">Anleitung</a>
</p>

![Briefkarsten](docs/screenshot.png)

> **Dieser Zweig ist „Briefkarsten Neu“** (Testausgabe 0.4.0-neu5): das neue Design als eigene
> App. Sie läuft neben dem bisherigen Briefkarsten, übernimmt beim ersten Start dessen Konten und
> Einstellungen (dort ändert sich nichts) und sucht nicht selbst nach Updates. Die Download-Knöpfe oben führen zur letzten fertigen
> Version mit dem bisherigen Design; die Pakete der Testausgabe entstehen über „Actions › Build“.

> **Testphase:** Fehler sind möglich, wichtige Mails bitte nicht nur hier verwalten.
> „Mit Google anmelden“ ist noch nicht von Google geprüft: Google zeigt einen
> Warnhinweis, und bis zur Prüfung können sich höchstens 100 Konten anmelden.
> Gmail mit App-Passwort, IMAP mit Passwort und Microsoft sind davon nicht betroffen.

## Funktionen

- **Ansicht:** Ordner, Mailliste und Lesebereich (rechts, unten oder aus). Die Liste zeigt Karten und wechselt zur Tabelle, sobald genug Platz ist, oder bleibt fest bei einer der beiden Formen. In der Tabelle haben Ungelesen, Von, Betreff, Textauszug, Tags, Markierung, Wichtigkeit, Anhang, Konto, Ordner und Datum eigene Spalten, die sich ein- und ausschalten, verschieben und in der Breite ändern lassen. Dichte (kompakt, normal, luftig) und Gruppen nach Tagen sind wählbar, die Gruppen lassen sich einklappen. Ungelesene Mails stehen in kräftiger Schrift. Die Ordnerleiste klappt zu Symbolen ein, Ordner lassen sich je Konto per Ziehen anordnen und unter „Mehr“ ausblenden, rechts lässt sich eine Tagesspalte mit Absender, Monatskalender und Terminen einblenden
- **Konten:** IMAP und SMTP mit Passwort, Gmail per App-Passwort (Server vorausgefüllt) oder OAuth2, Microsoft (Outlook.com, Microsoft 365) per OAuth2, weitere Absenderadressen je Konto mit Auswahl im Feld „Von“ (Antworten gehen von der angeschriebenen Adresse raus), mehrere Konten mit „Alle Posteingänge“, Reihenfolge per Ziehen, fehlende Ordner Gesendet, Entwürfe und Papierkorb werden auf neuen Postfächern angelegt
- **Lesen:** sichere HTML-Ansicht ohne Skripte, externe Bilder nur auf Wunsch, Linkprüfung, Phishing-Hinweis (Anzeigename gegen Absender-Domain, SPF/DKIM/DMARC), Spam-Verdacht, Unterhaltungen, Zoom für den Mailtext, dunkler Modus mit heller Schrift auf dunklem Grund und farbechten Logos und Bildern, Mails mit eigener dunkler Darstellung bleiben unverändert (helle Flächen mit heller Schrift darin werden abgedunkelt), Mails gehen nahtlos in den Lesebereich über, einzelne Mails per Sonne/Mond hell zeigen, Linkleiste unten im Lesebereich mit Linkprüfung, auf Wunsch zusätzlich online über Google Safe Browsing (eigener API-Schlüssel, nur Hash-Präfixe verlassen den Rechner), Newsletter abbestellen, Wichtigkeit hoch/niedrig in der Mailliste
- **Ordnen:** Verschieben und Kopieren per Drag & Drop (die gezogene Mail schrumpft zu einem kleinen Kärtchen, die Zielordner bleiben sichtbar), Archivieren, mehrere Mails auf einmal bearbeiten (Anzahl und Aktionen im Lesebereich), farbige Tags, Wiedervorlage (auch „Ohne Antwort erinnern“), Regeln für neue Mails, Papierkorb und Junk nach 7, 14, 30 oder 90 Tagen von selbst leeren (anfangs aus), Absender oder ganze Domains blockieren, ohne Verbindung wirken Gelesen, Markieren, Verschieben und Löschen sofort und werden später nachgeholt (lehnt der Server ab, liegt die Mail wieder im alten Ordner), Zähler je Ordner wählbar (ungelesene oder Gesamtzahl wie „Entwürfe [10]“)
- **Schreiben:** Antworten und Weiterleiten mit Gestaltung und Bildern der Originalmail, Rechtschreibprüfung für Deutsch und Englisch mit den Wörterbüchern des Systems (nur auf dem Rechner, abschaltbar), Schriftart, -größe und -farbe, Bilder im Text, Emojis, Formatierungsleiste unter dem Text, darüber oder schwebend am markierten Text, eigenes Fenster, Anhänge (Speichern fragt nach dem Ziel), Signaturen und Anzeigename je Konto, Empfänger-Verlauf je Konto mit Avataren (zuletzt angeschriebene zuerst, Avatare abschaltbar), Wichtigkeit hoch oder niedrig, Anhang-Erinnerung, Senden rückgängig, Später senden (Zeitpunkt im Postausgang sichtbar und änderbar), Postausgang ohne Verbindung (reißt die Verbindung beim Senden ab, wird die Mail als „möglicherweise gesendet“ angehalten statt doppelt verschickt), andere Mails lesen während des Schreibens (der Entwurf landet automatisch in „Entwürfe“, „Verwerfen“ löscht ihn dort), beim Beenden werden offene Mails als Entwurf gesichert und die App fragt nach, wenn noch etwas im Postausgang liegt
- **Suchen:** Sofortfilter über den ganzen Text der lokal gespeicherten Mails (auch offline), Volltext auf dem Server, alle Ordner, Operatoren wie `from:` oder `has:attachment`
- **Cache:** Größe je Konto unter Einstellungen › Konten, mit „Komprimieren“ und „Cache leeren“
- **Sparsam:** Mailliste rendert nur die sichtbaren Zeilen, Hardwarebeschleunigung abschaltbar (dann auch ohne Animationen), unter Windows weniger Speicher bei minimiertem Fenster, im Infobereich ohne geladene Oberfläche. Gemessen etwa 280 MB statt 680 MB nach dem Start und 136 MB im Infobereich
- **Außerdem:** Absender-Logos als runde Avatare (Symbole mit eigenem Grund füllen den Kreis ganz aus), Kalender mit Einladungen, Adressbuch, PST-Import, Drucken und PDF, ein gemeinsames Feld „Suche und Befehle“ (Strg+F oder Strg+K), Statuszeile unten in der Ordnerleiste (offline als ruhiger grauer Ring statt Fehler, Fehler nach Art unterschieden, Fehler einzelner Ordner nur als Hinweis), Schnellaktionen beim Überfahren, helles und dunkles Design mit frei wählbarer Akzentfarbe, eigene Fensterleiste in der Farbe der App (oder die des Systems), Kurzhinweise, Auswahllisten, Kalender- und Farbauswahl im selben Design, Fenster öffnet sich mit gemerkter Größe, Position und maximiert, Tray (Linksklick öffnet, Rechtsklick zeigt das Menü, auch unter Linux) mit ruhigem Punkt bei neuer Mail, Zähler ungelesener Mails an der Taskleiste und Benachrichtigungen (bei einer einzelnen Mail mit Absenderbild und den Knöpfen „Gelesen“, „Archivieren“ und „Löschen“)
- **Sicherheit:** Zugangsdaten im Schlüsselbund des Systems oder in einem Tresor mit Master-Passwort, Offline-Speicher (auch zwischengespeicherte Absender-Logos) mit SQLCipher verschlüsselt, nur TLS, Anhänge mit Programmen, Skripten, Verknüpfungen oder Office-Makros lassen sich nur speichern und nicht direkt öffnen, ein abgelehntes Passwort wird nicht automatisch wiederholt (manche Anbieter sperren sonst das Konto)

Alles im Detail steht in der [Anleitung](docs/ANLEITUNG.md).

![Dunkles Design](docs/modern-dark.png)

## Herunterladen und installieren

| System | Datei |
|---|---|
| Windows | `…_x64-setup.exe` (Installation, aktualisiert sich selbst) oder `Briefkarsten-portable-windows-x64.zip` (ohne Installation, Daten neben der EXE) |
| Linux | `.AppImage` (läuft überall, aktualisiert sich selbst) oder `.deb` (Debian, Ubuntu, Mint) |
| Arch Linux / CachyOS | `briefkarsten-…-x86_64.pkg.tar.zst`, installieren mit `sudo pacman -U briefkarsten-*.pkg.tar.zst` |

Fertige Versionen stehen unter [Releases](../../releases), `SHA256SUMS.txt` enthält
die Prüfsummen. Vorabversionen (etwa `0.3.3-RC2`) sind zum Testen gedacht, das
automatische Update bietet nur fertige Versionen an.

## Sicherheit

- Passwörter und Cache-Schlüssel liegen nur im Schlüsselbund des Systems (Windows-Anmeldeinformationsverwaltung, unter Linux Secret Service wie GNOME Keyring oder KWallet) oder im Tresor mit Master-Passwort.
- Der Offline-Speicher ist je Konto mit SQLCipher 4 verschlüsselt (AES-256, eigener zufälliger Schlüssel). `accounts.json` enthält nur Server und Benutzernamen.
- Verbindungen nur über TLS oder STARTTLS, Zertifikate werden gegen den Systemspeicher geprüft.
- HTML-Mails werden bereinigt und in einem abgeschotteten Rahmen ohne Skripte angezeigt.
- Absenderbilder kommen nur von der Hauptdomain des Absenders (Public Suffix List) und nur über HTTPS. In der Mailliste und in Benachrichtigungen erscheint ein Logo nur, wenn der eigene Mailserver den Absender per DMARC bestätigt hat, sonst Initialen.
- Die Linkprüfung arbeitet lokal. Die optionale Online-Prüfung (Google Safe Browsing, standardmäßig aus) schickt nur die ersten 4 Bytes von SHA-256-Prüfsummen an Google, nie die Adresse selbst; der API-Schlüssel liegt im Schlüsselbund oder Tresor. Kein Schutz ist lückenlos: Google kann nicht garantieren, dass die Daten vollständig und fehlerfrei sind.
- Blockierte Absender landen gelesen und ohne Benachrichtigung im Junk-Ordner.
- Newsletter werden nur nach Rückfrage abbestellt, bevorzugt per Ein-Klick (RFC 8058) ohne Webseite; bei Phishing-Verdacht wird kein Abbestellen angeboten.
- Updates werden nur installiert, wenn ihre Signatur zum Schlüssel in `src-tauri/updater.pub` passt. In „Briefkarsten Neu“ ist die Update-Suche ausgeschaltet.

## Entwicklung

Briefkarsten ist in Rust (Tauri 2) mit einer Svelte-Oberfläche geschrieben.

```sh
npm install     # installiert auch ui/
npm run dev     # App mit Hot-Reload
npm run ui      # nur Oberfläche im Browser, mit Beispieldaten
```

Voraussetzungen, Anmeldung per OAuth2, Releases und Tests: [docs/ENTWICKLUNG.md](docs/ENTWICKLUNG.md).
Aufbau: [ARCHITECTURE.md](ARCHITECTURE.md), Fahrplan: [ROADMAP.md](ROADMAP.md).

## Lizenz

MIT OR Apache-2.0
