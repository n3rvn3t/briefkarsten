# Briefkarsten – Fahrplan

Was schon da ist und was noch kommt. Die Reihenfolge der offenen Punkte kann sich ändern.

Legende: ✅ vorhanden · 🟡 teilweise · ⬜ geplant

## Stand (Dezember 2026, Version 0.3.6)

Die ersten Vorabversionen 0.3.5-RC1 bis RC4 wurden zurückgezogen (unter Linux Absturz beim Start bzw. schwarzes Fenster). Messwerte unten, die eine dieser Versionen nennen, bleiben gültig. Die fertige Version 0.3.5 erschien im Dezember 2026; 0.3.6-RC1 und 0.3.6-RC2 waren Vorabversionen; die fertige Version 0.3.6 erschien am 17. Dezember 2026 und wird per Auto-Update verteilt.

**Briefkarsten Neu (0.4.0-neu5, Testausgabe auf eigenem Zweig, Dezember 2026):** Das neue Design läuft als eigene App neben dem bisherigen Briefkarsten. Es enthält alles, was für 0.3.7 geplant war (diese Version entfällt), und ist kein Release.

| Bereich | Stand |
|---|---|
| Neues Design (0.4.0-neu5) | Ruhige Tafeln auf getöntem Grund, hell und dunkel mit frei wählbarer Akzentfarbe, Schrift Figtree, Stil Klassisch weiter wählbar ✅ · Menüleiste und Hauptmenü entfallen, ihre Funktionen stehen im Lesebereich, im Menü „Mehr“, im Ansicht-Menü und in den Einstellungen ✅ · Mailliste als Karten oder Tabelle, automatisch nach Platz oder fest ✅ · Tabelle mit eigenen Spalten für Tags, Markierung, Wichtigkeit, Anhang und Textauszug, ein- und ausschaltbar, verschiebbar, Breite änderbar ✅ · schmale Ordnerleiste, in kleinen Fenstern von selbst ✅ · Tagesspalte mit Absender, Monatskalender und Terminen ✅ · Einstellungen als Ansicht statt als Fenster ✅ · eigene Kennung, Daten und Schlüsselbund-Einträge, keine Update-Suche ✅ · Ordner frei anordnen, Postausgang mit festem Platz, ausgeblendete Ordner schwächer unter „Mehr“ (neu2) ✅ · eigene Fensterleiste, wahlweise die des Systems (neu2) ✅ · Kurzhinweise und Auswahllisten im App-Design (neu2) ✅ · Menü mit Einstellungen und Beenden neben „Neue Mail“ (neu2) ✅ · lange Listen im Datenschutz eingeklappt und durchsuchbar (neu2) ✅ · lange Microsoft-Tokens im Windows-Schlüsselbund auf mehrere Einträge verteilt (neu2) ✅ · Zahl der Entwürfe sinkt sofort beim Senden (neu2) ✅ · Kästchen, Regler, Zahlenfelder sowie Datums-, Uhrzeit- und Farbauswahl im App-Design (neu3) ✅ · „Neue Mail“ und die Ansichtsknöpfe füllen die Ordnerleiste (neu3) ✅ · Dichte der Mailliste und Gruppen nach Tagen wählbar (neu3) ✅ · Mehrfachauswahl mit Anzahl und Aktionen im Lesebereich (neu3) ✅ · graue Platzhalter beim Laden (neu3) ✅ · Antworten und Weiterleiten im Originalformat (neu3) ✅ · Rechtschreibprüfung für Deutsch und Englisch mit den Wörterbüchern des Systems (neu3) ✅ · Volltextsuche über lokal gespeicherte Mails (neu3) ✅ · Zeitpunkt geplanter Mails im Postausgang sichtbar und änderbar (neu3) ✅ · eigenes App-Symbol (neu3) ✅ · Menü neben „Neue Mail“ mit Konto hinzufügen, PST-Import, Einstellungen, Darstellung, Einklappen und Beenden (neu4) ✅ · Formatierungsleiste unten, oben oder schwebend (neu4) ✅ · Menüeinträge per Ziehen sortieren (neu4) ✅ · Zähler an der Windows-Taskleiste und ruhiger Punkt im Infobereich (neu4) ✅ · Übernahme von Konten, Zugangsdaten, Mails, Kontakten, Terminen, Regeln und Einstellungen aus dem bisherigen Briefkarsten (neu4; unter Linux mit 0.3.6 geprüft) ✅ · Entwürfe werden auch bei Outlook.com ersetzt und beim Verwerfen gelöscht, ohne überzählige oder leere Fassungen (neu5; gegen einen Testserver geprüft, Test mit echtem Microsoft-Konto steht aus) 🟡 · Empfänger-Verlauf merkt sich gesendete Mails sofort, zuletzt angeschriebene zuerst, ohne interne Exchange-Kennungen (neu5) ✅ · ungelesene Mails deutlich fetter (neu5) ✅ · Gruppen der Mailliste einklappbar (neu5) ✅ · Suchfeld heißt „Suche und Befehle“ (neu5) ✅ · Übernahme, Benachrichtigungs-Knöpfe, Taskleisten-Zähler, Rechtschreibprüfung und App-Symbol unter Windows testen ⬜ |
| Konten | Cache-Größe je Konto mit „Komprimieren“ und „Cache leeren“ ✅ · IMAP und SMTP mit Passwort ✅ · Gmail per OAuth2 ✅ (die Google-App ist veröffentlicht, aber noch nicht von Google geprüft: Google zeigt einen Warnhinweis, höchstens 100 Konten) · Gmail mit App-Passwort als eigene Karte im Kontodialog (0.3.6) ✅ · fehlende Sonderordner (Gesendet, Entwürfe, Papierkorb) werden auf neuen Postfächern angelegt (0.3.6) ✅ · Microsoft per OAuth2 🟡 (eingebaut, Test mit echtem Konto steht aus) · POP3 🟡 (nur Grundgerüst) · mehrere Konten mit „Alle Posteingänge“, Reihenfolge per Ziehen in der Ordnerleiste, Anzeigename, Farbe und Signatur je Konto ✅ · weitere Absenderadressen je Konto (0.4) ✅ |
| Ordner | Sonderordner mit Rollen und Symbolen, Stammordner wählbar, anlegen, umbenennen, verschieben, löschen, Farben, ausblenden, Konten und Ordner einklappbar, Zähler je Ordner wählbar (ungelesene oder Gesamtzahl in eckigen Klammern, „Entwürfe“ standardmäßig [n]; 0.3.5), ganze Ordnerleiste zur schmalen Symbolleiste einklappbar (fester Ausklapp-Pfeil oben) ✅ · 0.4: Gesamtzahl „[n]“ sinkt sofort beim Löschen, Verwerfen und Verschieben, nicht erst beim nächsten Abgleich ✅ |
| Lesen | Lesebereich rechts/unten/aus, als gelesen erst beim Wechsel zu einer anderen Mail oder einem anderen Ordner, sichere HTML-Ansicht, externe Bilder je Absender erlauben, Linkprüfung, Phishing-Hinweis, Unterhaltungen, Zoom, Quellcode anzeigen, dunkle Mails im dunklen Modus mit farbechten Bildern und Logos (Text, Hintergründe und Rahmen werden umgefärbt, immer helle Schrift auf dunklem Grund, Knöpfe und farbige Abschnitte behalten ihren Farbton, dunkel gestaltete Blöcke bleiben dunkel; 0.3.5), einzelne Mail per Sonne/Mond hell zeigen (gemerkt je Mail), Wichtigkeit hoch/niedrig in der Mailliste ✅ · 0.3.6: Mails mit eigener dunkler Darstellung und schon dunkle Mails bleiben unverändert (helle Flächen mit heller Schrift darin werden abgedunkelt, etwa bei Google-Sicherheitsmails), Seitenhintergrund der Mail nahtlos ohne abgesetzten Kasten oder hellen Streifen, moderne Farbangaben (oklch, oklab, lab, lch, color()) werden richtig umgefärbt, kein weißes Aufblitzen (Mail erscheint erst umgefärbt, spätestens nach 250 ms), Linkleiste unten links im Lesebereich mit Linkprüfung (lange Adressen mit „…“ gekürzt), Newsletter abbestellen (List-Unsubscribe, bevorzugt Ein-Klick nach RFC 8058) ✅ · 0.4: Online-Linkprüfung über Google Safe Browsing v5 (Einstellungen › Datenschutz, standardmäßig aus, eigener API-Schlüssel): Linkleiste zeigt beim Überfahren ein Ladesymbol und dann das Ergebnis, der Klick nutzt das zwischengespeicherte Ergebnis und warnt bei Meldungen mit „Trotzdem öffnen“ ✅ |
| Schreiben | Formatierter Text, Schriftart, -größe und -farbe (16 Standardfarben und eigene), Bilder direkt im Text, Emoji-Auswahl, Anhänge, Weiterleiten mit Anhängen, Speichern mit Zielauswahl, Entwürfe (beim Öffnen einer anderen Mail automatisch gesichert, „Verwerfen“ mit Mülleimer löscht sie aus „Entwürfe“; 0.3.5), Signaturen je Konto, Adressvorschläge mit Empfänger-Verlauf je Konto und Avataren (abschaltbar, Liste öffnet sich erst beim Klicken oder Tippen), Wichtigkeit hoch oder niedrig, Anhang-Erinnerung („anbei“ ohne Anhang), Postausgang ohne Verbindung, eigenes Editor-Fenster, beim Beenden Entwürfe sichern und bei offenem Editor oder vollem Postausgang nachfragen (20-Sekunden-Timer) ✅ · 0.3.6: Senden rückgängig (5 bis 30 Sekunden, Standard 10), Später senden (Zeitpunkt wählbar, geplante Mails warten im Postausgang), „Senden“ und der Pfeil für „Später senden“ als ein nahtloser Knopf mit feiner Trennlinie ✅ · 0.4: gesendete Mails bleiben nicht mehr in „Entwürfe“ liegen, wenn beim Senden gerade automatisch gespeichert wurde, und ein Entwurf im zuvor gewählten Absenderkonto wird mit entfernt ✅ · 0.4: Jede Mail im Postausgang wird vor dem Senden reserviert und gleich nach der Übergabe an den Server entfernt (kein doppelter Versand, auch nicht nach einem Neustart), weiterbearbeitete Antworten bleiben in ihrer Unterhaltung, die Wichtigkeit wandert mit ins eigene Fenster ✅ |
| Ordnen | Verschieben und Kopieren per Drag & Drop (0.3.6: gezogene Mail schrumpft zu einem Kärtchen mit Absender), Archivieren, Mehrfachauswahl mit Rückgängig, Tags (IMAP-Schlüsselwörter, bei Microsoft lokal), Wiedervorlage (0.3.6: auch „Ohne Antwort erinnern“), Regeln für neue Mails (einklappbar), Absender oder Domain blockieren (0.3.6), Offline-Warteschlange für Gelesen, Markieren, Verschieben und Löschen (0.3.6) ✅ · 0.4: Lehnt der Server Verschieben oder Löschen ab, kommt die Mail sofort in die Liste zurück; gemerkte Aktionen bleiben auch bei abgelehnter Anmeldung erhalten ✅ · 0.4: Papierkorb und Junk nach einstellbarer Zeit automatisch leeren (nur IMAP, anfangs aus) ✅ |
| Suche | Sofortfilter, Volltext auf dem Server, alle Ordner, Operatoren (`from:`, `has:attachment`, `after:` …), Schnellfilter und Tag-Filter, Suchfeld wird beim Tippen breiter ✅ |
| Kalender | Lokal und verschlüsselt: Tag, Arbeitswoche, Woche, Monat, Termine per Ziehen anlegen und verschieben, Einladungen aus Mails übernehmen ✅ |
| Kontakte | Adressbuch (lokal, verschlüsselt) mit „Häufig verwendet“ und Kontaktauswahl ✅ |
| Import | Outlook-Datendateien (.pst) mit Ordnerstruktur 🟡 (eingebaut, Test mit echten Dateien steht aus) |
| Sicherheit | TLS/STARTTLS, Schlüsselbund oder Tresor mit Master-Passwort, verschlüsselter Cache (SQLCipher), HTML-Bereinigung, Linkprüfung mit Warnung vor Täuschungen, Phishing-Hinweis (Anzeigename gegen Absender-Domain inklusive Marken-Endungen wie „.microsoft“, SPF/DKIM/DMARC aus Authentication-Results), Spam-Verdacht mit Punktwertung (Spam-Wörter, Name ohne Bezug zur Adresse, unbestätigter Absender), signierte Updates ✅ · 0.3.6: Absenderbilder nur von der Hauptdomain laut Public Suffix List, Logos in Liste und Benachrichtigung nur bei bestandener DMARC-Prüfung, sonst Initialen; OpenSSL räumt sich beim Beenden nicht mehr vorzeitig auf (wahrscheinliche Ursache für „RAND_bytes() returned 0“) ✅ · 0.4: Online-Linkprüfung schickt nur 4-Byte-Hash-Präfixe an Google, Schlüssel im Schlüsselbund oder Tresor, Antworten so lange zwischengespeichert, wie Google es vorgibt ✅ · 0.4: mehr gefährliche Anhangsarten werden nur gespeichert statt geöffnet (Office-Makros, Verknüpfungen, Installationspakete), Entwürfe kommen ohne fremde Stilregeln in den Editor, präparierte Bildadressen bringen die App nicht mehr zum Absturz, eine nicht lesbare Speicherdatei wird beiseitegelegt statt gelöscht ✅ |
| Oberfläche | Hell/Dunkel, Stil Modern/Klassisch, frei wählbare Akzentfarbe, alle Menüs anpassbar, Befehlspalette (0.3.6: mit der Suche in einem Feld zusammengelegt, öffnet mit Strg+F oder Strg+K), Textgröße, Statusanzeige neben der Suche, Tray (Linksklick öffnet, Rechtsklick zeigt das Menü, unter Linux als StatusNotifierItem) und Benachrichtigungen (einzelne Mail mit Absenderbild), Einstellungsfenster verschiebbar und in der Größe änderbar (0.4: an jedem Rand und jeder Ecke, nur die gezogene Seite bewegt sich), Hauptfenster merkt sich Größe, Position, Monitor und „maximiert“ (unter Wayland nur Größe und „maximiert“; 0.3.5), Auto-Update, Minispiel „Briefkarsten Simulator“ (scharf in jeder Größe, startbar über das Suchfeld, 10 Stufen bis zu Kampfrobotern mit Laseraugen, verschieden große Kometen mit passend breitem Warnkreis und brennendem Krater zum Überspringen, Godmode zum Testen mit zehnmal G), Schnellaktionen nur beim Überfahren ✅ · 0.3.6: einheitliche Schriftgrößen, Eckenradien und Schatten, Menüs blenden kurz ein, weiche Hover-Übergänge, ohne Hardwarebeschleunigung keine Animationen; Absenderbilder blenden weich ein und füllen den Kreis ganz aus, wenn das Symbol einen eigenen Grund hat, sonst stehen sie auch im dunklen Modus auf einem weißen Kreis; Taskleisten-Zähler schickt sein Signal nur an vorhandene Desktop-Dateien ✅ |
| Pakete | Windows-Setup und portable ZIP, AppImage, deb, Arch-Paket ✅ |
| Minispiel | „Briefkarsten Simulator“ mit 20 Stufen, dem Postamt als Ziel und danach einer Endlosrunde mit allen Gegnern, die immer schwerer wird; Tagestour, Ergebnisübersicht mit den fünf besten Runden, Erfolge mit Mützen, Stärke je Figur, schnelles Fallen, Klänge (ab Werk aus) und weniger Bewegung nach Systemeinstellung (0.4); ab Stufe 11 je eine Katastrophe (Erdbeben, Sturm, Tornado, Gewitter mit Strompinguin, Winter mit Hagel, Eisblöcken, Geschenken und Weihnachtsmann, Sandsturm, Ufos, Felslawine, Schwarzes Loch), feste Mengen an Briefkästen und Paketen je Stufe, garantiert ohne Schaden schaffbar (geprüft per Testspieler), Godmode zum Testen (0.3.5); Kristall-Echse: beim Erwischen große rote Einblendung über die ganze Breite ✅ |
| Sync-Status | 0.3.6: Fehlerarten (offline, Zeitüberschreitung, Anmeldung, Zertifikat, Server, möglicherweise gesendet), Fristen für jeden Abgleichsschritt statt endlosem „Synchronisierung läuft“, Status aus dem letzten Ergebnis, offline als ruhiger grauer Ring mit nur einer Meldung, Ordnerfehler nur als Hinweis beim Ordner, sofortiger Abgleich nach dem Aufwachen aus dem Ruhezustand und wenn der Server wieder erreichbar ist, abgelehntes Passwort wird nicht automatisch wiederholt, „möglicherweise gesendet“ statt doppeltem Versand ✅ · Test mit echtem Ruhezustand und Netzwechsel ⬜ · 0.4: Konten werden gleichzeitig abgeglichen, Folgeabgleiche holen fehlende Mails im Offline-Zeitraum nach, die Liste lädt nur bei echten Änderungen neu, Frist auch für Gelesen, Markieren, Verschieben und Löschen ✅ |
| Speicher | Virtuelle Mailliste (nur sichtbare Zeilen im DOM), Nachladen seitenweise, Hardwarebeschleunigung unter Linux und Windows schaltbar (ab 0.3.6 überall Standard an; ohne sie unter Linux ein einfacherer Zeichenweg gegen schwarze Fenster und keine Animationen), unter Windows niedriges WebView2-Speicherziel bei minimiertem Fenster, Oberfläche im Infobereich entladen, Rust-Teil gibt freien Speicher zurück; rund 280 statt 680 MB nach dem Start ✅ · Windows mit 0.3.5-RC2: GPU-Prozess 14 statt 70 MB, im Infobereich 20 MB ✅ · Messung mit minimiertem Fenster ⬜ |

