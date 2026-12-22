# Briefkarsten: Anleitung

Ausführliche Beschreibung der Funktionen. Kurzüberblick: [README](../README.md).

## Von 0.3.6 auf 0.4

Version 0.4 hat ein neues Design und ersetzt 0.3.6: Installiere sie über die alte Version, oder lege
bei der portablen Ausgabe die neue `Briefkarsten.exe` an die Stelle der alten. Konten, Mails,
Regeln, Kontakte und Termine bleiben. Von den Einstellungen gilt weiter, was du selbst geändert
hast; sonst gilt der Standard des neuen Designs.

**Testausgabe „Briefkarsten Neu“:** Hattest du sie benutzt, holt Briefkarsten beim ersten Start von
dort, was noch fehlt: Konten mit Anmeldung und Mails, Regeln, Kontakte, Termine, blockierte Absender
und deine Einstellungen. Eine kurze Meldung sagt, was dazugekommen ist. In der Testausgabe ändert
sich nichts, danach kannst du sie deinstallieren. Mails, die dort im Postausgang warten, bleiben dort
und werden auch von dort gesendet.

- Liegen die Zugangsdaten dort in einem Tresor, fragt die App einmal nach dessen Master-Passwort.
- Eine portable Testausgabe findet die App, sobald sie auf diesem Rechner einmal gestartet wurde und
  ihr Ordner noch an derselben Stelle liegt.
- Unter Einstellungen › Konten holt „Aus einem anderen Briefkarsten übernehmen …“ später
  Dazugekommenes nach. Findet die App nichts, wählst du dort den Ordner selbst, etwa den einer
  anderen portablen Kopie.

## Ansicht

**Ansicht-Menü:** Der Knopf rechts neben dem Suchfeld öffnet „Mailliste“ (Automatisch, Karten,
Tabelle), „Lesebereich“ (Rechts, Unten, Aus), „Schmale Ordnerleiste“, „Tagesspalte“ und „Dunkel“.
Dieselben Schalter stehen unter Einstellungen › Darstellung.
Dazu kommt „Dichte der Mailliste“ (Kompakt, Normal, Luftig), die du auch unter Einstellungen ›
Ansicht findest. Sie ändert nur die Mailliste; „Kompakt“ blendet bei Karten die Vorschauzeile aus.

**Gruppen nach Tagen:** Bei Sortierung nach Datum trennen Zwischenüberschriften wie „Heute“ und
„Gestern“ die Mails. Unter Einstellungen › Ansicht oder im Menü „Filtern und sortieren“ schaltest du
„Nach Tagen gruppieren“ aus. Ein Klick auf eine Überschrift klappt die Gruppe ein oder aus; ein
Rechtsklick bietet das für alle Gruppen auf einmal an. Ein Punkt neben einer eingeklappten Gruppe
zeigt, dass darin ungelesene Mails liegen. Das gilt je Ordner und Sortierung, bis du die App beendest,
und auch für die Gruppen bei anderen Sortierungen, etwa nach Absender.

**Ungelesene Mails:** Absender und Betreff stehen in kräftiger Schrift, die Uhrzeit in der
Akzentfarbe, dazu kommt ein Punkt. Gelesene Mails sind normal gesetzt.

**Fensterleiste:** Briefkarsten zeichnet oben eine eigene schmale Leiste in seiner Farbe. Du ziehst
das Fenster daran, ein Doppelklick maximiert es, rechts stehen Minimieren, Maximieren und
Schließen. Unter Einstellungen › Darstellung › Fensterleiste stellst du auf die Leiste deines
Betriebssystems um; das wirkt sofort.

**Karten und Tabelle:** „Automatisch“ zeigt Karten und wechselt zur Tabelle, sobald die Liste
mindestens 680 Pixel breit ist, zum Beispiel bei ausgeschaltetem Lesebereich.

**Spalten der Tabelle:** Ungelesen, Von, Betreff, Textauszug, Tags, Markierung, Wichtigkeit,
Anhang, Konto, Ordner und Datum haben je eine eigene Spalte. „Konto“ erscheint nur in „Alle
Posteingänge“ und in Suchergebnissen, „Ordner“ nur in Suchergebnissen.

- Ein- und ausschalten: Rechtsklick auf einen Spaltenkopf, das Ansicht-Menü oder
  Einstellungen › Ansicht. Eine Spalte bleibt immer an.
- Verschieben: den Spaltenkopf an die neue Stelle ziehen (Esc bricht ab), in der Liste der
  Spalten am Griff ziehen oder mit der Tastatur: Alt und Pfeil links oder rechts auf dem
  Spaltenkopf.
- Breite ändern: an der Kante zwischen zwei Spaltenköpfen ziehen.
- Sortieren: Klick auf den Spaltenkopf, ein zweiter Klick dreht die Richtung um. Textauszug,
  Tags, Wichtigkeit, Konto und Ordner lassen sich nicht sortieren.
- „Standard wiederherstellen“ setzt Auswahl, Reihenfolge und Breiten zurück.

![Tabelle mit Spaltenauswahl](table.png)

**Tagesspalte:** Der Knopf ganz rechts oben blendet eine Spalte mit dem Absender der offenen
Mail („Schreiben“, „Speichern“ als Kontakt), einem Monatskalender und den Terminen von heute und
morgen ein. Ein Klick auf einen Tag zeigt dessen Termine. In Fenstern unter 900 Pixel Breite ist
sie ausgeblendet.

**Kleine Fenster:** Unter 1020 Pixel Breite klappt die Ordnerleiste von selbst ein. Reicht der
Platz für Liste und Lesebereich nicht, öffnet sich eine Mail über der Liste; der Pfeil links oben
oder Esc führt zurück.

## Mails und Ordner verwalten

Rechtsklick auf eine Mail öffnet ein Menü mit Antworten, Weiterleiten,
Gelesen/Ungelesen, Markieren, Verschieben, Kopieren, Junk, „Absender blockieren …“
und Löschen.
Mails lassen sich auch auf einen Ordner ziehen (mit Strg: kopieren). Beim Ziehen schrumpft
die Mail zu einem kleinen Kärtchen mit Absenderbild und Absender (bei mehreren ausgewählten
Mails mit ihrer Zahl), damit die Zielordner frei sichtbar bleiben.
Rechtsklick auf einen Ordner: Unterordner anlegen, umbenennen, verschieben,
löschen. Externe Bilder lassen sich je Absender oder Domain immer erlauben
(Einstellungen › Datenschutz).

„Neue Mail“ steht oben links, daneben ein Menü mit „Ordnerleiste einklappen“, „Konto hinzufügen“,
„PST-Datei importieren …“, „Einstellungen“, „Darstellung“ und „Beenden“. Über der offenen Mail stehen „Antworten“ (der Pfeil daneben
bietet auch „Allen antworten“ und „Weiterleiten“), „Weiterleiten“ und als Symbole Archivieren,
Wiedervorlage, Markieren, Tag und Löschen. „Mehr“ (…) enthält alles, was dort nicht als Knopf
steht, etwa Verschieben, Kopieren, Drucken, Quellcode und Junk. Unter Einstellungen › Ansicht
lassen sich die Symbolleiste im Lesebereich, die Schnellaktionen in der Mailliste, die Leiste der
Mehrfachauswahl und das Kontextmenü anpassen: Einträge ein- oder ausblenden, am Griff an die
gewünschte Stelle ziehen (oder mit den Pfeiltasten verschieben) und, wo es passt, nur als Symbol oder
mit Text zeigen.

