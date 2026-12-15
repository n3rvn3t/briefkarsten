# Briefkarsten – Fahrplan

Was schon da ist und was noch kommt. Die Reihenfolge der offenen Punkte kann sich ändern.

Legende: ✅ vorhanden · 🟡 teilweise · ⬜ geplant

## Stand (Dezember 2026, Version 0.3.5)

Die ersten Vorabversionen 0.3.5-RC1 bis RC4 wurden zurückgezogen (unter Linux Absturz beim Start bzw. schwarzes Fenster). Messwerte unten, die eine dieser Versionen nennen, bleiben gültig. Auf die neue 0.3.5-RC1 vom 12. Dezember folgt die fertige Version 0.3.5.

| Bereich | Stand |
|---|---|
| Konten | Cache-Größe je Konto mit „Komprimieren“ und „Cache leeren“ ✅ · IMAP und SMTP mit Passwort ✅ · Gmail per OAuth2 ✅ (Google-Freigabe steht aus, bis dahin nur Testkonten) · Microsoft per OAuth2 🟡 (eingebaut, Test mit echtem Konto steht aus) · POP3 🟡 (nur Grundgerüst) · mehrere Konten mit „Alle Posteingänge“, Reihenfolge per Ziehen in der Ordnerleiste, Anzeigename, Farbe und Signatur je Konto ✅ |
| Ordner | Sonderordner mit Rollen und Symbolen, Stammordner wählbar, anlegen, umbenennen, verschieben, löschen, Farben, ausblenden, Konten und Ordner einklappbar, Zähler je Ordner wählbar (ungelesene oder Gesamtzahl in eckigen Klammern, „Entwürfe“ standardmäßig [n]; 0.3.5), ganze Ordnerleiste zur schmalen Symbolleiste einklappbar (fester Ausklapp-Pfeil oben) ✅ |
| Lesen | Lesebereich rechts/unten/aus, als gelesen erst beim Wechsel zu einer anderen Mail oder einem anderen Ordner, sichere HTML-Ansicht, externe Bilder je Absender erlauben, Linkprüfung, Phishing-Hinweis, Unterhaltungen, Zoom, Quellcode anzeigen, dunkle Mails im dunklen Modus mit farbechten Bildern und Logos (Text, Hintergründe und Rahmen werden umgefärbt, immer helle Schrift auf dunklem Grund, Knöpfe und farbige Abschnitte behalten ihren Farbton, dunkel gestaltete Blöcke bleiben dunkel; 0.3.5), einzelne Mail per Sonne/Mond hell zeigen (gemerkt je Mail), Wichtigkeit hoch/niedrig in der Mailliste ✅ |
| Schreiben | Formatierter Text, Schriftart, -größe und -farbe (16 Standardfarben und eigene), Bilder direkt im Text, Emoji-Auswahl, Anhänge, Weiterleiten mit Anhängen, Speichern mit Zielauswahl, Entwürfe (beim Öffnen einer anderen Mail automatisch gesichert, „Verwerfen“ mit Mülleimer löscht sie aus „Entwürfe“; 0.3.5), Signaturen je Konto, Adressvorschläge mit Empfänger-Verlauf je Konto und Avataren (abschaltbar, Liste öffnet sich erst beim Klicken oder Tippen), Wichtigkeit hoch oder niedrig, Anhang-Erinnerung („anbei“ ohne Anhang), Postausgang ohne Verbindung, eigenes Editor-Fenster, beim Beenden Entwürfe sichern und bei offenem Editor oder vollem Postausgang nachfragen (20-Sekunden-Timer) ✅ |
| Ordnen | Verschieben und Kopieren per Drag & Drop, Archivieren, Mehrfachauswahl mit Rückgängig, Tags (IMAP-Schlüsselwörter, bei Microsoft lokal), Wiedervorlage, Regeln für neue Mails (einklappbar) ✅ |
| Suche | Sofortfilter, Volltext auf dem Server, alle Ordner, Operatoren (`from:`, `has:attachment`, `after:` …), Schnellfilter und Tag-Filter, Suchfeld wird beim Tippen breiter ✅ |
| Kalender | Lokal und verschlüsselt: Tag, Arbeitswoche, Woche, Monat, Termine per Ziehen anlegen und verschieben, Einladungen aus Mails übernehmen ✅ |
| Kontakte | Adressbuch (lokal, verschlüsselt) mit „Häufig verwendet“ und Kontaktauswahl ✅ |
| Import | Outlook-Datendateien (.pst) mit Ordnerstruktur 🟡 (eingebaut, Test mit echten Dateien steht aus) |
| Sicherheit | TLS/STARTTLS, Schlüsselbund oder Tresor mit Master-Passwort, verschlüsselter Cache (SQLCipher), HTML-Bereinigung, Linkprüfung mit Warnung vor Täuschungen, Phishing-Hinweis (Anzeigename gegen Absender-Domain inklusive Marken-Endungen wie „.microsoft“, SPF/DKIM/DMARC aus Authentication-Results), Spam-Verdacht mit Punktwertung (Spam-Wörter, Name ohne Bezug zur Adresse, unbestätigter Absender), signierte Updates ✅ |
| Oberfläche | Hell/Dunkel, Stil Modern/Klassisch, frei wählbare Akzentfarbe, alle Menüs anpassbar, Befehlspalette, Textgröße, Statusanzeige neben der Suche, Tray (Linksklick öffnet, Rechtsklick zeigt das Menü, unter Linux als StatusNotifierItem) und Benachrichtigungen (einzelne Mail mit Absenderbild), Avatare im dunklen Modus auf dunklem Kreis (dunkle Logos hell), Einstellungsfenster verschiebbar und in der Größe änderbar, Hauptfenster merkt sich Größe, Position, Monitor und „maximiert“ (unter Wayland nur Größe und „maximiert“; 0.3.5), Auto-Update, Minispiel „Briefkarsten Simulator“ (scharf in jeder Größe, startbar über Strg+K, 10 Stufen bis zu Kampfrobotern mit Laseraugen, verschieden große Kometen mit passend breitem Warnkreis und brennendem Krater zum Überspringen, Godmode zum Testen mit zehnmal G), Schnellaktionen nur beim Überfahren ✅ |
| Pakete | Windows-Setup und portable ZIP, AppImage, deb, Arch-Paket ✅ |
| Minispiel | „Briefkarsten Simulator“ mit 20 Stufen, ab Stufe 11 je eine Katastrophe (Erdbeben, Sturm, Tornado, Gewitter mit Strompinguin, Winter mit Hagel, Eisblöcken, Geschenken und Weihnachtsmann, Sandsturm, Ufos, Felslawine, Schwarzes Loch), feste Mengen an Briefkästen und Paketen je Stufe, garantiert ohne Schaden schaffbar (geprüft per Testspieler), Godmode zum Testen (0.3.5); Kristall-Echse: beim Erwischen große rote Einblendung über die ganze Breite ✅ |
| Speicher | Virtuelle Mailliste (nur sichtbare Zeilen im DOM), Nachladen seitenweise, Hardwarebeschleunigung unter Linux und Windows schaltbar (unter Linux Standard an, ohne sie ein einfacherer Zeichenweg gegen schwarze Fenster; unter Windows Standard aus), unter Windows niedriges WebView2-Speicherziel bei minimiertem Fenster, Oberfläche im Infobereich entladen, Rust-Teil gibt freien Speicher zurück; rund 280 statt 680 MB nach dem Start ✅ · Windows mit 0.3.5-RC2: GPU-Prozess 14 statt 70 MB, im Infobereich 20 MB ✅ · Messung mit minimiertem Fenster ⬜ |