## Als Nächstes

- ⬜ „Briefkarsten Neu“ mit echten Konten unter Windows und Linux testen, danach entscheiden, ob das neue Design das bisherige ablöst
- 🟡 Den bisherigen Briefkarsten ablösen. Die Übernahme der Konten und Einstellungen steht (0.4.0-neu4). Für das Release fehlen noch:
  - Name „Briefkarsten“ statt „Briefkarsten Neu“ in Fenster, Paketen und Programmdatei
  - Entscheidung über die Kennung: Mit der bisherigen (`org.briefkarsten.app`) ersetzt das Setup die alte Installation; dann muss die Übernahme auch im selben Datenordner und mit demselben Namen im Schlüsselbund funktionieren. Mit einer neuen Kennung blieben beide Programme nebeneinander stehen
  - Auto-Update wieder einschalten und einen Wechsel von 0.3.6 auf 0.4 unter Windows (Setup und portabel) und Linux (AppImage) durchspielen
  - Weg für alle, die schon die Testausgabe nutzen: deren Daten liegen unter `org.briefkarsten.neu`
- 🟡 CalDAV und CardDAV: Grundlage liegt im Zweig `feat/dav`, Abgleich von Kalender und Kontakten fehlt noch
- 🟡 PST-Import mit echten Outlook-Dateien testen
- 🟡 Microsoft-Anmeldung mit echtem Konto testen
- 🟡 Google-Anmeldung von Google prüfen lassen (die App ist veröffentlicht, bis zur Prüfung höchstens 100 Konten mit Warnhinweis)
- ⬜ Arbeitsspeicher unter Windows mit minimiertem Fenster messen (Speicherziel „niedrig“); mit 0.3.5-RC2 sank der GPU-Prozess schon von 70 auf 14 MB
- ⬜ Tray unter Linux und Taskleisten-Zähler unter KDE mit 0.3.6-RC1 testen
- ⬜ Sync-Status mit echtem Ruhezustand, WLAN-Wechsel und falschem Passwort testen (0.3.6)
- ⬜ Online-Linkprüfung (0.4) mit echtem API-Schlüssel und Googles Testseiten (testsafebrowsing.appspot.com) prüfen
- 🟡 Antworten und Weiterleiten im Originalformat: Gestaltung und Bilder der Mail bleiben erhalten (in 0.4.0-neu3 umgesetzt, Test mit vielen echten Mails steht aus)

