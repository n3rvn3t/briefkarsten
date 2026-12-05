# Briefkarsten – Fahrplan

Was schon da ist und was noch kommt. Die Reihenfolge der offenen Punkte kann sich ändern.

Legende: ✅ vorhanden · 🟡 teilweise · ⬜ geplant

## Stand (Dezember 2026, Version 0.3.4-RC1)

| Bereich | Stand |
|---|---|
| Konten | Cache-Größe je Konto mit „Komprimieren“ und „Cache leeren“ ✅ · IMAP und SMTP mit Passwort ✅ · Gmail per OAuth2 ✅ (Google-Freigabe steht aus, bis dahin nur Testkonten) · Microsoft per OAuth2 🟡 (eingebaut, Test mit echtem Konto steht aus) · POP3 🟡 (nur Grundgerüst) · mehrere Konten mit „Alle Posteingänge“, Reihenfolge per Ziehen in der Ordnerleiste, Anzeigename, Farbe und Signatur je Konto ✅ |
| Ordner | Sonderordner mit Rollen und Symbolen, Stammordner wählbar, anlegen, umbenennen, verschieben, löschen, Farben, ausblenden, Konten und Ordner einklappbar, ganze Ordnerleiste zur schmalen Symbolleiste einklappbar (fester Ausklapp-Pfeil oben) ✅ |
| Lesen | Lesebereich rechts/unten/aus, sichere HTML-Ansicht, externe Bilder je Absender erlauben, Linkprüfung, Phishing-Hinweis, Unterhaltungen, Zoom, Quellcode anzeigen, dunkle Mails im dunklen Modus, einzelne Mail per Sonne/Mond hell zeigen (gemerkt je Mail) ✅ |
| Schreiben | Formatierter Text, Schriftart, -größe und -farbe (16 Standardfarben und eigene), Bilder direkt im Text, Emoji-Auswahl, Anhänge, Weiterleiten mit Anhängen, Speichern mit Zielauswahl, Entwürfe, Signaturen je Konto, Adressvorschläge mit Empfänger-Verlauf je Konto, Anhang-Erinnerung („anbei“ ohne Anhang), Postausgang ohne Verbindung, eigenes Editor-Fenster ✅ |
| Ordnen | Verschieben und Kopieren per Drag & Drop, Archivieren, Mehrfachauswahl mit Rückgängig, Tags (IMAP-Schlüsselwörter, bei Microsoft lokal), Wiedervorlage, Regeln für neue Mails (einklappbar) ✅ |
| Suche | Sofortfilter, Volltext auf dem Server, alle Ordner, Operatoren (`from:`, `has:attachment`, `after:` …), Schnellfilter und Tag-Filter, Suchfeld wird beim Tippen breiter ✅ |
| Kalender | Lokal und verschlüsselt: Tag, Arbeitswoche, Woche, Monat, Termine per Ziehen anlegen und verschieben, Einladungen aus Mails übernehmen ✅ |
| Kontakte | Adressbuch (lokal, verschlüsselt) mit „Häufig verwendet“ und Kontaktauswahl ✅ |
| Import | Outlook-Datendateien (.pst) mit Ordnerstruktur 🟡 (eingebaut, Test mit echten Dateien steht aus) |
| Sicherheit | TLS/STARTTLS, Schlüsselbund oder Tresor mit Master-Passwort, verschlüsselter Cache (SQLCipher), HTML-Bereinigung, Linkprüfung mit Warnung vor Täuschungen, Phishing-Hinweis (Anzeigename gegen Absender-Domain, SPF/DKIM/DMARC aus Authentication-Results), signierte Updates ✅ |
| Oberfläche | Hell/Dunkel, Stil Modern/Klassisch, frei wählbare Akzentfarbe, alle Menüs anpassbar, Befehlspalette, Textgröße, Statusanzeige neben der Suche, Tray und Benachrichtigungen, Auto-Update, Minispiel „Briefkarsten Simulator“ (scharf in jeder Größe, startbar über Strg+K, 10 Stufen bis zu Kampfrobotern mit Laseraugen), Schnellaktionen nur beim Überfahren ✅ |
| Pakete | Windows-Setup und portable ZIP, AppImage, deb, Arch-Paket ✅ |

## Als Nächstes

- 🟡 CalDAV und CardDAV: Grundlage liegt im Zweig `feat/dav`, Abgleich von Kalender und Kontakten fehlt noch
- 🟡 PST-Import mit echten Outlook-Dateien testen
- 🟡 Microsoft-Anmeldung mit echtem Konto testen
- 🟡 Google-Anmeldung von Google freigeben lassen

## Später

**Schreiben**
- ⬜ Rechtschreibprüfung
- ⬜ Vorlagen für häufige Nachrichten
- ⬜ Zeitversetzt senden
- ⬜ Lesebestätigung anfordern und beantworten

**Ordnen und Finden**
- ⬜ Gespeicherte Suchen als virtuelle Ordner
- ⬜ Regeln und Abwesenheitsnotiz auf dem Server (Sieve)
- ⬜ POP3 mit lokalen Ordnern vollständig

**Sicherheit**
- ⬜ S/MIME und OpenPGP: signieren, prüfen, verschlüsseln

**Kontakte und Kalender**
- ⬜ Kontakte: Gruppen, Doppelte erkennen, Import und Export (vCard, CSV)
- ⬜ Kalender: wiederkehrende Termine bearbeiten, Erinnerungen, Einladungen beantworten, mehrere Kalender
- ⬜ Abgleich mit Google und Microsoft (Kalender, Kontakte)

**Aufgaben**
- ⬜ Aufgaben mit Fälligkeit und Erinnerung, aus einer Mail eine Aufgabe machen

**Für (viel) später**
- ⬜ Weitere Sprachen für Oberfläche und Anleitung, zuerst Englisch

## Laufend

- Spam-Erkennung bleibt beim Server; die App nutzt Junk-Ordner und das Junk-Kommando.
- Avatare: Favicons liegen verschlüsselt im lokalen Speicher; BIMI-Logos fehlen noch.
- Entwicklung: TypeScript 7, sobald svelte-check es unterstützt.