Unten in der Ordnerleiste wechselst du zwischen E-Mail, Kalender und Kontakten.
„Beenden“ im Menü neben „Neue Mail“ schließt die App ganz, auch im
Infobereich (Tray).

**Mehrere Mails:** Strg+Klick, Umschalt+Klick, Strg+A oder das Kästchen auf dem Absenderbild
wählen Mails aus. Der Lesebereich zeigt dann, wie viele es sind, und große Knöpfe zum Archivieren,
Verschieben, Vergeben eines Tags, Als-gelesen-Markieren und Löschen; alles Weitere steht unter
„Mehr“. Ist der Lesebereich aus oder schreibst du gerade eine Mail, stehen die Aktionen über der
Liste. „Auswahl aufheben“ oder Esc beendet die Auswahl. Welche Knöpfe erscheinen, legst du unter
Einstellungen › Ansicht › Mehrfachauswahl fest.

**Beenden:** Sind beim Beenden noch Mails zum Schreiben offen, speichert Briefkarsten
sie vorher als Entwurf. Liegen Mails im Postausgang oder waren Editoren offen, fragt
Briefkarsten „Trotzdem beenden“ oder „Nicht beenden“. Mit Mails im Postausgang zählt
„Trotzdem beenden“ 20 Sekunden herunter und beendet dann von selbst; die Mails bleiben
im Postausgang und gehen beim nächsten Start raus. Das gilt für „Beenden“ im Menü neben „Neue Mail“,
für „Beenden“ im Infobereich und für das Schließen des Fensters (läuft Briefkarsten im
Hintergrund weiter, werden beim Schließen nur die Entwürfe gesichert).

**Einstellungen:** Sie öffnen sich im Fenster an der Stelle von Liste und Lesebereich. Ein offener
Editor bleibt dahinter erhalten. Das X, Esc oder ein Klick auf einen Ordner führt zurück.

Fast alles geht auch über
das Suchfeld über der Mailliste, das zugleich Befehle kennt (Strg+F oder Strg+K, siehe
„Suche“). Strg+F, Strg+K, Strg+P, Strg+U und Esc wirken auch, wenn du vorher in den
Mailtext geklickt hast.

![Rechtsklick-Menü](context-menu.png)

**Ordnerleiste:** Konten lassen sich per Ziehen umsortieren: Kontozeile an die neue Stelle
ziehen, eine Linie zeigt, wo sie landet. Ein Klick auf die Kontozeile klappt ihre Ordner zu.
Auch die Ordner eines Kontos ordnest du durch Ziehen an, den Postausgang eingeschlossen. Unterordner
wandern mit ihrem Ordner mit und lassen sich untereinander umsortieren. Ohne Maus geht es per
Rechtsklick › „Anordnen“, dort stellst du auch den Standard wieder her. Um einen Ordner in einen
anderen zu verschieben, nimm „Verschieben …“ im selben Menü.

Junk, Papierkorb, „Wiedervorlage“ und der Postausgang stehen anfangs unter „Mehr“. Aufgeklappt
erscheinen ausgeblendete Ordner darunter in schwächerer Schrift. Per Rechtsklick blendest du einen
Ordner aus oder ein, ebenso durch Ziehen auf „Mehr“ oder von dort nach oben. Wartet im
ausgeblendeten Postausgang eine Mail, zeigt er sich bei zugeklapptem „Mehr“ von selbst.

„Ordnerleiste einklappen“ im Menü neben „Neue Mail“ klappt die Leiste zu Symbolen ein und wieder aus, ebenso das Ziehen am Rand (schmaler als
etwa 130 Pixel). Eingeklappt steht für jedes Konto sein Buchstabe in der Kontofarbe; ein Klick
öffnet dessen Posteingang. Ordner zeigt die schmale Leiste nur für das gerade gewählte Konto, ohne
Unterordner. Passen nicht alle Symbole hin, zeigen kleine Pfeile, dass es weitergeht.

**Zähler je Ordner:** Neben jedem Ordner steht die Zahl der ungelesenen Mails. Beim
Ordner „Entwürfe“ steht wie in Outlook die Gesamtzahl in eckigen Klammern, zum
Beispiel [10]. Das lässt sich für jeden Ordner im Rechtsklick-Menü umstellen:
„Gesamtanzahl der Elemente anzeigen“ oder „Anzahl ungelesener Elemente anzeigen“.
Die Wahl gilt je Konto und Ordner und wandert beim Umbenennen oder Verschieben mit.

**Schnellaktionen:** Die Schnellaktionen einer Mail in der Liste erscheinen nur,
wenn du mit der Maus darüber fährst, auch bei der gerade geöffneten Mail.

**Sonderordner:** Fehlen auf dem Server Gesendet, Entwürfe oder Papierkorb (bei neuen
Postfächern mancher Anbieter gibt es anfangs nur Posteingang und Junk), legt Briefkarsten sie
beim ersten Abgleich an, wie Outlook und Thunderbird es auch tun.

**Statusanzeige:** Unten in der Ordnerleiste zeigt ein Ring mit kurzem Text den Abgleich: grün
heißt alles aktuell, ein gelber Teilring dreht sich, solange abgeglichen oder
nachgeladen wird, grau heißt offline, rot mit „!“ meldet einen Fehler. Ein Klick zeigt
je Konto den Stand, beim ersten Laden mit Ordner und Fortschritt, bei Fehlern die Art
(etwa „Anmeldung abgelehnt“ oder „Server antwortet nicht“), den Grund und „Jetzt erneut
versuchen“.

Ohne Netz zeigt Briefkarsten einfach den lokalen Stand: Der Ring wird grau, und es
kommt eine einzige Meldung, nicht eine je Ordner. Sobald der Server wieder erreichbar ist
oder der Rechner aus dem Ruhezustand aufwacht, gleicht Briefkarsten sofort ab, ohne auf
den nächsten Fünf-Minuten-Takt zu warten. Ein Fehler verschwindet, sobald der Server
wieder antwortet. Scheitert nur ein einzelner Ordner (etwa einer ohne Leserechte), bleibt
das Konto grün; der Ordner steht mit dem Grund im Statusfenster. Hängt ein Abgleich, bricht
Briefkarsten ihn nach zwei Minuten ab und meldet „Server antwortet nicht“.

Lehnt der Server das Passwort ab, versucht Briefkarsten es nicht immer wieder, weil manche
Anbieter das Konto sonst sperren. Nach einem neuen Passwort in den Kontoeinstellungen,
einer neuen Anmeldung oder einem Klick auf „Jetzt erneut versuchen“ geht es weiter.