**Vorschläge aus einem Vergleich mit anderen Mailclients (15. Dezember 2026, noch keiner Version zugeordnet)**
- 🟡 Flüssigere Oberfläche: einheitliche Schriftgrößen, Eckenradien und Schatten, kurze Einblendung der Menüs und weiche Übergänge sind da (0.3.6), dazu Kalender und Kontakte als Karte, besser lesbare Vorschautexte und Rottöne passend zu Hell und Dunkel, einheitlich gewählte Knöpfe und Reiter, schärfere Avatare und überarbeitete Beschreibungstexte (0.4); Platzhalter beim Laden sind in 0.4.0-neu3 da, offen sind eine Abstandsskala und Übergänge beim Auf- und Zuklappen
- ✅ Hardwarebeschleunigung überall standardmäßig an, ohne sie keine Animationen (0.3.6)
- ✅ Gmail im Kontodialog mit App-Passwort, Server vorausgefüllt, Knopf zur Google-Seite (0.3.6)
- ✅ Senden rückgängig (0.3.6)
- ✅ Später senden: geplante Mails warten im Postausgang (0.3.6), dort steht der Zeitpunkt und lässt sich ändern (0.4.0-neu3); ein eigener Ordner ist nicht geplant
- ⬜ Eigene Tastenkürzel: frei belegbar, Übersicht aller Kürzel (vorerst zurückgestellt)
- ✅ Absender blockieren (0.3.6)
- 🟡 Markenlogos nur bei bestandener DMARC-Prüfung (Favicons in 0.3.6); BIMI-Logos fehlen noch
- ✅ Wiedervorlage „Ohne Antwort erinnern“ (0.3.6)
- ⬜ Speicher: nur eine Mail im Hintergrund vorhalten, Mailtexte verlassener Ordner freigeben, Avatare auf Anzeigegröße verkleinern

