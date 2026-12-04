# Briefkarsten – Fahrplan

Was schon da ist und was noch kommt. Die Reihenfolge der offenen Punkte kann sich ändern.

Legende: ✅ vorhanden · 🟡 teilweise · ⬜ geplant

## Stand (Dezember 2026, Version 0.3.3-RC1)

| Bereich | Stand |
|---|---|
| Konten | IMAP und SMTP mit Passwort ✅ · Gmail per OAuth2 ✅ (Google-Freigabe steht aus, bis dahin nur Testkonten) · Microsoft per OAuth2 🟡 (eingebaut, Test mit echtem Konto steht aus) · POP3 🟡 (nur Grundgerüst) · mehrere Konten mit „Alle Posteingänge“, Anzeigename, Farbe und Signatur je Konto ✅ |
| Ordner | Sonderordner mit Rollen und Symbolen, Stammordner wählbar, anlegen, umbenennen, verschieben, löschen, Farben, ausblenden, Konten und Ordner einklappbar ✅ |
| Lesen | Lesebereich rechts/unten/aus, sichere HTML-Ansicht, externe Bilder je Absender erlauben, Linkprüfung, Unterhaltungen, Zoom, Quellcode anzeigen, dunkle Mails im dunklen Modus ✅ |
| Schreiben | Formatierter Text, Schriftart und -größe, Anhänge, Weiterleiten mit Anhängen, Entwürfe, Signaturen je Konto, Adressvorschläge, Postausgang ohne Verbindung, eigenes Editor-Fenster ✅ |
| Ordnen | Verschieben und Kopieren per Drag & Drop, Archivieren, Mehrfachauswahl mit Rückgängig, Tags (IMAP-Schlüsselwörter, bei Microsoft lokal), Wiedervorlage, Regeln für neue Mails ✅ |
| Suche | Sofortfilter, Volltext auf dem Server, alle Ordner, Operatoren (`from:`, `has:attachment`, `after:` …), Schnellfilter und Tag-Filter ✅ |
| Kalender | Lokal und verschlüsselt: Tag, Arbeitswoche, Woche, Monat, Termine per Ziehen anlegen und verschieben, Einladungen aus Mails übernehmen ✅ |
| Kontakte | Adressbuch (lokal, verschlüsselt) mit „Häufig verwendet“ und Kontaktauswahl ✅ |
| Import | Outlook-Datendateien (.pst) mit Ordnerstruktur 🟡 (eingebaut, Test mit echten Dateien steht aus) |
| Sicherheit | TLS/STARTTLS, Schlüsselbund oder Tresor mit Master-Passwort, verschlüsselter Cache (SQLCipher), HTML-Bereinigung, Linkprüfung mit Warnung vor Täuschungen, signierte Updates ✅ |
| Oberfläche | Hell/Dunkel, Stil Modern/Klassisch, frei wählbare Akzentfarbe, alle Menüs anpassbar, Befehlspalette, Textgröße, Tray und Benachrichtigungen, Auto-Update, Minispiel ✅ |
| Pakete | Windows-Setup und portable ZIP, AppImage, deb, Arch-Paket ✅ |

## Als Nächstes

- ⬜ Ordnerleiste links ganz ausblenden (einzelne Konten und Ordner lassen sich schon einklappen)
- ⬜ Konten samt Ordnern in der Liste links per Ziehen umsortieren (heute über Einstellungen › Konten)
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
- ⬜ Phishing-Hinweise (Anzeigename gegen Absender-Domain, Authentication-Results)
- ⬜ S/MIME und OpenPGP: signieren, prüfen, verschlüsseln

**Kontakte und Kalender**
- ⬜ Kontakte: Gruppen, Doppelte erkennen, Import und Export (vCard, CSV)
- ⬜ Kalender: wiederkehrende Termine bearbeiten, Erinnerungen, Einladungen beantworten, mehrere Kalender
- ⬜ Abgleich mit Google und Microsoft (Kalender, Kontakte)

**Aufgaben**
- ⬜ Aufgaben mit Fälligkeit und Erinnerung, aus einer Mail eine Aufgabe machen

## Laufend

- Spam-Erkennung bleibt beim Server; die App nutzt Junk-Ordner und das Junk-Kommando.
- Avatare: Favicon- und BIMI-Cache verbessern.
