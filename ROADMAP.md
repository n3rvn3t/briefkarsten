# Briefkarsten – Fahrplan

Abgleich von Tobis Funktionsliste mit dem Ist-Stand. Die Phasen werden der
Reihe nach umgesetzt; die Reihenfolge innerhalb einer Phase kann sich ändern.

Legende: ✅ vorhanden · 🔧 in Arbeit · 🟡 teilweise · ⬜ geplant

## Ist-Stand (Ende November 2026)

| Bereich | Stand |
|---|---|
| Konten | IMAP und SMTP mit Passwort, Gmail per OAuth2 ✅ · Microsoft OAuth2 vorbereitet (wartet auf Entra-ID-Registrierung) 🟡 · POP3 nur Grundgerüst 🟡 |
| Ordner | Posteingang, Entwürfe, Gesendet, Papierkorb, Junk, Archiv mit Rollen und Symbolen ✅ · Stammordner wählbar ✅ |
| Lesen | Lesebereich rechts/unten/aus, Vollansicht, sichere HTML-Ansicht, Anhänge öffnen/speichern, externe Bilder auf Nachfrage ✅ |
| Schreiben | Neu, Antworten, Allen antworten, Weiterleiten, An/CC/BCC, Anhänge per Auswahl oder Drag & Drop ✅ |
| Abgleich | IMAP IDLE mit Desktop-Benachrichtigung, Ordner beim Öffnen und bei Fensterfokus ✅ |
| Suche | Sofortfilter, Volltext auf dem Server, lokal über alle Ordner ✅ |
| Sicherheit | TLS/STARTTLS, OAuth2, Schlüsselbund oder Tresor mit Master-Passwort, verschlüsselter Cache (SQLCipher), HTML-Bereinigung, Tracking-Pixel blockiert, riskante Anhänge werden nicht direkt geöffnet ✅ |
| Oberfläche | Hell/Dunkel, Akzentfarben, anpassbare Menüleiste, Schnellaktionen je Mail ✅ |

## Offene Fehler

- 🔧 Desktop-Benachrichtigung unter Windows: Die AppUserModelID wird jetzt beim Start
  unter `HKCU\Software\Classes\AppUserModelId` eingetragen (nötig für die portable
  Version), und in den Einstellungen gibt es eine Probe-Benachrichtigung. Auf Windows
  noch zu bestätigen.

## Phase 1 – Mails verwalten (läuft)

- 🔧 Mails in Ordner verschieben und kopieren, auch per Drag & Drop
- 🔧 Rechtsklick-Menü je Mail: Antworten, Weiterleiten, Gelesen/Ungelesen, Kennzeichnen, Verschieben, Kopieren, Junk, Löschen
- 🔧 Externe Bilder je Absender immer erlauben
- 🔧 Ordner anlegen, umbenennen, verschieben, löschen
- ✅ Archivieren mit einem Klick (Knopf, Rechtsklick, Rücktaste; bei Gmail nach „Alle Nachrichten“)
- ✅ Mehrere Konten: mit zwei Konten getestet, „Alle Posteingänge“, Konten einklappen,
  bearbeiten (Name, Server, Passwort) und sortieren, Absenderkonto beim Antworten automatisch
- 🔧 Microsoft-Anmeldung (Outlook.com, Microsoft 365): App registriert, Test mit echtem Konto steht aus
- 🔧 Mehrfachauswahl (Strg/Umschalt+Klick, Strg+A, Kästchen am Avatar) mit Massenaktionen: gelesen/ungelesen, kennzeichnen, archivieren, verschieben, kopieren, Junk, löschen, alles mit Rückgängig
- 🔧 Offline-Zeitraum je Konto (1, 3, 6, 12 Monate oder alles), ältere Mails in der Liste vom Server nachladen

## Extras