**Sortieren und Filtern:** Das Symbol rechts im Suchfeld öffnet „Filtern und sortieren“: Alle,
Ungelesen oder Markiert, einzelne Tags, die Sortierung (Datum, Von, An, Betreff …, auf- oder
absteigend) und „Unterhaltungen zusammenfassen“. Aktive Filter stehen neben dem Ordnernamen und
lassen sich dort mit einem Klick entfernen. Ein Klick auf „… ungelesen“ zeigt nur Ungelesene.

Eine geöffnete Mail gilt erst als gelesen, wenn du eine andere Mail oder einen anderen
Ordner wählst. So bleibt sie auch beim Filter „Ungelesen“ in der Liste, solange du sie
liest. Schaltest du Gelesen/Ungelesen selbst um, gilt deine Wahl.

**Unterhaltungen:** „Unterhaltungen zusammenfassen“ (Symbol im Suchfeld) fasst Mails mit gleichem Betreff (ohne „AW:“, „WG:“ usw.) im selben
Ordner zu einer Zeile zusammen. Der Zähler beim Betreff klappt die übrigen
Mails darunter auf. Gilt bei Sortierung nach Datum.

**Postausgang:** Beim Senden schließt der Editor sofort, die Mail wandert in den
Postausgang (verschlüsselt in der Kontodatei) und geht von dort im Hintergrund
raus; danach verschwindet sie aus dem Postausgang. Ist der Postausgangsserver
nicht erreichbar, bleibt sie dort und wird beim nächsten Abgleich automatisch
gesendet. Reißt die Verbindung ab, während die Mail schon übertragen wird, kann sie
trotzdem angekommen sein. Dann sendet Briefkarsten sie nicht automatisch noch einmal,
sondern lässt sie mit dem Hinweis „Möglicherweise gesendet“ im Postausgang liegen. Prüfe
in „Gesendete Elemente“ oder beim Empfänger, ob sie da ist, und sende sie sonst mit
„Jetzt senden“ von Hand. Jedes Konto hat dafür einen Ordner
„Postausgang“ mit der Zahl wartender Mails (siehe „Ordnerleiste“). Er verhält sich
wie ein normaler Ordner: Die Liste zeigt Empfänger, Betreff und Zeit, eine
geöffnete Mail lässt sich mit „Jetzt senden“ sofort verschicken, mit
„Bearbeiten“ im Editor ändern (sie wird dabei nicht nebenher gesendet) oder mit
„Senden abbrechen“ entfernen. Lehnt der Server eine Mail ab (etwa unbekannter Empfänger), steht der
Grund dabei; nach drei Fehlversuchen wird sie nur noch per Hand erneut versucht.

**Senden rückgängig:** Nach „Senden“ wartet die Mail einige Sekunden im Postausgang,
unten erscheint „Rückgängig“. Ein Klick darauf holt sie zurück in den Editor, nichts
wird gesendet. Wie lange sie wartet (aus, 5, 10, 20 oder 30 Sekunden, Standard 10),
stellst du unter Einstellungen › Allgemein › Senden rückgängig ein.

**Später senden:** Der kleine Pfeil rechts neben „Senden“ im Editor bietet „Heute
Abend“ (bis 17 Uhr), „Morgen früh“, „Montag früh“ und eine eigene Zeit. Die Mail wartet
im Postausgang, dort steht bei jeder geplanten Mail „Geplant: …“ mit dem Zeitpunkt. Ein Klick darauf
oder „Zeitpunkt ändern“ in der geöffneten Mail legt eine neue Zeit fest. Sie geht pünktlich raus,
auch wenn Briefkarsten zwischendurch beendet war (dann beim nächsten Start). „Jetzt
senden“ schickt sie sofort, „Senden abbrechen“ entfernt sie.

**Ohne Verbindung arbeiten:** Gelesen/Ungelesen, Markieren, „Alle als gelesen
markieren“, Verschieben und Löschen wirken sofort, auch ohne Internet. Erreicht
Briefkarsten den Server nicht, merkt es sich die Aktion und holt sie beim nächsten
Abgleich mit Verbindung in derselben Reihenfolge nach, auch wenn du zwischendurch erst
das Passwort erneuern musst. Lehnt der Server eine Aktion ab (etwa weil die Mail dort
schon gelöscht ist), entfällt sie; lässt sich eine Mail nicht verschieben oder löschen,
liegt sie danach wieder in ihrem alten Ordner. Hat der Server einen Ordner in der
Zwischenzeit neu angelegt oder neu nummeriert, verfallen die gemerkten Aktionen für dessen
Mails (ab 0.4), damit sie keine falsche Mail treffen; du siehst dann den Stand des Servers.

**Absender blockieren:** Rechtsklick auf eine Mail › „Absender blockieren …“ oder der
Knopf im Phishing- bzw. Spam-Hinweis. Wähle die Adresse oder die ganze Domain. Neue
Mails davon landen in allen Konten gelesen im Junk-Ordner, ohne Benachrichtigung;
vorhandene Mails aus den Posteingängen wandern ebenfalls dorthin. Die Liste steht
unter Einstellungen › Datenschutz › Blockierte Absender, dort lässt sich ein Eintrag
wieder entfernen oder eine Adresse von Hand hinzufügen. Listen mit mehr als fünf Einträgen zeigen
zuerst nur die neuesten; „Alle … anzeigen“ klappt sie auf, dann lassen sie sich durchsuchen.

**Newsletter abbestellen:** Bietet eine Mail das Abbestellen an (Kopfzeile
„List-Unsubscribe“), steht über dem Text „Diese Mail kommt über einen Verteiler.“ mit
dem Knopf „Abbestellen“. Nach einer Rückfrage meldet Briefkarsten dich direkt ab, wenn
der Absender das ohne Webseite erlaubt (Ein-Klick), sonst mit einer kurzen Abmelde-Mail.
Bietet der Absender nur eine Webseite an, öffnet sie sich nach der Rückfrage im Browser.
Bei Phishing-Verdacht erscheint der Knopf nicht.

**Regeln:** Einstellungen › Regeln (oder Rechtsklick aufs Konto). Vorhandene
Regeln sind zugeklappt und zeigen nur Name und Kurzfassung, ein Klick klappt sie
auf. Je Regel:
Absender, Empfänger, Betreff enthält … und/oder „mit Anhang“, dann verschieben,
als gelesen markieren, markieren (Fähnchen). Regeln laufen beim Abgleich auf neue Mails
im Posteingang, auch bei geschlossenem Fenster, und liegen verschlüsselt in der
Kontodatei. „Jetzt auf Posteingang anwenden“ sortiert auch vorhandene Mails.