## Als Nächstes

- 🟡 CalDAV und CardDAV: Grundlage liegt im Zweig `feat/dav`, Abgleich von Kalender und Kontakten fehlt noch
- 🟡 PST-Import mit echten Outlook-Dateien testen
- 🟡 Microsoft-Anmeldung mit echtem Konto testen
- 🟡 Google-Anmeldung von Google freigeben lassen
- ⬜ Arbeitsspeicher unter Windows mit minimiertem Fenster messen (Speicherziel „niedrig“); mit 0.3.5-RC2 sank der GPU-Prozess schon von 70 auf 14 MB

**Vorschläge aus einem Vergleich mit anderen Mailclients (15. Dezember 2026, noch keiner Version zugeordnet)**
- ⬜ Flüssigere Oberfläche: einheitliche Maße (Abstandsskala, drei Eckenradien, wenige Schriftgrößen, ein Schatten für alle schwebenden Flächen), eine gemeinsame Menü-Komponente mit kurzer Einblendung, weiche Übergänge beim Auf- und Zuklappen (abschaltbar über „Bewegung reduzieren“), Platzhalter statt leerer Flächen beim Laden
- ⬜ Hardwarebeschleunigung prüfen: unter Windows wieder standardmäßig an, nur bei bekannten Problemfällen automatisch aus
- ⬜ Google im Kontodialog: eigene Karte mit Formular für Adresse und App-Passwort, Server vorausgefüllt, Knopf zur Google-Seite für App-Passwörter; „Mit Google anmelden“ als zweiter Weg
- ⬜ Senden rückgängig: Mail wartet nach „Senden“ einige Sekunden mit „Rückgängig“
- ⬜ Später senden mit eigenem Ordner „Geplant“ (jetzt senden, Zeit ändern, Planung aufheben)
- ⬜ Eigene Tastenkürzel: frei belegbar, Übersicht aller Kürzel
- ⬜ Absender blockieren: Mails der Adresse gehen in allen Konten in den Spam
- ⬜ Markenlogos (Favicons, künftig BIMI) nur bei bestandener DMARC-Prüfung zeigen, sonst Initialen
- ⬜ Wiedervorlage mit „Nur wenn niemand antwortet“
- ⬜ Speicher: nur eine Mail im Hintergrund vorhalten, Mailtexte verlassener Ordner freigeben, Avatare auf Anzeigegröße verkleinern