- 🔧 Adressbuch (verschlüsselt lokal) mit „Häufig verwendet“; Klick auf An/Cc/Bcc öffnet die Kontaktauswahl
- 🔧 Kalender (lokal, verschlüsselt): Monatsansicht, Termine anlegen, Einladungen (.ics) aus Mails übernehmen
- 🔧 Avatare wählbar: Logos der Absender (Favicons) oder nur Initialen
- 🔧 Dezente Animationen (Mail öffnen, Schreiben, Ordnerwechsel), abschaltbar, respektiert „Bewegung reduzieren“
- ✅ Stil „Modern“ (Standard) mit getöntem Hintergrund und abgerundeten Karten, „Klassisch“ wählbar
- ✅ Rückgängig nach Löschen, Archivieren, Verschieben und Junk (Leiste unten oder Strg+Z)
- ✅ Easteregg: Minispiel „Briefkarsten, der Postbote“ (geheimes Wort oder Konami-Code)

## Phase 2 – Schreiben

- ✅ Entwürfe speichern (Strg+S, automatisch alle 20 s, „Weiter bearbeiten“ im Entwurfsordner)
- ⬜ Postausgang: Nachrichten, die offline oder beim Senden scheitern, später erneut senden
- ⬜ Formatierter Text: fett, kursiv, Farben, Listen, Links, Bilder im Text
- ✅ Signaturen je Konto, automatisch eingefügt (auch beim Antworten, Tausch beim Kontowechsel)
- ⬜ Rechtschreibprüfung (Rechtschreibung der WebView bzw. Hunspell)
- ⬜ Weiterleiten mit den Originalanhängen
- ⬜ Vorlagen für häufige Nachrichten
- ⬜ Zeitversetzt senden (lokal geplant, solange die App läuft)
- ⬜ Lesebestätigung anfordern und auf Anfragen reagieren

## Phase 3 – Ordnen und Finden

- ⬜ Konversationsansicht (Nachrichten nach References/In-Reply-To gruppiert)
- ⬜ Kategorien (Farbkategorien über IMAP-Keywords, bei Gmail Labels)
- ⬜ Erweiterte Suche: Absender, Empfänger, Betreff, Text, Zeitraum, mit Anhang, ungelesen, kombinierbar
- ⬜ Gespeicherte Suchen als virtuelle Ordner
- ⬜ Regeln und Filter: lokal beim Abgleich, optional Sieve auf dem Server
- ⬜ Abwesenheitsnotiz (Sieve/ManageSieve; Gmail und Microsoft über ihre APIs)
- ⬜ POP3 mit lokalen Ordnern vollständig

## Phase 4 – Sicherheit und Datenschutz

- ⬜ Warnung vor verdächtigen Links (angezeigter Text ≠ Ziel, IDN-Täuschung)
- ⬜ Phishing-Hinweise (Absender-Domain vs. Anzeigename, Authentication-Results)
- ⬜ S/MIME: Signatur prüfen und erstellen, verschlüsseln
- ⬜ OpenPGP: Signatur prüfen und erstellen, verschlüsseln (z. B. mit Sequoia)
- ⬜ Datenschutz-Einstellungen gebündelt (externe Inhalte, Favicons, Lesebestätigungen)

## Phase 5 – Kontakte

- ⬜ Adressbuch: Namen, E-Mail-Adressen, Telefonnummern, Bild
- ⬜ Automatisch aus gesendeten Mails lernen, Vervollständigung im Editor
- ⬜ Gruppen, Doppelte erkennen
- ⬜ Import/Export (vCard, CSV)
- ⬜ Abgleich per CardDAV, Google People API, Microsoft Graph

## Phase 6 – Kalender

- ⬜ Tages-, Wochen- und Monatsansicht, Kalenderwochen
- ⬜ Termine anlegen, bearbeiten, löschen, wiederkehrend, Erinnerungen
- ⬜ Einladungen (iCalendar/iMIP) senden, annehmen, ablehnen
- ⬜ Mehrere und gemeinsame Kalender
- ⬜ Abgleich per CalDAV, Google Calendar, Microsoft Graph

## Phase 7 – Aufgaben

- ⬜ Aufgaben mit Fälligkeit, Priorität, Kategorie, Erinnerung
- ⬜ Aus einer Mail eine Aufgabe machen, mit Terminen verknüpfen
- ⬜ Abgleich per CalDAV (VTODO), Google Tasks, Microsoft To Do

## Laufend

- Spam-Erkennung bleibt beim Server; die App nutzt Junk-Ordner und das Junk-Kommando.
- Avatare: Favicon/BIMI-Cache verbessern.