**Wiedervorlage:** Rechtsklick auf eine Mail › Wiedervorlage › Später heute,
Morgen, Am Wochenende, Nächste Woche oder In einem Monat. Die Mail wandert in
den Ordner „Wiedervorlage“ und kommt zum Zeitpunkt (beim nächsten Abgleich, also
spätestens nach fünf Minuten) zurück in ihren Ordner. Der Ordner trägt ein
Uhrensymbol, jede Mail darin zeigt, wann sie zurückkommt. Wird sie vorher von
Hand verschoben, bleibt sie dort. „Ohne Antwort erinnern“ (in 3 Tagen oder in einer
Woche) passt etwa für eigene gesendete Mails: Kommt vorher eine Antwort in den
Posteingang, geht die Mail still in ihren Ordner zurück; sonst liegt sie zum
Zeitpunkt im Posteingang.

**Lesen:** Aktionen, Betreff, Absender, Tags, Einladungen, Anhänge und
Hinweise bleiben oben stehen, nur der Mailtext scrollt. Unten rechts vergrößert
oder verkleinert ein Regler den Mailtext (50 bis 200 %), ein Klick auf die
Prozentzahl setzt ihn zurück. Die Größe der ganzen Oberfläche stellst du unter
Einstellungen › Darstellung › Textgröße ein.

**Links prüfen:** Fährst du mit der Maus über einen Link in der Mail, zeigt eine Leiste
unten links im Lesebereich, wohin er führt, wie die Statusleiste eines Browsers. Der
Rechnername ist hervorgehoben, lange Adressen sind hinten mit „…“ gekürzt. Ist die
Linkprüfung an (Einstellungen › Datenschutz), färbt sich die Leiste bei unklaren Links
gelb und bei gefährlichen rot und nennt die Gründe. Gefährliche Links öffnen sich erst
nach einer Rückfrage.

**Links online prüfen (ab 0.4):** Unter Einstellungen › Datenschutz lässt sich unter
„Links prüfen“ zusätzlich „Zusätzlich online prüfen (Google Safe Browsing)“ einschalten.
Dafür brauchst du einen eigenen, kostenlosen API-Schlüssel: In der Google Cloud Console
ein Projekt anlegen, die „Safe Browsing API“ aktivieren und unter „Anmeldedaten“ einen
API-Schlüssel erstellen. Den Schlüssel trägst du ein und klickst „Speichern und testen“;
Briefkarsten speichert ihn nur, wenn eine Probeabfrage klappt. Danach zeigt die Linkleiste
beim Überfahren erst ein Ladesymbol mit „Wird geprüft …“ und dann das Ergebnis. Meldet
Google eine Adresse, wird die Leiste rot und ein Klick fragt nach („Trotzdem öffnen“).
An Google geht nur der Anfang einer Prüfsumme der Adresse, nie die Adresse selbst. Kein
Schutz ist lückenlos: Google kann nicht garantieren, dass die Daten vollständig und
fehlerfrei sind. Ohne Schlüssel oder ohne Verbindung gilt nur die lokale Prüfung.

**Formatierungsleiste:** Sie steht unter dem Text, darüber oder schwebt am markierten Text. Den Platz
wählst du im Editor mit dem letzten Knopf der Leiste oder unter Einstellungen › Allgemein. Schwebend
erscheint sie erst, wenn du Text markierst; Bild, Emoji und Anhang bleiben dann unten erreichbar.

**Papierkorb und Junk automatisch leeren:** Unter Einstellungen › Konten legst du je Konto fest, nach
wie vielen Tagen (7, 14, 30 oder 90) Mails aus Papierkorb und Junk endgültig verschwinden, auch auf dem
Server. Anfangs ist das aus. Gezählt wird ab dem Einschalten oder ab dem Tag, an dem Briefkarsten die
Mail zuerst in dem Ordner sieht, nicht ab ihrem Datum.

**Schreiben:** Die Formatierungsleiste im Editor enthält Schriftart (alle installierten Systemschriften),
-größe und Formatierung, Bilder, Emojis und Anhänge. Unter „Mehr“ (…) oben stehen Wichtigkeit,
„Als Entwurf speichern“, Maximieren (die Liste wird ausgeblendet) und ein eigenes Fenster für die Mail. Angehängte Dateien
lassen sich vor dem Senden mit einem Klick öffnen oder speichern.

**Antworten im Originalformat:** Beim Antworten und Weiterleiten steht die Originalmail mit ihrer
Gestaltung und ihren Bildern unter deinem Text, im dunklen Modus auf weißem Grund. Sind externe
Bilder dieses Absenders nicht erlaubt, lädt der Editor sie nicht und weist darauf hin; mitgeschickt
werden sie trotzdem. Reine Textmails werden als Text zitiert.

**Rechtschreibprüfung:** Unbekannte Wörter unterstreicht der Editor rot, Deutsch und Englisch
zugleich. Ein Rechtsklick auf das Wort zeigt Vorschläge und nimmt es auf Wunsch in dein Wörterbuch
auf. Zitate und die Signatur bleiben ausgenommen. Geprüft wird nur auf deinem Rechner mit den
Wörterbüchern des Systems: unter Windows die der installierten Sprachen, unter Linux die von hunspell
(Pakete `hunspell-de-de` und `hunspell-en-us`, unter Arch `hunspell-de` und `hunspell-en_us`). Fehlt
eine Sprache, wird sie nicht geprüft. Ausschalten und eigene Wörter entfernen kannst du unter
Einstellungen › Allgemein.

**Schriftfarbe, Bilder und Emojis:** Das „A“ mit Farbbalken färbt den markierten
Text in der zuletzt gewählten Farbe; der kleine Pfeil daneben öffnet 16
Standardfarben und „Eigene Farbe …“ mit einem Farbfeld und der Eingabe als Hex-Wert. Das
Bild-Symbol fügt ein Bild direkt in den Text ein (höchstens 5 MB je Bild, breite
Fotos werden auf 640 Pixel verkleinert angezeigt); ein kopiertes Bild oder
Bildschirmfoto lässt sich auch mit Strg+V einfügen. Beim Senden werden die
Bilder als eingebettete Bilder mitgeschickt, so dass sie auch in Outlook, Gmail
und Thunderbird erscheinen. Das Smiley öffnet die Emoji-Auswahl mit Gruppen und
den zuletzt benutzten Emojis.

**Empfänger-Verlauf:** In den Feldern An, Cc und Bcc stehen die Adressen oben,
an die das gewählte Absenderkonto schon geschrieben hat (mit Uhr-Symbol), auch deine
eigene, wenn du dir selbst schreibst. Eine Adresse steht dort, sobald eine Mail an sie gesendet ist,
die zuletzt angeschriebene ganz oben. Klickst du in ein leeres Feld oder drückst
Pfeil nach unten, zeigt die Liste diesen Verlauf. Beim Öffnen einer neuen Mail steht
der Cursor im Feld An, die Liste bleibt aber zu, bis du klickst oder tippst.
Wechselst du oben das Konto, wechselt auch der Verlauf.

**Anhang-Erinnerung:** Steht in deinem Text ein Wort wie „anbei“, „Anhang“,
„angehängt“, „angefügt“, „beigefügt“ oder „Anlage“ (auch „attached“) und ist
keine Datei angehängt, erscheint über dem Text ein gelber Hinweis mit „Datei
anhängen“. Zitierte Mails und die Signatur zählen nicht mit. Sendest du trotzdem,
fragt die Leiste „Ohne Anhang senden?“; „Ohne Anhang senden“ schickt die Mail ab,
„Abbrechen“ lässt sie offen.