## Später

**Technik**
- ⬜ TLS-Anbieter von ring auf aws-lc-rs umstellen (Post-Quanten-Schlüsselvereinbarung; braucht eine C-Toolchain im Windows-Build)
- ⬜ Auf zbus 6 umsteigen, sobald ksni und die Tauri-Plugins es nutzen (sie hängen noch an zbus 5)

**Schreiben**
- ⬜ Textvorlagen im Editor für häufige Nachrichten
- ⬜ Lesebestätigung anfordern und beantworten
- ⬜ Automatisches Cc oder Bcc je Konto
- ⬜ Große Anhänge als Link (Nextcloud, OneDrive, Google Drive)
- ⬜ Große Fotos beim Senden verkleinern

**Ordnen und Finden**
- ⬜ Gespeicherte Suchen als virtuelle Ordner
- ⬜ Regeln und Abwesenheitsnotiz auf dem Server (Sieve)
- ⬜ POP3 mit lokalen Ordnern vollständig
- ⬜ Links in Mails gegen öffentliche Phishing-Listen prüfen (abschaltbar, Standard aus): Liste herunterladen (etwa URLhaus von abuse.ch), Abgleich nur lokal, damit keine Links oder Adressen das Gerät verlassen. DNS-Blocklisten für Absender-IPs (etwa Spamhaus) funktionieren über öffentliche DNS-Server nicht zuverlässig und verraten der Liste, wer einem schreibt; deshalb vorerst nicht
- ⬜ Profile: Konten zu Gruppen wie „Arbeit“ und „Privat“ bündeln
- ⬜ Download-Umfang je Konto (nur Kopfzeilen, Mails, mit Anhängen) und Ordner vom Abgleich ausnehmen

**Darstellung**
- ⬜ Fertige Farbthemen zur Auswahl

**Größere Vorschläge aus dem Vergleich mit anderen Mailclients**
- ⬜ Anzeige der offline wartenden Aktionen (die Warteschlange selbst gibt es seit 0.3.6)
- 🟡 Knöpfe in Benachrichtigungen: Gelesen, Archivieren und Löschen sind da (0.4.0-neu4). Offen: Unter Windows wirken sie nur, solange die Meldung auf dem Bildschirm steht; im Info-Center bräuchte es eine eigene COM-Klasse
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