## Später

**Technik**
- ⬜ TLS-Anbieter von ring auf aws-lc-rs umstellen (Post-Quanten-Schlüsselvereinbarung; braucht eine C-Toolchain im Windows-Build)
- ⬜ Auf zbus 6 umsteigen, sobald ksni und die Tauri-Plugins es nutzen (sie hängen noch an zbus 5)

**Schreiben**
- ⬜ Rechtschreibprüfung
- ⬜ Vorlagen für häufige Nachrichten
- ⬜ Lesebestätigung anfordern und beantworten
- ⬜ Erinnern, wenn auf eine gesendete Mail keine Antwort kommt
- ⬜ Mehrere Absenderadressen (Aliase) je Konto mit Auswahl im Editor
- ⬜ Automatisches Cc oder Bcc je Konto
- ⬜ Große Anhänge als Link (Nextcloud, OneDrive, Google Drive)
- ⬜ Große Fotos beim Senden verkleinern

**Ordnen und Finden**
- ⬜ Gespeicherte Suchen als virtuelle Ordner
- ⬜ Regeln und Abwesenheitsnotiz auf dem Server (Sieve)
- ⬜ POP3 mit lokalen Ordnern vollständig
- ⬜ Newsletter mit einem Klick abbestellen (List-Unsubscribe)
- ⬜ Links in Mails gegen öffentliche Phishing-Listen prüfen (abschaltbar, Standard aus): Liste herunterladen (etwa URLhaus von abuse.ch), Abgleich nur lokal, damit keine Links oder Adressen das Gerät verlassen. DNS-Blocklisten für Absender-IPs (etwa Spamhaus) funktionieren über öffentliche DNS-Server nicht zuverlässig und verraten der Liste, wer einem schreibt; deshalb vorerst nicht
- ⬜ Papierkorb und Spam nach einstellbarer Zeit automatisch leeren
- ⬜ Profile: Konten zu Gruppen wie „Arbeit“ und „Privat“ bündeln
- ⬜ Download-Umfang je Konto (nur Kopfzeilen, Mails, mit Anhängen) und Ordner vom Abgleich ausnehmen

**Größere Vorschläge aus dem Vergleich mit anderen Mailclients**
- ⬜ Offline-Warteschlange für Aktionen (Verschieben, Gelesen, Löschen) mit Anzeige der wartenden Aktionen
- ⬜ Knöpfe in Benachrichtigungen (Archivieren, Gelesen, Löschen)
- ⬜ Weitere Avatar-Quellen (etwa Gravatar, standardmäßig aus) mit wählbarer Reihenfolge

**Import, Export und Sicherung**
- ⬜ Import aus Thunderbird, mbox und .eml, Export als mbox
- ⬜ Sicherung von Einstellungen und Konten (ohne Passwörter)

**Sicherheit**
- ⬜ S/MIME und OpenPGP: signieren, prüfen, verschlüsseln

**Kontakte und Kalender**
- ⬜ Kontakte: Gruppen, Doppelte erkennen, Import und Export (vCard, CSV)
- ⬜ Kalender: wiederkehrende Termine bearbeiten, Erinnerungen, Einladungen beantworten, mehrere Kalender
- ⬜ Abgleich mit Google und Microsoft (Kalender, Kontakte)

**Aufgaben**
- ⬜ Aufgaben mit Fälligkeit und Erinnerung, aus einer Mail eine Aufgabe machen

**Für (viel) später**
- ⬜ Übersetzen (DeepL oder LibreTranslate), KI-Zusammenfassung mit eigenem Server, Proxy-Einstellungen, Tabs
- ⬜ Weitere Sprachen für Oberfläche und Anleitung, zuerst Englisch

## Laufend

- Spam-Erkennung bleibt beim Server; die App nutzt Junk-Ordner und das Junk-Kommando.
- Avatare: Favicons liegen verschlüsselt im lokalen Speicher; BIMI-Logos fehlen noch.
- Entwicklung: TypeScript 7, sobald svelte-check es unterstützt.