**Anhänge speichern:** Beim Speichern eines Anhangs (im Lesebereich wie im
Editor) fragt ein Dialog, wohin. Er schlägt den Dateinamen vor und startet im
zuletzt gewählten Ordner, beim ersten Mal in Downloads. „Abbrechen“ speichert
nichts. Danach zeigt „Im Ordner zeigen“ die Datei im Dateimanager. Programme, Skripte,
Verknüpfungen, Installationspakete und Office-Dateien mit Makros (etwa .docm) lassen sich
nur speichern, nicht direkt öffnen.
Ob die Signatur auch beim Antworten eingefügt wird, stellst du je Konto unter
Einstellungen › Konten ein. Der Editor speichert alle 20 Sekunden einen Entwurf; „Verwerfen“
entfernt ihn wieder aus dem Entwürfe-Ordner, auch wenn gerade
gespeichert wird. Das gilt auch für einen Entwurf, den du aus „Entwürfe“ zum Weiterschreiben
geöffnet hast. Es bleibt immer nur die letzte Fassung liegen. Löschst du allen Text wieder,
verschwindet auch der gespeicherte Entwurf. Findet die App beim Verwerfen auf dem Server keine
Fassung, sagt sie es dir.

**Absender wählen:** Hast du mehrere Konten, wählst du es unter „Von“. Haben zwei Konten dieselbe
Adresse, steht der Anbieter dahinter. Weitere Absenderadressen eines Kontos (etwa info@ und
rechnung@) trägst du unter Einstellungen › Konten ein, auf Wunsch mit eigenem Namen; sie stehen dann
ebenfalls unter „Von“. Antworten gehen von der Adresse raus, an die die Mail kam. Dein Mailserver muss
das Senden mit der Adresse erlauben.

**Andere Mail lesen, während du schreibst:** Klickst du bei offenem Editor im Lesebereich
auf eine Mail in der Liste, öffnet sie sich wie gewohnt. Der Editor schließt sich dabei und
legt das Geschriebene automatisch in „Entwürfe“ ab; von dort schreibst du später weiter.
Ein leerer Editor hinterlässt keinen Entwurf.

**Wichtigkeit:** Unter „Mehr“ (…) im Editor setzt du die Wichtigkeit auf hoch oder niedrig. Sie
steht dann neben dem Betreff, ein Klick darauf nimmt sie zurück. Empfänger mit Outlook, Thunderbird und den meisten anderen Programmen
sehen das. In der Mailliste steht bei wichtigen Mails ein rotes Ausrufezeichen,
bei unwichtigen ein blauer Pfeil. Mails, die vor Version 0.3.5 schon geladen waren,
zeigen keine Wichtigkeit.

**Empfänger-Vorschläge mit Avatar:** Die Vorschläge im Feld An, Cc und Bcc zeigen
Logo oder Initialen. Ausschalten lässt sich das unter Einstellungen › Darstellung ›
Avatare.

**Tags:** Rechtsklick auf eine Mail › Tag. Tags sind farbige
Markierungen und liegen als IMAP-Schlüsselwörter auf dem Server, sind also auf
allen Geräten gleich. Die fünf Standard-Tags entsprechen den Schlagwörtern
von Thunderbird ($label1 bis $label5). Name und Farbe (aus der Palette oder frei gewählt) stellst du unter
Einstellungen › Tags ein, Regeln können Tags automatisch setzen.
Server, die keine eigenen Schlüsselwörter speichern, melden das beim Setzen.

**Drucken und PDF:** Strg+P, „Mehr“ (…) über der Mail oder Rechtsklick ›
„Drucken / als PDF …“. Gedruckt wird die Mail mit Kopf (Betreff, Von, An, Cc,
Datum, Anhänge). Als PDF speichern geht über den Druckdialog des Systems
(Windows: „Microsoft Print to PDF“, Linux: „In Datei drucken“). Externe Bilder
erscheinen nur, wenn sie für die Mail geladen wurden.

**Dunkler Modus für Mails:** Briefkarsten färbt Text, Hintergründe und Rahmen von
HTML-Mails dunkel um. Bilder und Logos bleiben dabei in ihren echten Farben, auch
Produktfotos, die eine Mail mit ihrer hellen Kachel verschmilzt.
Grundsatz ist helle Schrift auf dunklem Grund: Jede Fläche wird dunkel, auch farbige
Knöpfe und Abschnitte (sie behalten ihren Farbton), und jede Schrift wird hell genug, um
sich klar abzuheben. Was schon dunkel gestaltet ist, etwa ein schwarzer Block mit weißer
Schrift, bleibt so, wie der Absender ihn gestaltet hat. Mails, die selbst eine dunkle
Darstellung mitbringen oder schon ganz dunkel gestaltet sind, zeigt Briefkarsten so, wie
der Absender sie gedacht hat. Bleiben darin trotzdem helle Flächen mit heller Schrift
(etwa in Sicherheitsmails von Google), werden nur diese Flächen abgedunkelt. Der
Seitenhintergrund einer Mail geht im dunklen Modus nahtlos in den Lesebereich über, ohne
abgesetzten Kasten und ohne hellen Streifen unter kurzen Mails. Damit nichts weiß aufblitzt, erscheint eine Mail erst,
wenn sie fertig umgefärbt ist, spätestens nach einer Viertelsekunde.

**Mail hell anzeigen:** Im dunklen Modus werden HTML-Mails abgedunkelt. Ist
eine Mail so schlecht lesbar, zeigt „Mail hell anzeigen“ unter „Mehr“ (…) über der Mail
diese eine Mail weiß wie im Original; „Mail dunkel anzeigen“ dunkelt sie wieder ab. Briefkarsten
merkt sich die Wahl je Mail. Im hellen Modus und bei „Mails immer mit weißem
Hintergrund“ (Einstellungen › Darstellung) gibt es den Eintrag nicht. Unter
Einstellungen › Ansicht lässt er sich als Knopf in die Leiste über der Mail holen.

**Gmail mit App-Passwort:** Beim Hinzufügen eines Kontos gibt es die Karte „Gmail mit
App-Passwort“. Die Server von Gmail sind dann schon eingetragen, du gibst nur deine
Adresse und ein App-Passwort ein. Der Knopf daneben öffnet die Google-Seite
„App-Passwörter“, auf der du eines erstellst; das setzt die Bestätigung in zwei
Schritten voraus und geht bei manchen Firmenkonten nicht. Leerzeichen im kopierten
Passwort entfernt Briefkarsten selbst. „Mit Google anmelden“ bleibt der zweite Weg;
diese Anmeldung ist noch nicht von Google geprüft, Google zeigt deshalb einen
Warnhinweis.

**Konten:** Unter Einstellungen › Konten hat jedes Konto einen Anzeigenamen,
den Empfänger als Absender sehen („Vorname Nachname <adresse>“), eine Farbe
(aus der Palette oder frei gewählt), eine Signatur und den Zeitraum für den
Offline-Speicher. Die Akzentfarbe der Oberfläche lässt sich unter
Einstellungen › Darstellung ebenfalls frei wählen.

**Lokaler Cache:** Im aufgeklappten Konto zeigt „Lokaler Cache“, wie groß die
verschlüsselte Cache-Datei ist, wie viele Mails darin liegen und wie viele davon
samt Text und Anhängen offline verfügbar sind. „Komprimieren“ gibt freien Platz
in der Datei an das System zurück (der Hinweis sagt, wie viel ungefähr). „Cache
leeren …“ löscht nach einer Rückfrage alle lokal gespeicherten Mails des Kontos;
auf dem Server bleibt alles, und der Abgleich lädt die Mails gleich neu.
Postausgang, Regeln und lokale Tags bleiben erhalten.
Lässt sich eine Speicherdatei beim Start nicht entschlüsseln, legt Briefkarsten sie mit der
Endung `.defekt` im Ordner `cache` daneben und beginnt mit einer neuen.

**Mailliste und Offline-Zeitraum:** Alle Mails im eingestellten Zeitraum (oder
alle, bei „Alles“) lädt Briefkarsten selbst; die Liste hängt beim Scrollen die
nächsten von selbst an. Nur bei einem begrenzten Zeitraum erscheint am Ende
„Ältere Nachrichten vom Server laden“ für Mails, die älter sind.

**Phishing-Hinweis:** Gibt sich ein Absender im Namen als bekannte Firma aus
(etwa „DHL Paket“, „PayPal“, eine Bank), schreibt aber von einer anderen Domain,
oder nennt der Name eine fremde Adresse, zeigt die Liste vor dem Namen ein rotes
Schild. Volksbanken, Raiffeisenbanken und Sparkassen schreiben oft von
regionalen Domains (etwa „vbkraichgau.de“ oder „ksk-reutlingen.de“); eine
deutsche oder österreichische Domain mit dem üblichen Kürzel am Anfang gilt
deshalb als echt. Ebenso Mails von Endungen, die nur die Firma selbst vergeben darf
(etwa Microsoft Teams von „teams.mail.microsoft“), und von Länderdomains mit genau
dem Firmennamen wie „amazon.at“ oder „paypal.ch“. Im Lesebereich erscheint dann ein roter Kasten mit den Gründen, die
Absenderadresse ist rot unterstrichen. Ebenso, wenn dein Mailserver die
Absenderprüfung als fehlgeschlagen meldet (DMARC, oder SPF ohne gültige
DKIM-Signatur). „In Junk verschieben“ verschiebt die Mail, „Absender vertrauen“
blendet den Hinweis für diese Adresse künftig aus (rückgängig unter
Einstellungen › Datenschutz), „Details“ zeigt das Prüfergebnis des Servers.

**Spam-Verdacht:** Kommen mehrere Anzeichen zusammen, etwa typische Spam-Wörter im
Betreff („Casino“, „Bonus“, „Gewinner“), ein Anzeigename ohne Bezug zur Adresse und ein
Absender, den dein Mailserver nicht bestätigen konnte, zeigt der Lesebereich einen
gelben Hinweis „Diese Nachricht sieht nach Spam aus“ mit „In Junk verschieben“. Links in
so einer Mail gelten nie als „Unauffällig“. Alles wird lokal geprüft, nichts wird online
nachgeschlagen.

Im dunklen Modus werden auch Mails mit gesperrten externen Hintergrundbildern
abgedunkelt; erst wenn du die Bilder lädst, bleiben Flächen mit Bild so, wie der
Absender sie gestaltet hat.

**Absender-Logos:** Die Website-Symbole (Favicons) der Absender-Domains werden
einmal geladen und verschlüsselt im lokalen Speicher aufgehoben, gefundene
30 Tage, fehlende 7 Tage. Geladen wird nur von der Hauptdomain (bei
„news.shop.example“ also von „shop.example“), zuerst das große Symbol für
Startbildschirme, dann das größte Symbol der Startseite, dann „favicon.ico“. Sehr
kleine Symbole (unter 32 Pixeln) ersetzt Briefkarsten durch Initialen. In der Mailliste
und in Benachrichtigungen erscheint ein Logo nur, wenn dein Mailserver den Absender
per DMARC bestätigt hat; sonst stehen dort die Initialen, damit eine gefälschte Mail
nicht mit dem echten Firmenlogo daherkommt. Unter Einstellungen › Darstellung lässt sich „nur
Initialen“ wählen, dann wird nichts geladen. Symbole mit eigenem farbigem Grund (etwa ein
rotes Quadrat mit Buchstaben) füllen den runden Avatar ganz aus. Logos ohne eigenen
Grund stehen auf einem weißen Kreis, auch im dunklen Modus.

**Minispiel:** Das versteckte Spiel heißt „Briefkarsten Simulator“. Starten
lässt es sich auch über das Suchfeld: Strg+F oder Strg+K, dann „Starte Briefkarsten
Simulator“ (findet sich auch mit „Spiel“). Beim Stufenwechsel zeigt eine Einblendung jede
Neuheit mit Symbol, Name und einem kurzen Hinweis darunter, ab drei Neuheiten
in zwei Spalten. Die Tasten
stehen auf dem Startbildschirm und im Pausenbildschirm (P). In späteren Stufen
fahren Autos entgegen, knurrende Hunde rennen weiter und springen im Bogen auf
den Postboten zu. In Stufe 10 stapfen Kampfroboter heran: Erst glüht ihr Auge rot,
dann schießen sie einen Laser schräg herab auf die Stelle, an der du stehst. Über
den Roboter selbst kommst du nur mit Doppelsprung. Der Laserstrahl kommt sichtbar
aus dem Auge und bleibt dort, solange er herausschießt. Ab Stufe 9 fallen Kometen;
eine rote Markierung zeigt den Einschlag. Kometen sind verschieden groß, und die
Markierung ist so breit wie der Krater, der entsteht. Der Krater brennt danach weiter
und muss übersprungen werden, sonst kostet er ein Herz; über die größten kommst du nur
mit Doppelsprung. Ab 50 zugestellten Briefen huscht ab und zu eine Kristall-Echse
vorbei. Ihr Auftauchen meldet ein kleiner roter Schriftzug. Erwischst du sie, zeigt
ein dunkles Band über die ganze Breite einen Spruch in großer roter Schrift. Es
verschwindet nach gut zwei Sekunden und lässt Boden und Figur frei. Das Spiel beginnt etwas
schneller als früher. Das Spiel wird auch im großen Fenster in voller
Bildschirmauflösung gezeichnet und bleibt scharf.

In der Luft bringt dich Pfeil nach unten (oder S) schnell wieder auf den Boden. Wechselst du
das Fenster oder klickst neben das Spiel, hält die Runde an. Schließt du es mitten in der
Runde, zählt dein Stand trotzdem für Rekord und Bestenliste.

Jede Figur hat eine Stärke: Bei Briefkarsten hält die Postrüstung 8 statt 5 Sekunden,
Briefkerstin bekommt den Bonus schon nach 7 statt 10 Treffern in Folge, und beim Briefbot
wirken Giftbriefe nicht.

Auf dem Start- und Endbildschirm gibt es vier Schalter, per Klick oder Taste:

- **T, Tagestour:** Eine Strecke, die an einem Tag bei allen mit derselben Version gleich ist, mit eigenem Tagesrekord.
  Die Tagestour zählt nicht für den normalen Rekord.
- **M, Mütze:** Wechselt zwischen den Mützen, die du freigeschaltet hast.
- **K, Klang:** Kurze Retro-Klänge, ab Werk aus.
- **E, Erfolge:** Neun Erfolge, zum Beispiel für die Kristall-Echse oder Stufe 10 ohne
  Treffer. Jeder schaltet eine Mütze frei.

Nach der Runde siehst du Briefe, Pakete und Geschenke, die längste Serie, umgehauene Gegner
und woran es lag, daneben deine fünf besten freien Runden. Ist im System „weniger Bewegung“
eingestellt, entfallen Kippen, Wackeln, Drehen, Wetterleuchten und das Blinken nach Treffern.

Das Spiel hat 20 Stufen zu je 30 Sekunden. Danach erreichst du das Postamt und bekommst
10 Punkte je übrigem Herz. Dann beginnt die Endlosrunde: Ab Stufe 21 kommen alle Gegner und
Katastrophen zugleich vor, eine davon steht je Stufe im Mittelpunkt, das Wetter wechselt, und
jede Stufe ist schneller und dichter als die vorige. Ab Stufe 11 kommt mit jeder Stufe eine
Katastrophe dazu. Sie erscheint gleich nach der Einblendung und auf ihrer Stufe
besonders oft:

- Stufe 11, Erdbeben: Das Bild wackelt, der Boden reißt auf, Spalten überspringen.
- Stufe 12, Sturm: Es regnet, Trümmer fliegen tief (springen) oder hoch (unten bleiben).
- Stufe 13, Tornados: Sie machen keinen Schaden, wirbeln dich aber weit nach oben, und
  das Bild dreht sich kurz mit. Fliegst du oben hinaus, zeigt ein gelber Pfeil, wo du bist.
- Stufe 14, Gewitter: Eine flackernde Wolke warnt, dann schlägt der Blitz ein und lässt
  eine Strompfütze zurück. Dazu gibt es den blauen Strompinguin: 10 Sekunden lang
  treffen Blitze die Gegner in der Nähe von selbst.
- Stufe 15 und 16, Winter: Es schneit, die Häuser sind verschneit, der Vulkan ist ruhig.
  Auf Stufe 15 hagelt es (die Schatten zeigen, wo die Körner einschlagen), auf Stufe 16
  schlittern Eisblöcke heran. Läufst du in einen hinein, frierst du 2 Sekunden ein und
  kannst nicht springen, verlierst aber kein Herz. Im Schnee liegen Geschenke, die du
  wie Pakete einsammelst (bis zu drei) und beim Weihnachtsmann mit seinen Elfen abgibst,
  je 3 Punkte.
- Stufe 17, Sandsturm: Breite Staubwände nehmen die Sicht.
- Stufe 18, Ufos: Grünes Leuchten warnt, dann kommt ein Strahl.
- Stufe 19, Felslawine: Felsbrocken rollen heran.
- Stufe 20, Schwarzes Loch: Solange es im Bild ist, ist die Schwerkraft viel schwächer.
  Nicht hineinspringen.

Ab Stufe 15 brennen die Häuser nicht mehr. Bis Stufe 20 bleibt jede Katastrophe nur zwei Stufen
über ihre eigene hinaus im Spiel, und es sind höchstens drei Gefahren gleichzeitig
unterwegs. Alle Gegner kommen auf ihrer ersten Stufe am häufigsten und danach
seltener. Nach einem Treffer bist du 3 Sekunden unverwundbar.

Damit der Rekord fair ist, hat jede Stufe gleich viele Briefkästen (12), ab Stufe 3
dazu 4 Pakete und 2 Paketkästen, im Schnee 4 Geschenke und zweimal den
Weihnachtsmann. Zufällig sind nur Reihenfolge, Abstände und Höhen. Unter den Zählern
für Pakete und Geschenke steht, wie viele Meter es bis zum nächsten Paketkasten oder
Weihnachtsmann sind.

Zum Testen gibt es einen Godmode: Zehnmal hintereinander G drücken (höchstens
anderthalb Sekunden Pause dazwischen). Oben in der Mitte steht dann dezent
„Godmode“. Du bekommst keinen Schaden, Diebe klauen nichts, und in den Gully fällst
du nicht. Nochmal zehnmal G schaltet ihn wieder aus. Eine Runde, in der er an war, zählt
weder für Rekorde noch für Erfolge.

## Outlook-Datendateien (.pst) importieren

Einstellungen › Konten › „Outlook-Datendatei (PST) importieren …“ (oder Rechtsklick auf ein IMAP-Konto).
Nach der Dateiauswahl zeigt Briefkarsten die Ordner der Datei mit der Zahl
ihrer Mails. Der Import lädt alle Mails in einen neuen Ordner
„PST-Import <Dateiname>“ des gewählten Kontos hoch, die Ordnerstruktur bleibt
darunter erhalten, Gelesen/Ungelesen ebenso. Bestehende Ordner werden nicht
angefasst. Kontakte, Termine und Aufgaben werden übersprungen. Unterstützt
werden Unicode-PST (Outlook 2003 und neuer) und ältere ANSI-Dateien;
gelesen wird mit Microsofts Bibliothek
[outlook-pst](https://github.com/microsoft/outlook-pst-rs) (MIT).

## Suche

Tippen im Suchfeld filtert die angezeigte Liste sofort, auch nach Wörtern im ganzen Text der Mails.
Das geht ohne Verbindung, findet aber nur Mails, deren Inhalt schon auf dem Rechner liegt. **Eingabe** sucht
im aktuellen Ordner auf dem Server (Volltext, bei Gmail mit der Gmail-Suche),
**Umschalt+Eingabe** sucht in allen zwischengespeicherten Ordnern aller Konten.
Treffer zeigen ihren Ordner; **Esc** oder „Suche beenden“ führt zurück.

Das Suchfeld ist zugleich die Befehlsliste. **Strg+F** oder **Strg+K** springt
hinein. Unter dem Feld stehen beim Tippen zuerst die beiden Mailsuchen, darunter
passende Befehle, Ordner („Gehe zu“) und Ziele zum Verschieben, zum Beispiel
„Kalender“, „Dunkler Modus“ oder „Verschieben nach Archiv“. Mit den Pfeiltasten
wählst du aus, Eingabe führt aus. Ohne Text zeigt die Liste alle Befehle. Sobald
Suchoperatoren wie `from:` oder `-wort` im Feld stehen, bleibt es bei der Mailsuche.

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

![Suche in allen Ordnern](search.png)

Neue Mails im Posteingang erscheinen per IMAP IDLE sofort, auch wenn im
Hintergrund gerade ein langer Abgleich läuft; die Verbindung wird alle fünf
Minuten erneuert, damit Router sie nicht still kappen. Nach dem Aufwachen aus dem
Ruhezustand oder wenn das Netz zurückkommt, baut Briefkarsten sie sofort neu auf. Gelesen und Markierung
aus anderen Programmen kommen für den Posteingang ebenfalls per IMAP IDLE an, für den angezeigten Ordner außerdem beim Öffnen, wenn das
Fenster in den Vordergrund kommt, und alle zwei Minuten.

## Portable Windows-Version

Der GitHub-Actions-Build (`.github/workflows/build.yml`) erzeugt
`Briefkarsten-portable-windows-x64.zip`: in einen eigenen Ordner entpacken, `Briefkarsten.exe` starten.
Die EXE ist immer portabel: Alle Daten liegen in `data\` daneben, eine
`portable.txt` ist nicht nötig. Unter Einstellungen › Datenschutz lässt sich ein
anderer Datenordner wählen; Briefkarsten kopiert die Daten beim Neustart dorthin. Beim ersten Start wählt man zwischen Master-Passwort
(funktioniert auf jedem Rechner) und dem Windows-Schlüsselbund. Voraussetzung ist
die WebView2-Laufzeit, die bei Windows 10 und 11 dabei ist.

## Benachrichtigungen

Windows zeigt Benachrichtigungen nur für Apps mit registrierter AppUserModelID.
Briefkarsten trägt sie beim Start unter
`HKCU\Software\Classes\AppUserModelId\org.briefkarsten.app` ein (Name und Symbol,
keine Administratorrechte). Unter Einstellungen › Allgemein lässt sich eine
Probe-Benachrichtigung senden.

Kommt genau eine neue Mail, zeigt die Benachrichtigung (unter Windows und Linux) das
Absenderbild: das Logo der Domain oder die Initialen, je nach Einstellung „Avatare“. Darunter stehen
die Knöpfe „Gelesen“, „Archivieren“ und „Löschen“, ein Klick auf die Meldung selbst öffnet
Briefkarsten. Meldungen über mehrere neue Mails haben keine Knöpfe.

- Windows: Knöpfe und Klick wirken, solange die Meldung auf dem Bildschirm steht. Im Info-Center
  bewirken sie nichts mehr.
- Linux: Ob Knöpfe erscheinen, entscheidet die Arbeitsumgebung.
- Ist Briefkarsten beendet, bewirken die Knöpfe nichts.

Am Taskleisten-Symbol steht unter Windows die Zahl ungelesener Mails (ab 100 „99+“), unter Linux in KDE
Plasma, Dash to Dock und Plank.

## Arbeitsspeicher

Briefkarsten hält den Speicherbedarf klein: Die Mailliste zeichnet nur die
Zeilen, die gerade zu sehen sind, auch bei tausenden Mails im Ordner.

**Im Hintergrund weiterlaufen** (Einstellungen › Allgemein): Schließt du das
Fenster, entfernt Briefkarsten die Oberfläche ganz aus dem Speicher. Abruf,
Benachrichtigungen und der türkise Punkt am Symbol im Infobereich laufen weiter.
Ein Linksklick auf das Symbol öffnet Briefkarsten, ein Rechtsklick zeigt das Menü
mit „Briefkarsten öffnen“ und „Beenden“, auch unter Linux (KDE Plasma, GNOME mit
AppIndicator-Erweiterung, Xfce, Cinnamon). Das Öffnen baut das Fenster in etwa einer Sekunde wieder auf; dabei
öffnet sich der Posteingang neu.

**Fensterlage:** Briefkarsten merkt sich Größe, Position (samt Monitor) und ob das
Fenster maximiert war, und öffnet es beim nächsten Start und beim Öffnen aus dem
Infobereich genauso wieder. Ist der Monitor nicht mehr angeschlossen, erscheint das
Fenster auf dem Hauptmonitor. Unter Wayland dürfen Programme ihre Position nicht selbst
setzen; dort merkt sich Briefkarsten Größe und „maximiert“, und auf welchem Monitor das
Fenster erscheint, entscheidet die Arbeitsumgebung (unter KDE Plasma lässt sich das über
eine Fensterregel festlegen).

**Hardwarebeschleunigung** (Linux und Windows, Einstellungen › Darstellung): Seit
Version 0.3.6 ist sie überall anfangs an. Ohne sie zeigt WebKit unter Linux mit Wayland
und manchen Grafiktreibern nur ein schwarzes Fenster; schaltest du sie aus, verwendet
Briefkarsten deshalb einen einfacheren Zeichenweg, der immer ein Bild zeigt, aber
langsamer reagiert. Unter Windows spart das Ausschalten Speicher (der „WebView2
GPU-Prozess“ im Task-Manager). Ohne Hardwarebeschleunigung schaltet Briefkarsten alle
Animationen ab, etwa das Einblenden der Menüs. Die Änderung gilt nach einem Neustart
von Briefkarsten.

Unter Windows gibt Briefkarsten außerdem Speicher frei, solange das Fenster minimiert ist.

## Updates

Ab Version 0.2.0 sucht Briefkarsten selbst nach Updates. Unter
Einstellungen › Allgemein › Updates lässt sich wählen: **Aus**, **Benachrichtigen**
(Standard, Hinweis beim Start und alle 12 Stunden) oder **Automatisch** (im
Hintergrund laden und Signatur prüfen; installiert und neu gestartet wird erst,
wenn du in der Hinweisleiste „Jetzt neu starten“ wählst). Selbst aktualisieren können sich das Windows-Setup (`…_x64-setup.exe`) und
das AppImage; MSI, portable ZIP, `.deb` und Arch-Paket bekommen nur den Hinweis
mit Link zum Download. Dort steht auch die installierte Version.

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
- Phishing-Hinweise prüfen Anzeigename gegen Absender-Domain und den obersten
  Kopf „Authentication-Results“ des eigenen Servers (tiefere Köpfe kann der Absender fälschen).
- Absender-Logos liegen verschlüsselt in `cache/local.db`; geladen wird nur über HTTPS
  von der Hauptdomain des Absenders (nie von einer Subdomain, die verraten könnte, wann
  du eine Mail geöffnet hast), und nur, was wirklich ein Bild ist. In der Mailliste und in
  Benachrichtigungen erscheinen Logos nur bei bestandener DMARC-Prüfung.
- Newsletter werden nur nach Rückfrage abbestellt und nie über unverschlüsselte
  http-Adressen.
- Ein losgelöstes Editor-Fenster bekommt seinen Inhalt nur im Arbeitsspeicher übergeben.
- Updates werden nur installiert, wenn ihre Signatur zum öffentlichen Schlüssel in
  `src-tauri/updater.pub` passt. Der private Schlüssel liegt nur als GitHub-Secret vor.
