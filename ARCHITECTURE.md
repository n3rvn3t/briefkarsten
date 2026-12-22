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
│   │                 Trait `MailBackend` für Empfangsprotokolle, Fehler-Typen,
│   │                 Mail-Auswertung, iCalendar-Einladungen (`ical`) und
│   │                 Phishing-Prüfung (`phishing`)
│   ├── mail-imap     IMAP4rev1/rev2 über async-imap + tokio-rustls, IDLE, XOAUTH2
│   ├── mail-pop3     POP3 (bisher nur Grundgerüst; geplant: lokale Ordner,
│   │                 „Kopie auf Server lassen“)
│   ├── mail-smtp     Versand über lettre (STARTTLS/SSL, PLAIN/LOGIN/XOAUTH2);
│   │                 Wichtigkeit als `Importance`, `X-Priority` und `Priority`
│   ├── mail-auth     Google- und Microsoft-OAuth2 (Auth-Code + PKCE, Loopback-Redirect),
│   │                 Token-Refresh, Passwörter/Tokens im OS-Schlüsselbund (keyring),
│   │                 kleine HTTPS-Abrufe (`web`: Favicons, Startseiten,
│   │                 Ein-Klick-Abbestellen nach RFC 8058), Online-Linkprüfung
│   │                 (`safebrowsing`: Google Safe Browsing v5 mit Hash-Präfixen)
│   ├── mail-store    Lokaler Cache je Konto, verschlüsselt mit SQLCipher; Ordner,
│   │                 Kopfdaten, Rohmails, Postausgang; dazu `local.db` für
│   │                 Kontakte, Kalender und zwischengespeicherte Favicons
│   ├── mail-pst      Outlook-Datendateien lesen (Microsofts outlook-pst) und
│   │                 jede Mail als RFC 822 bauen; RTF-Körper → HTML (MS-OXRTFEX)
│   ├── spell         Rechtschreibprüfung mit den Wörterbüchern des Systems
│   │                 (Windows: ISpellChecker, Linux: hunspell über `spellbook`)
│   └── avatar        Absender-Avatare: Hauptdomain fürs Logo (Public Suffix
│                     List, Crate `psl`), Fallback Initialen mit stabiler Farbe
├── src-tauri/        Tauri-App: Commands, Events ans Frontend, `engine` (Abgleich,
│                     Verbindungen, Regeln, Wiedervorlage, blockierte Absender,
│                     Offline-Warteschlange, PST-Import), Favicon-Cache
│                     (`favicons`), Tray, Fensterlage (`winstate`),
│                     Auto-Update, Datenordner (`paths`), Systemschriften
├── ui/               Svelte-Frontend (Ordner, Mailliste, Lesebereich, Kalender,
│                     Kontakte, Einstellungen, Minispiel)
├── packaging/arch/   PKGBUILD für Arch Linux / CachyOS
└── docs/             Anleitung, Entwicklung, Bildschirmfotos
```

Abhängigkeiten zeigen nur nach innen: Protokoll-Crates kennen `mail-core`,
`src-tauri` setzt alles zusammen. Jedes Crate ist einzeln testbar.

## Wechsel auf 0.4

0.4 hat dieselbe Kennung (`org.briefkarsten.app`), denselben Programmnamen und denselben Dienstnamen
im Schlüsselbund wie 0.3.6. Das Setup installiert deshalb über die alte Version, Datenordner und
Zwischenspeicher gelten weiter. Einstellungen von 0.3.6 erkennt `fromOldDesign`
(`ui/src/lib/oldsettings.ts`) daran, dass die Tabellenspalten fehlen: Dann übernimmt
`mergeOldSettings`, was jemand selbst geändert hat, sonst gilt der neue Standard.

**Übernahme aus der Testausgabe:** 0.4.0-neu1 bis neu5 liefen als „Briefkarsten Neu“ mit eigener
Kennung (`org.briefkarsten.neu`) daneben. Die Oberfläche ruft beim Start `take_over`
(`src-tauri/src/takeover.rs`). `find` sucht deren Datenordner: unter Windows über das Symbol, das sie
unter `AppUserModelId\org.briefkarsten.neu` einträgt (das liegt in ihrem Datenordner, auch bei einer
portablen Kopie), dann im Benutzerprofil und in Ordnern neben der EXE. Unter Einstellungen › Konten
lässt sich auch der Ordner einer anderen Kopie wählen. `Engine::take_over` (`engine/takeover.rs`)
übernimmt, was fehlt:

- Konten, die es hier noch nicht gibt (gleiche Adresse oder gleiche Anmeldung am gleichen Server
  gilt als vorhanden), mit ihrer bisherigen ID, Passwort oder Refresh-Token und der ganzen
  verschlüsselten Kontodatei samt Schlüssel. Regeln, Wiedervorlagen und lokale Tags stecken darin.
  Den Postausgang leert sie in der Kopie, damit wartende Mails nicht zweimal hinausgehen.
- Bei vorhandenen Konten nur die Regeln, und nur, wenn es noch keine gibt.
- Kontakte, Termine, blockierte Absender, den Safe-Browsing-Schlüssel und die eigene Microsoft-App.
- Einstellungen der Oberfläche aus dem `localStorage` der anderen WebView (WebKitGTK: SQLite, WebView2:
  LevelDB). Beim ersten Start gelten die der Testausgabe (`adoptTestSettings`), weil sie die
  neueren sind; bei einer Übernahme von Hand ändert `mergeOldSettings` nur, was hier noch auf dem
  Standard steht. Beide ordnen die Konten-IDs zu.

Am anderen Bestand ändert sich nichts: `mail_store::snapshot` liest die Datenbank mit `mode=ro` (bei
leerem Journal zusätzlich `immutable=1`) und kopiert sie über die Backup-Schnittstelle von SQLite,
auch während das andere Programm läuft; die LevelDB wird vor dem Öffnen kopiert, `ForeignKeyring` kann
nicht schreiben. Hat der andere Datenordner einen Tresor, fragt die Oberfläche einmal nach dessen
Master-Passwort. Danach legt `take_over_done` die Datei `takeover.done` an; ein Abbruch vorher
wiederholt die Übernahme beim nächsten Start, ohne etwas zu verdoppeln. Wurde eine portable
Testausgabe im selben Ordner ersetzt, holt `adopt_keyring` vor dem Öffnen ihre Schlüssel und
Zugangsdaten unter den eigenen Dienstnamen.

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
  Rechner fehlt der Schlüssel; der Cache wird dann beiseitegelegt und neu geladen,
  die Konten müssen neu angemeldet werden.

## Darstellung

Hell, Dunkel oder automatisch nach System, Stil „Modern“ (Tafeln mit Abstand und runden Ecken)
oder „Klassisch“ (Flächen bis zum Rand mit Linien), dazu Akzentfarben aus einer Palette oder
frei gewählt, auf Wunsch je Konto. Alle Farben leiten sich in `ui/src/app.css` per `color-mix`
aus `--accent-base` ab. `applyAppearance` setzt dazu `--accent-on` (Schrift auf dem Akzent) und
`--accent-text` (Akzent als Schrift auf hellem Grund); `ui/src/lib/accent.ts` rechnet beide so
aus, dass der Kontrast auch bei hellen Farben wie Gelb reicht. „Wie System“ löst die App selbst
auf, `data-theme` ist immer `light` oder `dark`. Die Einstellungen liegen im localStorage der
WebView.

**Aufbau** (`App.svelte`): `.sidebar`, `.stage` und auf Wunsch die Tagesspalte
(`DayColumn.svelte`). In `.stage` liegt die Mailansicht `.main` mit Liste und Lesebereich.
Kalender, Kontakte und Einstellungen (`SettingsView.svelte`) legen sich als `.over` darüber, die
Mailansicht bleibt darunter eingehängt, damit Entwurf und Scrollstand erhalten bleiben. `pane` ist
der wirksame Lesebereich: Bei „Rechts“ und weniger als 720 Pixel Platz gilt er als aus, dann
öffnet sich die Mail über der Liste (`fullView`), ohne die Einstellung zu ändern.

**Fensterleiste:** `TitleBar.svelte` zeichnet eine 34 Pixel hohe Leiste mit
`data-tauri-drag-region` und Knöpfen zum Minimieren, Maximieren und Schließen, auch im losgelösten
Editor. Sie liegt über den Dialogen, damit sich das Fenster immer bedienen lässt. Bei „System“
(`settings.titlebar`) fällt sie weg. Die Wahl steht zusätzlich in `fensterleiste.txt` im
Datenordner (`src-tauri/src/titlebar.rs`), weil `decorations` schon beim Anlegen des Fensters
feststehen muss; `set_own_titlebar` ändert offene Fenster sofort.

**Kurzhinweise und Auswahllisten:** `tooltip.ts` hört auf der ganzen Seite mit. Steht die Maus auf
einem Element mit `title`, legt es das Attribut beiseite (sonst zeichnete das Betriebssystem den
Hinweis) und zeigt den Text im eigenen Kärtchen `.tip`; beim Verlassen kommt das Attribut zurück.
Hinweise, die nur den vollständig sichtbaren Text wiederholen, entfallen. `Select.svelte` ersetzt
`<select>`: Der Fokus bleibt auf dem Knopf, die Liste hängt über `portal.ts` am Ende der Seite.
`accountOptions` (`accounts.ts`) nennt den Anbieter, wenn zwei Konten dieselbe Adresse haben.

**Eingaben:** Kästchen, Auswahlpunkte, Schieberegler und Zahlenfelder gestaltet `app.css` für die
ganze App. `DatePicker`, `TimePicker` und `ColorPicker` ersetzen die Fenster des Systems. Datum und
Farbe nutzen `Float.svelte`: Die Auswahl hängt am Ende der Seite, `placeNear` legt sie an den Knopf.
`inFloating` sorgt dafür, dass ein Klick darin das Fenster darunter offen lässt.
`SchedulePicker.svelte` (Vorschläge und eigene Zeit) dient dem Editor und dem Postausgang.

**Formatierungsleiste:** `settings.formatBar` legt fest, ob sie im Editor unter dem Text, darüber oder
schwebend erscheint. Schwebend steht sie als `.fmtfloat` am Ende der Seite, `placeAbove` (`portal.ts`)
legt sie über die Markierung. Einfügen (Bild, Emoji, Anhang) bleibt dann in einer kleinen Leiste unten.

**Platzhalter:** Solange eine leere Liste oder eine Mail lädt, erscheinen graue Balken (`.skel`),
bei Listen nach 120, bei Mails nach 150 Millisekunden. Sie pulsieren nur, wenn Bewegungen erlaubt
sind. `selectMessage` verwirft Antworten zu einer Mail, die inzwischen nicht mehr gewählt ist.

**Mehrfachauswahl:** `bulkActions` in `App.svelte` ist die eine Liste aller Aktionen. Der
Lesebereich zeigt daraus große Knöpfe; ohne Lesebereich oder bei offenem Editor steht sie als Leiste
über der Liste. Was in `settings` nicht gewählt ist, liegt unter „Mehr“.

**App-Symbol:** Quelle ist `src-tauri/icons/icon-source.svg`, für kleine Größen
`icon-source-small.svg`. Die Dateien nicht mit `tauri icon` neu erzeugen, die kleinen Größen in
`icon.ico` und den PNGs sind eigens gezeichnet.

**Mailliste:** `settings.density` setzt nur die Abstände der Mailliste, `settings.groupByDay`
schaltet die Zwischenüberschriften bei Sortierung nach Datum. `showsTable` (`ui/src/lib/columns.ts`) entscheidet nach `settings.listMode` und der
gemessenen Breite (ab 680 Pixel) zwischen Karten und Tabelle. Beide nutzen dieselbe virtuelle
Liste; beim Wechsel werden die gemessenen Blockhöhen verworfen. `settings.columns` hält je Spalte
Kennung, Sichtbarkeit und Breite in ihrer Reihenfolge; `cleanColumns` ergänzt fehlende und
entfernt unbekannte. `gridTemplate` macht daraus die Rasterspalten für Kopf und Zeilen: Betreff
und Textauszug teilen sich den übrigen Platz, die anderen sind fest. `TableHead.svelte` sortiert,
verschiebt und ändert Breiten, `ColumnList.svelte` (Ansicht-Menü und Einstellungen) schaltet und
sortiert die Spalten.

Die Ordnerleiste klappt zur Symbolleiste ein (Knopf, Ziehen unter 130 Pixel oder von selbst unter
1020 Pixel Fensterbreite). Sie zeigt dann je Konto einen Buchstaben und Ordner nur für das gewählte
Konto. `initHiddenFolders` legt Junk, Papierkorb und Wiedervorlage beim ersten Laden unter
„Mehr“. Aufgeklappt stehen sie dort blasser unter der Zeile „Mehr“, die ihren Platz behält. Der
Postausgang ist kein Ordner auf dem Server; `withOutbox` (`folders.ts`) setzt ihn hinter „Gesendete
Elemente“, und `settings.outboxShown` merkt sich, ob er dauerhaft eingeblendet ist. Sonst steht er
unter „Mehr“; ist „Mehr“ zugeklappt und wartet eine Mail oder ist er geöffnet, erscheint er an
seinem Platz bei den anderen Ordnern. Die Reihenfolge je Konto hält `settings.folderOrder` als Liste von
Pfaden. `orderFolders` sortiert damit jede Ebene für sich: Ein Unterordner bleibt unter seinem
Ordner, neue Ordner kommen hinter ihren gewohnten Vorgänger. Gezogen wird unter Geschwistern
(`siblingAt`, `moveFolder`); ein Ablegen im Bereich unter „Mehr“ blendet den Ordner aus, darüber
wieder ein. Schnellaktionen in der Mailliste erscheinen
nur beim Überfahren oder bei Tastaturfokus. Den Gelesen-Status setzt `SeenOnLeave`
(`ui/src/lib/seen.ts`) erst beim Wechsel zu einer anderen Mail, einem anderen Ordner, der
Suche oder einem anderen Filter; ein Umschalten von Hand verwirft die Vormerkung.
Der Zähler neben einem Ordner zeigt Ungelesene oder, wie in Outlook, die Gesamtzahl in
eckigen Klammern (`folderCounts` in den Einstellungen, je Konto und Ordner; Standard aus
`defaultFolderCount`: „Entwürfe“ alle, sonst ungelesene). Die Gesamtzahl ist `Folder.total`
vom Server; `save_draft` und `discard_draft` passen sie in `mail-store` gleich an
(`adjust_total`), damit „[n]“ nicht bis zum nächsten Abgleich veraltet. Seit 0.4 senkt
auch `delete_message` die Gesamtzahl, wenn die Mail im Cache lag, und Löschen und
Verschieben erhöhen sie im Zielordner; der nächste Abgleich setzt wieder die Werte vom
Server. Beim Senden wartet der Editor auf ein laufendes automatisches Speichern, bevor
`send_message` den Entwurf aus „Entwürfe“ entfernt; sonst blieb die gerade gespeicherte
Fassung dort liegen. Alle Fassungen eines Entwurfs sammelt `draft_versions` in `engine.rs`:
`find_draft` sucht die Kopfzeile `X-Briefkarsten-Draft` und liest zusätzlich die Kopfzeilen der
100 neuesten Entwürfe selbst (erkannt an dieser Kopfzeile oder an der Message-ID, die mit der
Entwurfs-ID beginnt), dazu kommt die UID, die `store_draft` für die letzte Fassung gemeldet hat
(`Engine::drafts`, nur bei gleicher UIDVALIDITY). Allein auf die Suche ist kein Verlass:
Outlook.com findet eigene Kopfzeilen nicht, dort blieb jede gespeicherte Fassung liegen. Findet
sich beim Verwerfen gar nichts, meldet die App das. Einen Editor ohne eigenen Text (nur Signatur)
speichert sie nicht; wird ein gespeicherter Entwurf wieder geleert, löscht sie ihn. Ein Klick auf eine
Mail bei offenem Editor schließt den Editor (`compose = null`); dessen `onDestroy` speichert
ungesicherte Änderungen als Entwurf, `onsaved` frischt danach Zähler und Entwürfe-Liste auf.
Das Empfängerfeld (`RecipientInput.svelte`) öffnet seine Vorschlagsliste nicht beim
Fokussieren, sondern erst beim Tippen, Klicken oder mit Pfeil nach unten. Das Minispiel passt die Pixelgröße
seines Canvas per ResizeObserver an angezeigte Breite und devicePixelRatio an,
damit es vergrößert scharf bleibt. Ein Godmode zum Testen (zehnmal G, `tapCounter` in
`minigame.ts`) setzt `State.god`: kein Schaden, kein Gully-Sturz. `State.cheated` merkt sich das für die ganze Runde, sie zählt dann weder für Rekorde noch für Erfolge. Beim Erwischen der Kristall-Echse wird `State.shout` gesetzt, das `drawShout` als dunkles Band mit großer roter Serifenschrift über die ganze Breite zeichnet (`SHOUT_SECS`). Das Spiel hat 20 Stufen (`MAX_LEVEL`), danach folgt das Postamt (`arrive`, Bonus je Herz, Pause über `State.rest`) und eine Endlosrunde: `levelFor` zählt weiter, `spawnTable` enthält dann alle Gegner und Katastrophen, `topSpeed`, `spacing` und `maxThreats` machen jede Stufe schwerer;
ab Stufe 11 schaltet `UNLOCK` je Stufe eine Katastrophe frei, `FEATURED` schickt sie nach der
Einblendung sofort und auf ihrer Stufe häufiger. `spawnTable` gewichtet Gegner nach ihrer
ersten Stufe (`enemyShare`: dort mal 1,5, danach je Stufe mal 0,8, mindestens 0,3) und
nimmt Katastrophen nach drei Stufen heraus; `threats` begrenzt ab Stufe 11 die gleichzeitig
unterwegs befindlichen Gefahren auf `MAX_THREATS`. Briefkästen, Pakete, Paketkästen,
Geschenke und Weihnachtsmann kommen nicht zufällig, sondern nach einem Plan je Stufe
(`levelItems`, `State.plan`), damit der Rekord vergleichbar bleibt; `nextDrops` liefert die
Entfernung zum nächsten Paketkasten oder Weihnachtsmann für die Anzeige. Der Test
`minigame.bot.test.ts` spielt mit einem vorausschauenden Testspieler über alle 20 Stufen und
die Stufen 21 bis 25 der Endlosrunde und prüft an festen Zufallswerten, dass sie ohne Schaden
schaffbar sind. Die Tagestour (`newTour`) leitet den Zufall aus dem Datum ab. Welche Dinge wann
kommen, bestimmt ein zweiter Spielstand ohne Spieler (`State.ghost`), der in festen Schritten
mitläuft; so ändern Spielweise und Bildrate nichts an der Strecke. `minigame.meta.ts` enthält
Bestenliste, Tagesrekord, Erfolge und Mützen (alles nur im localStorage), `minigame.sound.ts` erzeugt
die Klänge per Web Audio ohne Tondateien. Die Tasten fängt `Minigame.svelte` im ganzen Fenster ab,
solange das Spiel offen ist; bei Fensterwechsel hält es an. Unten in der Ordnerleiste zeigt ein Ring
mit kurzem Text den Abgleich (grün aktuell, gelb drehend beim Abgleich, grau offline, rot bei Fehler),
ein Klick zeigt den Stand je Konto. Die Logik steht in `ui/src/lib/syncstatus.ts`: Der Stand
eines Kontos richtet sich nach dem letzten Ergebnis (`mail://online` löscht Fehler und
„offline“), Ordnerfehler stehen nur im Statusfenster, und `noticeFor` sorgt dafür, dass jede
Meldung nur einmal erscheint (offline einmal für alle Konten).

Beim Ziehen von Mails ersetzt ein leeres Bild (`setDragImage`) das Standardbild der Zeile.
Stattdessen folgt dem Zeiger `.drag-ghost` (Position aus `dragover` im Fenster, Capture-Phase):
Es beginnt in Zeilengröße und schrumpft per Übergang auf ein Kärtchen mit Absenderbild,
Absender und Anzahl. Ohne Hardwarebeschleunigung oder mit reduzierter Bewegung springt es sofort.

Schrift ist die mitgelieferte Variable Font Figtree (OFL), wahlweise Inter (OFL) oder die
Systemschrift; Symbole kommen aus dem Linien-Icon-Set Lucide (ISC).

Einheitliche Maße (seit 0.3.6) kommen aus CSS-Variablen in `ui/src/app.css`:
Schriftgrößen `--fs-xs` bis `--fs-xl` (12, 13, 14, 15, 17 und 24 Pixel), Eckenradien
`--r-xs` bis `--r-xl` (3, 8, 10, 12 und 16 Pixel) und `--r-pill`, dazu `--radius` und `--gap` für die Tafeln (20 und 12 Pixel,
im Stil „Klassisch“ 0), Schatten `--shadow-pop` für Menüs und `--shadow-dialog` für Dialoge, Dauern `--dur-fast` (120 ms) und `--dur-slow`
(200 ms). Menüs und Aufklapplisten (`[role=menu]`, `[role=listbox]` ohne Klasse `static`)
blenden mit der Animation `bk-pop` ein, Hover-Zustände gehen weich über. Seit 0.4
sind auch Rot, Blau und Gelb für Hinweise Variablen mit eigenen Werten für Hell und Dunkel
(`--danger`, `--info`, `--warn`, `--error-bg`, `--error-text`), Kalender und Kontakte nutzen
dieselben Tafeln wie die Mailansicht, und ein gemeinsamer `:focus-visible`-Rahmen
zeigt bei Bedienung mit der Tastatur die aktuelle Stelle. Ebenfalls seit 0.4 sehen gewählte
Knöpfe in Knopfgruppen (Lesebereich, Schnellfilter, Kategorien, Kalender-Ansicht, Wichtigkeit,
Menü-Editor, Kontaktauswahl) überall gleich aus (Klasse `.seg`: helle Fläche mit Akzentschrift).
In „Alle Posteingänge“ trägt der Avatar auf Karten einen Punkt in der Kontofarbe. Logos haben ganzzahlige Größen, damit sie bei Windows-Skalierung mittig und
scharf bleiben. Meldet der
Command `gpu_active`, dass die Hardwarebeschleunigung aus ist, setzt `main.ts`
`data-motion="off"` am Wurzelelement; dann sind alle Animationen und Übergänge aus, weil
der Prozessor sonst jedes Zwischenbild zeichnen müsste.

Linkleiste (`ui/src/lib/HtmlView.svelte`, seit 0.3.6): Beim Überfahren eines Links in der
Mail zeigt eine Leiste unten links im Lesebereich die Adresse wie die Statusleiste eines
Browsers. `splitUrl` (`ui/src/lib/linkcheck.ts`) trennt Schema, Rechnername und Rest,
damit der Rechnername hervorgehoben wird; zu lange Adressen kürzt CSS hinten mit „…“. Mit
eingeschalteter Linkprüfung färbt sich die Leiste nach der Einstufung von `checkLink`
(unauffällig, unklar, gefährlich) und nennt die Gründe in einer zweiten Zeile.

Online-Linkprüfung (seit 0.4, Einstellungen › Datenschutz, standardmäßig aus): Ist sie
an, fragt die Linkleiste schon beim Überfahren über `verdict` (`ui/src/lib/safebrowsing.ts`)
nach. Bis die Antwort da ist, zeigt sie ein Ladesymbol und „Wird geprüft …“, danach die
Einstufung mit „Google: keine Meldung“ oder rot mit „Gemeldet“ und der Art der Bedrohung.
Ergebnisse liegen 30 Minuten im Zwischenspeicher der Oberfläche; laufende Abfragen werden
geteilt, damit der Klick nicht noch einmal wartet. Klickt man während der Prüfung, steht in
der Leiste „Wird geprüft, öffnet gleich …“. `followLink` in `App.svelte` wartet auf das
Ergebnis und zeigt bei einer Meldung die Rückfrage mit Googles Pflichtangaben
(„möglicherweise“, Hinweis auf Fehlalarme, Link „Hinweis von Google“). Fehler (kein
Schlüssel, keine Verbindung) werden nicht gespeichert; dann gilt die lokale Prüfung und die
Leiste zeigt „nur lokal geprüft“.

Die Abfrage selbst macht `mail_auth::safebrowsing` (Befehl `check_link_online`): Adresse
nach Googles Regeln normalisieren, bis zu 30 Varianten aus Host-Endungen (Public Suffix
List) und Pfad-Anfängen bilden, SHA-256 berechnen und nur die 4-Byte-Präfixe an
`hashes.search` (v5) schicken, mit `alt=json` (ohne antwortet v5 im Binärformat Protobuf). Fehlermeldungen enthalten die Abfrageadresse nicht, weil darin der Schlüssel steht. Die vollen Hashes der Antwort werden lokal verglichen;
Einträge mit Attributen (CANARY, FRAME_ONLY) und unbekannte Bedrohungsarten zählen nicht.
Je Präfix bleibt die Antwort so lange gespeichert, wie `cacheDuration` vorgibt (höchstens
ein Tag). Der API-Schlüssel liegt unter `safebrowsing:api-key` im Schlüsselbund oder Tresor;
`test_safe_browsing_key` speichert ihn erst nach einer erfolgreichen Probeabfrage.

HTML-Mails im dunklen Modus (`ui/src/lib/darkmail.ts`): Kein CSS-Filter mehr über
der ganzen Mail. Stattdessen liest die App die berechneten Farben jedes Elements im
Mail-iframe und setzt dunkle Entsprechungen als Inline-Stil: Helligkeit im OKLab-Farbraum
umgekehrt, Farbton bleibt. Grundsatz: jede Fläche dunkel, jede Schrift hell. Flächen, die
schon dunkel sind (OKLab-Helligkeit bis 0,44, etwa ein schwarzer Block), bleiben unverändert;
Rahmen auf ursprünglich dunklem Grund ebenso, auf hellem Grund wird ihre Helligkeit
umgekehrt (`darkBorder`). Schon gut lesbare helle oder kräftige Schrift bleibt in ihrer
Farbe (4,5:1, große Schrift 3:1). Als Absicherung bekommt Text dunkle Schrift, falls der
Hintergrund am Ende doch hell ist und helle Schrift darauf unter 4,5:1 bliebe. Weiß und Grau werden dunkel, Pastellflächen ebenfalls, behalten aber verstärkt ihren Farbton und bleiben
etwas heller als Grau. Kräftige Markenfarben (Knöpfe, Balken) behalten Farbton und
Sättigung, werden aber höchstens OKLab-Helligkeit 0,44 hell. Schrift wird immer hell
(mindestens OKLab 0,82, Schwarz wird fast Weiß, farbige behält ihren Farbton) und so weit
aufgehellt, dass der Kontrast zum Hintergrund mindestens 7:1 beträgt. Die Textfarbe wird an
jedem Element gesetzt, weil eine eigene Stilregel (etwa `td { color: #000 }`) sonst die
umgefärbte Farbe des Elternteils verdeckt; `-webkit-text-fill-color` wird mit umgefärbt,
unbekannte Farbschreibweisen gelten als Schwarz. Elemente mit Hintergrundbild bleiben samt
Inhalt unverändert, aber nur, wenn das Bild auch geladen wird (`hasLoadableUrl`: data:
immer, externe Adressen nur nach Freigabe laut Content-Security-Policy) und die Fläche
höchstens 600 Pixel hoch ist; sonst würde ein gesperrtes Muster die ganze Mail hell lassen.
Bilder, Videos, SVG und alles in Elementen mit Hintergrundbild bleiben unverändert, daher
sehen Logos und Fotos echt aus. Einzige Ausnahme: Ein Bild mit `mix-blend-mode` (etwa
`multiply`, wie Shops ihre Produktfotos auf helle Kacheln legen) wird normal gezeichnet und
bekommt die ursprüngliche helle Kachelfarbe als Hintergrund, sonst färbte der dunkle Grund
das ganze Foto dunkel. Sonne/Mond nimmt nur die eigenen Inline-Werte zurück.

Seit 0.3.6 werden Mails nicht umgefärbt, die selbst eine dunkle Darstellung mitbringen
(`supportsDark`: `color-scheme` mit „dark“ oder eine Regel `prefers-color-scheme: dark`;
der iframe bekommt dann `color-scheme: dark`) oder schon dunkel gestaltet sind
(`alreadyDark`). In solchen Mails dunkelt `repairIslands` nur helle Flächen ab, auf denen
Schrift mit weniger als 3:1 Kontrast steht (die eigenen Dunkel-Regeln färben oft nur die
Schrift), und hellt Schrift darin bei Bedarf auf. In jedem Fall macht `pageLayers` den
Seitenhintergrund durchsichtig (html, body und Blöcke über mindestens 95 % der Breite in
derselben Farbe), und das Dokument bekommt `color-scheme: dark`; sonst legt Chromium hinter
ein helles Dokument im dunklen iframe eine weiße Fläche. Eine `<meta name="color-scheme">` mit „dark“ erkennt schon
`mail_core::html::sanitize` (`declares_dark`). `parseColor` liest neben rgb und hsl auch
`oklch()`, `oklab()`, `lab()`, `lch()` und `color()` (srgb, srgb-linear, display-p3). Damit
kein weißes Aufblitzen entsteht, bleibt der iframe unsichtbar, bis die Abdunkelung
gesetzt ist, höchstens 250 ms; danach erscheint die Mail auf jeden Fall.

Avatare mit Logo (`ui/src/lib/Avatar.svelte`, `ui/src/lib/avatar.ts`): Symbole mit
eigenem Grund (eckig oder rund) füllen den Kreis ganz aus. `fillsCircle` zeichnet das Bild
auf ein 32×32-Canvas und prüft 32 Punkte auf einem Kreis mit 44 % der Bildbreite als
Radius; sind mindestens 90 % davon deckend, wird das Bild randlos auf den Kreis
zugeschnitten. Freigestellte Logos stehen bei 62 % der Avatargröße auf einem weißen
Kreis, im hellen wie im dunklen Modus (ab 0.3.6; vorher im dunklen Modus ein dunkler
Kreis). Gemessen wird einmal je Bild (`logoFills`).

## Arbeitsspeicher

Den größten Teil belegt die WebView, nicht der Rust-Teil. Deshalb:

- **Virtuelle Mailliste** (`ui/src/lib/vlist.ts`): Gruppenköpfe und Mails bilden
  eine flache Folge in Blöcken zu 25 Einträgen. Nur Blöcke im sichtbaren Bereich
  plus 600 Pixel Puffer stehen im DOM, die übrigen ersetzen Platzhalter mit
  gemessener oder geschätzter Höhe. Egal wie viele Mails geladen sind, stehen etwa
  25 bis 30 Zeilen im DOM. Schnellaktionen und das Auswahlkästchen werden nur für
  die Zeile unter der Maus oder mit Fokus gerendert. Eingeklappte Gruppen (`closedGroups`, je
  Ordner und Sortierung, bis zum Beenden der App) tragen nur ihre Überschrift bei; Pfeiltasten
  und Bereichsauswahl überspringen sie (`reachable`). Die Pfeiltasten scrollen zu
  Zeilen außerhalb des gerenderten Bereichs (`revealRow`). Beim Scrollen hängt die
  Liste nur die nächsten 200 Mails an, statt alle neu zu laden.
- **Windows (WebView2)**, ebenfalls `memory.rs`: Ohne Hardwarebeschleunigung (bis 0.3.5 unter Windows Standard, seit 0.3.6 nur nach Abschalten)
  startet WebView2 mit `--disable-gpu` (dazu die Vorgabe von wry, `msWebOOUI` usw. aus).
  Die Argumente werden beim ersten Fenster festgelegt, weil WebView2 für alle Fenster
  dieselben verlangt; eine Änderung gilt nach einem Neustart. Ist ein Fenster minimiert,
  setzt `set_low_memory` das Speicherziel der WebView auf „niedrig“
  (`ICoreWebView2_19::SetMemoryUsageTargetLevel`, Crate `webview2-com`), beim
  Wiederherstellen wieder auf „normal“. Tobis Messung unter 0.3.5-RC1 (Fenster offen):
  WebView2 gesamt 179 MB, davon Renderer 70 MB, GPU-Prozess 70 MB, Manager 27 MB.
  Mit 0.3.5-RC2 (ohne Hardwarebeschleunigung, nach dem Öffnen einiger Mails): gesamt
  166 MB, GPU-Prozess 14 MB, Renderer 111 MB. Im Infobereich (Oberfläche entladen, keine
  WebView2-Prozesse mehr) nur noch 20 MB. Eine Messung mit minimiertem Fenster fehlt noch.
- **Hardwarebeschleunigung** (Linux, `src-tauri/src/memory.rs`): Standard ist
  überall an (`DEFAULT_ON`, unter Linux `HardwareAccelerationPolicy::Always`). Ist sie aus,
  schaltet die Oberfläche alle Animationen ab (Command `gpu_active`). Ausgeschaltet (`Never`) legt WebKit für
  Oberfläche und Mails keine eigenen Grafikpuffer an. Unter Wayland blieb das Fenster damit
  aber mit manchen Treibern schwarz (getestet: AMD, KDE). Deshalb setzt `webkit_env` vor dem
  ersten Thread `WEBKIT_DISABLE_DMABUF_RENDERER=1`, wenn die Beschleunigung aus ist und
  niemand selbst eine WebKit-Variable gesetzt hat. Das Bild stimmt dann, das Zeichnen ist
  langsamer. Die Wahl liegt in der Datei `hardware-acceleration` im Datenordner und gilt
  erst nach einem Neustart, weil sich der Renderer nur beim Start festlegen lässt. Dazu das Cache-Modell
  „Dokumentbetrachter“ (kein Seiten-Cache, kleiner Speicher-Cache).
- **Infobereich**: Mit „Im Hintergrund weiterlaufen“ zerstört Schließen das
  Hauptfenster samt WebView, statt es zu verstecken; `RunEvent::ExitRequested`
  ohne Code wird dann abgefangen. Abgleich, IDLE, Benachrichtigungen und Tray laufen
  im Rust-Teil weiter, der Tray zählt neue Mails selbst (`tray::add_unread`). Ein
  Klick auf das Symbol baut das Fenster neu auf (`open_main`).
- **Fensterlage** (`src-tauri/src/winstate.rs`): Das Hauptfenster entsteht unsichtbar;
  `show_restored` setzt Größe, Position und „maximiert“ aus `fenster.json` im Datenordner
  und zeigt es erst dann. Die Position wird nur übernommen, wenn die Titelleiste auf einem
  angeschlossenen Monitor liegt (`on_screen`). Gemerkt wird laufend aus den Ereignissen
  `Moved` und `Resized` (im maximierten Zustand nur der Schalter, damit „Verkleinern“ zur
  normalen Größe zurückführt), geschrieben bei `CloseRequested`, `Destroyed` und
  `RunEvent::Exit`. Unter Wayland gibt es keine Positionen für Programme; dort bleiben
  Größe und „maximiert“.
- **Tray-Symbol**: Linksklick öffnet Briefkarsten, Rechtsklick zeigt das Menü (Öffnen,
  Beenden). Unter Windows über Tauri (`show_menu_on_left_click(false)`). Unter Linux meldet
  das AppIndicator-Symbol von Tauri Klicks nicht einzeln; deshalb meldet sich Briefkarsten
  dort selbst als StatusNotifierItem an (Crate `ksni`, Modul `tray::sni`): `Activate`
  (Linksklick) öffnet das Fenster, das Menü kommt über D-Bus. Gibt es keinen
  StatusNotifierWatcher, bleibt es beim Tauri-Symbol. `ksni` läuft mit der Variante `async-io`, nicht mit
  der Standard-Variante `tokio`: Diese schaltet zbus für alle Nutzer (auch Schlüsselbund und
  Benachrichtigungen) auf eine eigene Tokio-Laufzeit um, und blockierende D-Bus-Aufrufe
  brechen dann auf Tokio-Workern ab. Ein Test in `tray.rs` prüft das. Bei neuer Mail zeichnet
  `with_dot` einen türkisen Punkt mit dunklem Rand auf das Symbol. Am Taskleisten-Symbol steht unter
  Windows die Zahl ungelesener Mails (`notify_avatar::counter`, ab 100 „99+“), unter Linux geht sie
  über das LauncherEntry-Signal an KDE Plasma, Dash to Dock und Plank.
- **Rust-Teil** (Linux mit glibc): höchstens zwei malloc-Arenen (`mallopt`) und alle
  30 Sekunden `malloc_trim`, damit Abgleiche mit tausenden Flag-Zeilen keinen
  Speicher dauerhaft belegen.

Messung mit `tools/speicher` (Xvfb, Dovecot mit 10.500 Testmails, PSS aller Prozesse,
Linux/WebKitGTK 2.52). Unter Windows (WebView2) gibt es bisher nur die Messung aus dem
Task-Manager oben.

| Szenario | 0.3.4-RC1 | 0.3.5-RC1 |
|---|---|---|
| Start, Posteingang offen (nach 60 s) | 676 MB | 280 MB |
| 20 Mails geöffnet | 767 MB | 310 MB |
| Posteingang mit 5000 Mails ganz durchgescrollt | 3.399 MB | 383 MB |
| Fenster in den Infobereich geschlossen | (Oberfläche bleibt geladen) | 136 MB |

## Menüs

- **Kein Hauptmenü und keine Menüleiste:** „Neue Mail“ und daneben ein Menü mit
  „Ordnerleiste einklappen“, „Konto hinzufügen“, „PST-Datei importieren …“, „Einstellungen“,
  „Darstellung“ und „Beenden“ stehen oben in der Ordnerleiste, der Wechsel zu Kalender und
  Kontakten unten, Aktionen für eine Mail im Lesebereich. „Mehr“ (…) dort
  zeigt über `mailItems` alle Befehle des Kontextmenüs, die nicht als Knopf in der Leiste stehen.
  PST-Import liegt auch in Einstellungen › Konten. „Beenden“ fragt nach, wenn Editoren offen sind oder
  Mails im Postausgang liegen.
- **Ansicht, Filter und Spalten** öffnen sich als kleine Fenster am Knopf (`ui/src/lib/Popover.svelte`).
- **Anpassbar** unter Einstellungen › Ansicht (`ui/src/lib/menus.ts`): Symbolleiste im
  Lesebereich, Schnellaktionen der Mailliste, Mehrfachauswahl und Kontextmenü.
  Einträge ein- und ausblenden, mit oder ohne Text. Sortiert wird durch Ziehen oder mit den
  Pfeiltasten; `reorder.ts` teilt sich `MenuEditor.svelte` mit der Spaltenliste.
- **Mail hell/dunkel** (unter „Mehr“ oder als Knopf, nur im dunklen Modus):
  `HtmlView` bekommt `light` und lässt die Abdunkelung weg. Gemerkt werden die
  Mails in `settings.mailLight` (localStorage) über die Message-ID, sonst Konto,
  Ordner und Nummer, höchstens 1000 Einträge (`ui/src/lib/mailtheme.ts`).
- **Volltextsuche:** `mail-store` führt je Konto einen FTS5-Index (nur Wörter, ohne Textkopie) in
  der verschlüsselten Datenbank. Neue Mailtexte kommen beim Speichern hinein, ältere holt
  `index_texts` nach dem Start im Hintergrund nach, ein Trigger entfernt gelöschte. Beim Tippen
  filtert die Oberfläche zuerst selbst und übernimmt nach 200 Millisekunden die Treffer von
  `search_messages` (`withLoaded` in `search.ts`). Gefunden wird nur in Mails, deren Inhalt lokal
  liegt.
- **Suche und Befehle in einem Feld** (`ui/src/lib/SearchBox.svelte`, ab 0.3.6;
  vorher eigene Befehlspalette). Strg+F und Strg+K setzen den Fokus ins Suchfeld über
  der Mailliste. Tippen filtert die Mailliste sofort; die Liste darunter (`searchEntries` in
  `ui/src/lib/palette.ts`) zeigt zuerst „In ‚Ordner‘ suchen“ (Eingabe) und „In allen
  Ordnern suchen“ (Umschalt+Eingabe), darunter passende Befehle, Ordner und
  Verschiebeziele. Enthält die Eingabe Suchoperatoren (`from:`, `-wort`,
  Anführungszeichen), erscheinen keine Befehle. Ohne Text stehen dort alle Befehle.
  Nach einem Befehl wird das Feld geleert (bei laufender Suche bleibt deren Text).
  Der Mailrahmen (iframe) reicht Kürzel mit Strg/Cmd und Esc an die App weiter
  (`ui/src/lib/shortcuts.ts`), sonst gingen sie verloren, sobald die Mail den Fokus
  hat. Doppelte Befehlskennungen werden herausgefiltert. Auch das Minispiel startet
  von dort („Starte Briefkarsten Simulator“).

## Datenfluss

**Antworten im Originalformat:** `quote_source` liest die Rohmail, `mail_core::html::quote` schreibt
ihre Stilregeln in die Elemente (`css-inline`, ohne Netzzugriff), bereinigt sie und bettet
mitgeschickte Bilder ein. `compose.ts` setzt das Ergebnis in `.quote-original`. Sind externe Bilder
nicht erlaubt, trägt ihre Adresse im Editor den Vorsatz `blockiert:` und wird nicht geladen;
`buildDraft` entfernt ihn beim Senden. Mails ohne HTML-Teil werden als Text zitiert.

**Rechtschreibprüfung:** `ui/src/lib/spell.ts` sammelt die Wörter des eigenen Texts (ohne Zitat,
Signatur, Links), fragt unbekannte über `spell_check` beim Crate `spell` ab und unterstreicht sie mit
der CSS Custom Highlight API, der Text der Mail bleibt dabei unverändert. Ein Wort gilt als richtig,
wenn es im deutschen oder im englischen Wörterbuch steht. Eigene Wörter liegen in
`settings.dictionary`. Kann die WebView keine Markierungen zeichnen, prüft sie selbst.

**Geplante Mails:** `schedule_outbox` ändert `send_at` einer wartenden Mail im Postausgang.

1. Senden legt die Mail sofort in den Postausgang (`Engine::queue`) und sendet sie
   im Hintergrund (`deliver_queued`). Alle Wege zum Server (sofort, `send_due`, `flush_outbox`,
   „Jetzt senden“) reservieren den Eintrag vorher mit `claim`, damit ihn nur einer sendet und
   „Rückgängig“ nicht dazwischengerät. `submit` entfernt ihn direkt nach der Übergabe an den
   Postausgangsserver; erst danach legt `file_sent` die Mail in „Gesendete Elemente“ ab
   (0.4). Danach gleicht `sync_sent` nur diesen Ordner ab.
   Seit 0.3.6 trägt jeder Eintrag `send_at` (Spalte im Postausgang, 0 = sofort). Für
   „Senden rückgängig“ setzt `send_message` ihn einige Sekunden in die Zukunft und wartet
   selbst; `undo_send` hält den Eintrag fest (`held`), danach holt die Oberfläche ihn mit
   `get_outbox_message` zurück in den Editor. „Später senden“ setzt einen späteren
   Zeitpunkt; `send_due` prüft alle fünf Sekunden alle Konten und sendet Fälliges, auch
   nach einem Neustart. `flush_outbox` überspringt Einträge, die noch nicht dran sind.
   Meldet IDLE Neues, holt `sync_inbox` die Kopfdaten über die Bedien-Verbindung,
   damit ein laufender Hintergrund-Abgleich nicht bremst; ein Schloss je Ordner
   verhindert doppelte Abgleiche. IDLE wird alle fünf Minuten erneuert.
2. Die Engine in `src-tauri` gleicht jedes Konto ab (IMAP IDLE für den
   Posteingang, sonst alle fünf Minuten und beim Öffnen eines Ordners). Je Konto
   gibt es eine Verbindung für Benutzeraktionen und eine für den Hintergrund. `sync_all`
   gleicht seit 0.4 alle Konten gleichzeitig ab. Ein Folgeabgleich nennt in `fill_ids`
   alle Mails im Offline-Zeitraum (`SINCE` und `SENTSINCE`), `fill_gaps` holt davon, was
   lokal fehlt, außer gerade Verschobenem oder Gelöschtem (`gone`). `apply_sync` meldet, ob
   sich etwas geändert hat; nur dann lädt die Oberfläche ihre Liste neu.
3. Neue Mails landen über `mail-store` im verschlüsselten Cache; die App sendet
   Events (`mail://changed`, `mail://new`, `mail://progress`, `mail://outbox`,
   `mail://sync` für Beginn und Ende eines Abgleichs, `mail://error`, `mail://online`) ans Frontend.
   Seit 0.3.6 trägt `mail://error` die Fehlerart (`kind`: `offline`, `timeout`, `auth`,
   `certificate`, `server`, `maybe_sent`, `other`) und bei Fehlern eines einzelnen Ordners
   dessen Pfad (`folder`). Die Art leitet `engine/status.rs` aus dem Fehlertext ab, dessen
   Wortlaut aus `MailError` und `AuthError` fest ist. `mail://online` kommt nach jeder Antwort
   des Servers im Abgleich (Ordnerliste, ein Ordner, auch über IDLE).
4. Das Frontend liest per Tauri-Command (`list_folders`, `list_messages`,
   `get_message` …) aus dem Cache; Änderungen wie Ordner anlegen oder löschen
   gehen zum Server und werden danach nur lokal nachgetragen. Die Mailliste holt
   je 200 Mails und lädt beim Scrollen die nächsten lokal gespeicherten nach.
   Erst wenn lokal nichts mehr kommt und der Offline-Zeitraum begrenzt ist, holt
   „Ältere Nachrichten vom Server laden“ (`load_older`) Mails außerhalb des
   Zeitraums.
5. Avatare: Rust liefert je Absender die Hauptdomain fürs Logo oder Initialen;
   das Symbol holt der Command `favicon` einmal und hebt es verschlüsselt auf
   (abschaltbar, dann nur Initialen). In Mailliste und Benachrichtigung gibt es ein
   Logo nur, wenn `MessageSummary.verified` wahr ist (siehe „Avatare im Detail“).
6. Phishing-Hinweis: `get_message` liefert Gründe aus `mail_core::phishing`
   (Anzeigename gegen Absender-Domain, oberster Kopf „Authentication-Results“);
   die Mailliste bekommt je Mail `suspicious` (nur Namensprüfung).
7. HTML-Mails werden bereinigt und in einem abgeschotteten Rahmen ohne Skripte
   angezeigt, externe Bilder erst nach Freigabe.
   Absender: `Account.aliases` hält weitere Adressen. `Account::sender` lässt nur eingetragene zu;
   `replySender` (`accounts.ts`) wählt beim Antworten die Adresse, an die die Mail ging.
8. Adressvorschläge im Editor: `frequent_addresses` zählt Absender und
   Gesendet-Empfänger aller Konten, `sent_addresses` liefert den
   Empfänger-Verlauf des gewählten Absenderkontos, zuletzt angeschriebene zuerst: aus
   dessen Gesendet-Ordner und aus der Tabelle `sent_to`, in die `submit` nach jedem
   erfolgreichen Versand die echten Empfänger schreibt. Interne Exchange-Kennungen
   (`IMCEAEX-…`, von Outlook.com in die Kopie geschrieben) filtert `is_exchange_internal`.
   `withSentHistory` in `compose.ts` legt beides zusammen; Adressen aus dem
   Verlauf stehen in `suggestAddresses` vorn und erscheinen auch ohne Eingabe.
9. Anhang-Erinnerung: `ownText` in `compose.ts` nimmt nur den selbst
   geschriebenen Text (ohne Zitat und Signatur), `attachmentWord` sucht darin
   Wörter wie „anbei“ oder „Anhang“. Der Editor zeigt dann einen Hinweis und
   fragt vor dem Senden nach, solange keine Datei angehängt ist.
10. Bilder im Text: Der Editor fügt sie als `data:`-Adresse ein. `mail-smtp`
    (`inline_images`) löst sie beim Bauen der Nachricht heraus und hängt sie als
    `multipart/related` mit `cid:`-Verweisen an; beim Lesen macht
    `mail_core::html` daraus wieder `data:`-Adressen. Emojis und die
    16 Schriftfarben stehen in `ui/src/lib/emoji.ts` und `compose.ts`.
11. Cache je Konto: `cache_info` liefert Dateigröße (`Stores::file_size`) und
    Kennzahlen aus `Store::cache_stats` (Mails, gespeicherte Texte, freier Platz
    über `pragma_freelist_count`). `compact_cache` ruft `VACUUM` auf,
    `clear_cache` löscht Mails und Texte des Kontos, setzt den Abgleichstand der
    Ordner zurück und stößt einen neuen Abgleich an.
12. Wichtigkeit: Der Editor setzt `Draft.importance`, `mail-smtp` schreibt daraus
    `Importance`, `X-Priority` und `Priority`. Beim Abgleich holt IMAP diese Köpfe mit
    den übrigen Kopfdaten, `parse::importance_of` wertet sie aus (`Importance` vor
    `X-Priority` 1–2/4–5 vor `Priority`), `mail-store` speichert sie als Zahl
    (Schema 5, Spalte `importance`). Schon gespeicherte Mails gelten als normal.
13. Beenden (`ui/src/lib/quit.ts`): Jeder Editor meldet sich mit seiner Speicherfunktion
    an; losgelöste Editor-Fenster bekommen das Ereignis `bk://save-drafts` und antworten
    mit `bk://drafts-saved` (höchstens 5 Sekunden Wartezeit). Danach fragt die App, wenn
    Editoren offen waren oder der Postausgang (`list_outbox`) nicht leer ist; mit Mails im
    Postausgang beendet sie sich nach 20 Sekunden von selbst. Wege dorthin: „Beenden“ im
    Menü neben „Neue Mail“, Schließen des Hauptfensters (`onCloseRequested`; läuft die App im
    Hintergrund weiter, werden nur die Entwürfe gesichert) und „Beenden“ im Tray
    (`request_quit`): Läuft die Oberfläche, bekommt sie `app://quit-request`; ohne
    Oberfläche wird sie nur geöffnet, wenn es etwas zu fragen gibt (`take_quit_request`),
    sonst endet die App sofort.
14. Blockierte Absender (`engine/blocked.rs`): Die Liste (Adressen oder `@domain`) liegt
    unter `blocked_senders` in `local.db`. Beim Abgleich läuft `apply_blocked` vor den
    Regeln: Treffer werden als gelesen markiert, in den Junk-Ordner verschoben und lösen
    keine Benachrichtigung aus. `block_sender` verschiebt auch vorhandene Mails aus allen
    Posteingängen.
    Papierkorb und Junk leeren sich nach `Account.trash_days` und `junk_days` (0 = nie): `auto_empty`
    läuft am Ende eines Abgleichs. Die Tabelle `lying` in `mail-store` merkt sich, seit wann eine Mail
    im Ordner liegt; gezählt wird ab dem Einschalten oder dem ersten Sehen. Nur IMAP.
15. Offline-Warteschlange (`engine/offline.rs`): Gelesen, Markieren, „Ordner als gelesen“,
    Verschieben und Löschen wirken zuerst im lokalen Cache. Scheitert danach der
    Server-Befehl, weil keine Verbindung zustande kommt (Fehler „Verbindung
    fehlgeschlagen“ oder bei OAuth das Erneuern des Tokens), merkt `defer` die Aktion
    unter `pending_actions:<Konto>` in `local.db` und meldet Erfolg. `replay_pending`
    sendet sie vor jedem Abgleich (`sync_account`, `sync_inbox`, `sync_folder`) in
    derselben Reihenfolge. Eine Aktion verlässt die Liste erst, wenn der Server sie ausgeführt
    oder abgelehnt hat; ohne Verbindung oder bei abgelehnter Anmeldung bleibt sie liegen.
    Lehnt der Server ein Verschieben oder Löschen ab, setzt `settle_local` die Mail samt Text
    wieder ein, bei nachgeholten Aktionen holt `bring_back` sie vom Server (0.4).
    Seit 0.4 steht neben jeder Aktion die UIDVALIDITY, unter der ihre Nachrichten-ID galt.
    Meldet der Server beim Nachholen eine andere (Ordner neu angelegt oder neu nummeriert),
    wird die Aktion verworfen, weil sie sonst eine fremde Mail träfe. Eine Anzeige der wartenden Aktionen gibt es noch nicht.
17. Fehlende Sonderordner (0.3.6): Neue Postfächer (etwa bei Mittwald) haben oft nur Posteingang
    und Junk; Gesendet, Entwürfe und Papierkorb legt sonst erst das Mailprogramm an.
    `ensure_special_folders` legt beim ersten vollen Abgleich je Programmstart fehlende Ordner
    als „Sent“, „Drafts“ und „Trash“ an (mit dem Präfix des Servers, etwa „INBOX.“, falls
    andere Ordner ihn tragen oder der Server den Namen ohne ablehnt) und liest die Liste neu.
18. Zuverlässiger Sync-Status (0.3.6):
    - Fristen: Ordnerliste, Abgleich eines Ordners, Nachladen von Kopfdaten und Vorladen von
      Texten im Hintergrund haben je 120 Sekunden (`SYNC_TIMEOUT`), Verbindungsaufbau samt
      TLS und Anmeldung 45 Sekunden (`CONNECT_TIMEOUT`). Danach wird die Verbindung verworfen
      und „Zeitüberschreitung“ gemeldet, nie endlos „läuft“. Gelesen, Markieren, Verschieben
      und Löschen haben 45 Sekunden (`QUICK_TIMEOUT`), dann wandern sie in die
      Offline-Warteschlange; Downloads haben keine Frist. Eine abgerissene Verbindung
      wird nach dem zweiten Fehlversuch getrennt, damit der nächste Befehl neu verbindet.
    - Fehlerarten: `mail-imap` meldet abgerissene Verbindungen (IO-Fehler, „connection
      lost“) als Verbindungsfehler statt als Protokollfehler, ebenso einen Abbruch während
      der Anmeldung und `[UNAVAILABLE]`. Scheitert im vollen Abgleich ein Ordner am Netz, an
      der Anmeldung, am Zertifikat oder an der Frist, bricht `sync_account` ab und meldet
      einmal für das Konto; andere Ordnerfehler gehen über `Notify::folder_error`.
    - Abgelehnte Anmeldung: `run_on` merkt das Konto in `signed_out` vor (bei OAuth erst,
      nachdem ein frisches Token ebenfalls abgelehnt wurde). Für solche Konten fragen weder
      Abgleich noch IDLE den Server, bis ein neues Passwort (`update_account`), eine neue
      OAuth-Anmeldung oder „Jetzt erneut versuchen“ (`sync_now`) sie freigibt.
    - Senden: `mail-smtp` baut die Verbindung selbst auf (`AsyncSmtpConnection`), meldet
      sich an und sendet dann. Reißt die Verbindung erst nach der Anmeldung ab oder
      antwortet der Server nicht binnen 180 Sekunden, gibt es `MailError::MaybeSent`. Der
      Postausgang hält den Eintrag dann mit `outbox_stop` an (keine automatischen
      Versuche mehr, „Jetzt senden“ geht weiter) und zeigt „Möglicherweise gesendet“.
    - Wecken (`src-tauri/src/netwatch.rs`): Eine Schleife schläft 15 Sekunden und vergleicht
      die Uhrzeit; ist deutlich mehr vergangen, war der Rechner im Ruhezustand. Dann bekommen
      alle IDLE-Verbindungen ein Wecksignal (`tokio::sync::watch`), bauen sich neu auf, und
      alle Konten werden abgeglichen. Gilt ein Konto als offline, prüft die Schleife alle
      30 Sekunden per TCP-Verbindungsaufbau (ohne Anmeldung), ob sein Server erreichbar ist,
      und gleicht dann sofort ab. Die IDLE-Wartezeit nach Fehlern beginnt bei 5 Sekunden und
      verdoppelt sich bis 5 Minuten, nach Erfolg oder Wecksignal wieder von vorn. Fehler beim
      Abgleich nach einer IDLE-Meldung werden jetzt gemeldet statt verschluckt.
16. Newsletter abbestellen: `mail_core::parse::unsubscribe` liest `List-Unsubscribe` und
    `List-Unsubscribe-Post`. `get_message` liefert das Ergebnis als `unsubscribe`, die
    Oberfläche zeigt dann eine Leiste „Abbestellen“ (nicht bei Phishing-Verdacht). Der
    Command `unsubscribe` nimmt nach Rückfrage zuerst Ein-Klick (HTTPS-POST mit
    `List-Unsubscribe=One-Click`, `mail_auth::web::unsubscribe_one_click`), sonst eine
    Abmelde-Mail über den Postausgang; bleibt nur eine HTTPS-Seite, öffnet die
    Oberfläche sie im Browser. Adressen mit http werden nicht verwendet.
17. Wiedervorlage „Ohne Antwort erinnern“ (`engine/snooze.rs`, `unless_reply`): Vor dem
    Zeitpunkt sucht `has_reply` im Posteingang nach einer Mail, deren `In-Reply-To` oder
    `References` die Message-ID nennt. Gibt es eine, geht die Mail still in ihren Ordner
    zurück; sonst liegt sie zum Zeitpunkt im Posteingang.

## Avatare im Detail

- Domain aus der Absenderadresse, davon nur die registrierbare Hauptdomain laut Public
  Suffix List (`avatar::logo_domain`, Crate `psl`, nur ICANN-Endungen, keine IP-Adressen).
  Eine Subdomain wird nie abgefragt, damit ein Absender nicht über eine eigene Subdomain
  je Empfänger mitlesen kann, wann seine Mail geöffnet wurde; Domains unter Plattformen
  wie `github.io` bekommen gar keinen Abruf. Für Freemailer (gmail.com, web.de, gmx.de,
  outlook.com …) keine Favicons, sondern Initialen, damit nicht jede Gmail-Mail das
  Google-Logo bekommt.
- Logo nur nach DMARC (seit 0.3.6): `mail_core::phishing::sender_verified` prüft den
  obersten Kopf „Authentication-Results“ (vom eigenen Server) auf `dmarc=pass` mit
  passendem `header.from`. IMAP holt diesen Kopf beim Abgleich mit; das Ergebnis steht als
  `verified` in `mail-store` (Schema 6). Ältere Mails ohne Wert prüft `backfill_verified`
  beim Abgleich nach (je Ordner bis zu 300). Ohne Bestätigung zeigen Mailliste und
  Benachrichtigung Initialen.
- Reihenfolge (`favicons.rs`, `candidates`): zuerst Apple-Touch-Symbole der Startseite,
  dann das größte dort angegebene Symbol, dann `/apple-touch-icon.png` und `/favicon.ico`.
  Gelesen werden höchstens 256 KB der Startseite, abgerufen höchstens fünf Bilder.
  Symbole unter 32 Pixeln gelten als keins (dann Initialen).
- Abgerufen wird im Rust-Teil (`src-tauri/src/favicons.rs`), nur über HTTPS ohne Port,
  Zugangsdaten oder IP-Adresse (`fetchable`, auch nach Weiterleitungen), höchstens 200 KB
  je Bild, und nur echte Bilder (PNG, ICO, GIF, JPEG, WebP, SVG anhand der ersten Bytes).
  In der Oberfläche blenden Symbole weich ein. Das Ergebnis
  liegt in der Tabelle `favicons` von `local.db` (SQLCipher): gefundene Symbole
  30 Tage, „keins gefunden“ 7 Tage; offline bleibt das alte Symbol. Die
  Oberfläche bekommt eine data:-URL, je Sitzung ein Aufruf pro Domain.
- Für Adressen ohne Mail (Vorschläge im Empfängerfeld) rechnet die Oberfläche dieselben
  Regeln in `ui/src/lib/avatar.ts` nach (gleiche Freemail-Liste, Farben und Initialen;
  `avatar.test.ts` prüft gegen die Werte des Rust-Crates). Abschaltbar unter
  Einstellungen › Darstellung › Avatare.
- Desktop-Benachrichtigung bei genau einer neuen Mail: `src-tauri/src/notify_avatar.rs`
  zeichnet ein 96×96-PNG, entweder das Favicon (über `favicons::load`, also aus dem
  verschlüsselten Speicher oder einmal frisch geladen) auf weißem Kreis oder die
  Initialen weiß auf der Avatar-Farbe (fette Systemschrift über fontdb, gezeichnet mit
  ab_glyph). SVG-Favicons fallen auf Initialen zurück. Die Datei liegt im Cache-Ordner
  der App (`notification-avatars/`, Name aus einem Hash der Adresse). Linux reicht sie
  als Symbol an den Benachrichtigungsdienst, unter Windows baut die App den Toast selbst
  (tauri-winrt-notification, rund zugeschnitten), weil das Plugin dort kein Bild
  weitergibt. „Nur Initialen“ gilt auch hier.
- Diese Meldung trägt die Knöpfe „Gelesen“, „Archivieren“ und „Löschen“
  (`src-tauri/src/mailnotify.rs`); die Engine führt sie aus, auch ohne Fenster. Ein Klick auf die
  Meldung öffnet Briefkarsten. Linux meldet Klicks über D-Bus, solange die Meldung besteht. Windows
  meldet sie nur, solange sie auf dem Bildschirm steht; im Info-Center bräuchte es eine COM-Klasse.
- BIMI-Logos sind geplant.
- Unter Einstellungen › Darstellung lässt sich „nur Initialen“ wählen (Datenschutz:
  der Abruf verrät, dass man Mails einer Domain hat). Kein Dritt-Dienst wie die
  Google-Favicon-API.

## Sicherheit: Zugangsdaten und Mails

- **Zugangsdaten** (Passwörter, OAuth-Refresh-Tokens) liegen im Schlüsselbund
  des Betriebssystems (Windows-Anmeldeinformationsverwaltung, unter Linux Secret
  Service wie GNOME Keyring/KWallet) oder im Tresor mit Master-Passwort (siehe
  oben). Nie in Konfigurationsdateien. Windows nimmt je Eintrag höchstens 2560 Byte an, manche
  Tokens von Microsoft sind länger. `secrets.rs` verteilt lange Werte deshalb auf mehrere Einträge
  (`set_chunked`, höchstens 1000 UTF-16-Zeichen je Teil); Einträge aus
  0.4.0-neu2 bleiben lesbar.
- **Lokaler Cache** (Mailliste, Mailinhalte, Ordner, Postausgang, Regeln) liegt je
  Konto in einer mit **SQLCipher** komplett verschlüsselten SQLite-Datei
  (AES-256-CBC mit HMAC-SHA512 je Seite), Kontakte und Kalender in `local.db`.
  Jeder 256-Bit-Schlüssel wird zufällig erzeugt und im Schlüsselbund oder Tresor
  abgelegt. Es gibt keine unverschlüsselten Mailkopien auf der Platte;
  `secure_delete` überschreibt gelöschte Daten. Passt der Schlüssel nicht oder ist die Datei
  beschädigt, legt `cache.rs` sie als `….db.defekt` daneben und beginnt neu; andere Fehler
  (gesperrt, nicht lesbar) werden nur gemeldet. Die beiseitegelegte Datei verschwindet mit
  dem Konto. Ein Teilindex über ungelesene Mails (`messages_unread`) beschleunigt die Zähler
  der Ordnerliste. Vor dem ersten Öffnen ruft
  `mail-store` `OPENSSL_init_crypto` mit `OPENSSL_INIT_NO_ATEXIT` auf (seit 0.3.6):
  Sonst räumt sich OpenSSL beim Beenden per atexit auf, während andere Threads noch
  schreiben, und SQLCipher meldet „RAND_bytes() returned 0“ (wahrscheinliche Ursache,
  nicht nachgestellt).
- **Konto-Konfiguration** (`accounts.json`) enthält nur Server, Ports und
  Benutzernamen, keine Geheimnisse. Sie und der Tresor werden mit `mail_auth::write_atomic`
  geschrieben: erst sicher auf die Platte, dann umbenannt.
- **Netzwerk**: nur TLS oder STARTTLS, Klartext-Verbindungen werden abgelehnt. TLS läuft über rustls mit dem Kryptoanbieter ring
  (IMAP, OAuth-Abrufe, SMTP über lettre). rustls markiert ring seit 0.23.48 als veraltet,
  weil er keine Post-Quanten-Schlüsselvereinbarung kann; die Verbindungen selbst sind
  unverändert sicher. Ein Wechsel auf aws-lc-rs ist möglich, braucht aber eine C-Toolchain
  im Windows-Build.
  Zertifikate werden gegen den Zertifikatsspeicher des Systems geprüft.
- **HTML-Mails**: bereinigt, in einem abgeschotteten Rahmen mit eigener
  Content-Security-Policy, externe Inhalte erst nach Freigabe; Links werden beim
  Überfahren auf Täuschungen geprüft (`ui/src/lib/linkcheck.ts`, lokal; auf Wunsch zusätzlich
  Google Safe Browsing mit Hash-Präfixen, `mail_auth::safebrowsing`) und in
  der Linkleiste unten im Lesebereich angezeigt. Eine
  Domain vor der eigentlichen („paypal.com.konto-check.info“) gilt nur als Tarnung, wenn
  sie zu einer bekannten Marke gehört; „news.de.shop.com“ ist eine gewöhnliche Subdomain.
  Domainnamen mit Spam-Wörtern (Casino, Bonus …) geben zwei Punkte, und wirkt die Mail
  selbst verdächtig (Phishing- oder Spam-Hinweis), gibt jeder Link einen Punkt mehr.
  Entwürfe im Editor stehen nicht in diesem Rahmen und werden mit `sanitize_for_editor`
  strenger bereinigt (keine `<style>`-Blöcke, keine Adressen oder Positionen in Stilangaben).
- **Spam-Verdacht** (`mail_core::phishing::spam_reasons`, Punktwertung, Hinweis ab drei
  Punkten): Spam-Wörter in Betreff oder Anzeigename (zwei Punkte, ab zwei verschiedenen
  drei), Anzeigename ohne Bezug zur Adresse (ein Punkt), weder DKIM noch DMARC vom eigenen
  Server bestätigt (ein Punkt). Der Lesebereich zeigt dann einen gelben Hinweis mit
  „In Junk verschieben“; echte Newsletter bleiben in der Regel unter der Schwelle.
- **Phishing-Hinweis**: Gibt sich der Anzeigename als bekannter Absender aus
  (DHL, PayPal, Banken …) oder nennt eine fremde Domain, oder meldet der eigene
  Mailserver im obersten „Authentication-Results“ DMARC fehlgeschlagen (bzw. SPF
  fehlgeschlagen ohne gültige DKIM-Signatur), zeigt der Lesebereich einen roten
  Hinweis, die Liste ein Schild. Für Volksbanken, Raiffeisenbanken und
  Sparkassen (`REGIONAL`) gelten auch regionale .de/.at-Domains mit üblichem
  Kürzel am Anfang („vb…“, „vr…“, „ksk…“). Als echt gelten außerdem Marken-Endungen,
  die nur die Marke selbst vergibt (`BRAND_TLDS`, etwa „teams.mail.microsoft“, „.dhl“),
  und Länderdomains mit genau dem Markennamen bei verbreiteten Endungen („amazon.at“,
  „paypal.ch“; nur Marken ab fünf Buchstaben). Ausnahmen je Absender unter Einstellungen › Datenschutz.
- **Absenderbilder**: nur von der Hauptdomain, nur über HTTPS, in Mailliste und
  Benachrichtigung nur nach bestandener DMARC-Prüfung (siehe „Avatare im Detail“).
- **Blockierte Absender** und **Newsletter abbestellen**: siehe Datenfluss. Abbestellt
  wird nur nach Rückfrage, nie bei Phishing-Verdacht und nie über http.
- **Anhänge speichern**: Ein Systemdialog (`tauri-plugin-dialog`) fragt nach dem
  Ziel; der zuletzt gewählte Ordner gilt für die laufende Sitzung als Vorgabe.
  „Im Ordner zeigen“ öffnet nur den Download-Ordner oder Dateien, die in dieser
  Sitzung über den Dialog gespeichert wurden. Programme, Skripte, Verknüpfungen,
  Installationspakete und Office-Dateien mit Makros werden nie direkt geöffnet, nur
  gespeichert (`RISKY` in `src-tauri/src/lib.rs`, gleiche Liste in `ui/src/lib/attachments.ts`).
- **Updates** werden nur installiert, wenn die Signatur zu `src-tauri/updater.pub` passt.

## Google (Gmail) und Microsoft OAuth2

Beide Anbieter laufen über denselben Ablauf in `mail-auth`: Login im
System-Browser, Authorization-Code mit PKCE, Redirect auf einen Loopback-Port,
danach SASL `XOAUTH2` für IMAP und SMTP.

| | Google (Gmail) | Microsoft |
|---|---|---|
| Endpunkte | `accounts.google.com/o/oauth2/v2/auth`, `oauth2.googleapis.com/token` | `login.microsoftonline.com/common/oauth2/v2.0/…` |
| Scope | `https://mail.google.com/` | siehe unten |
| Server | `imap.gmail.com:993`, `smtp.gmail.com:465` | `outlook.office365.com:993`, SMTP `smtp-mail.outlook.com:587` (privat) bzw. `smtp.office365.com:587` (Firma) |
| Hinweis | Client-ID als „Desktop-App“; die Freigabe durch Google steht noch aus, bis dahin nur für eingetragene Testkonten | Tenant `common` für private und Firmenkonten |

Ohne Google-Freigabe geht Gmail auch per IMAP mit einem App-Passwort.

## Microsoft OAuth2 im Detail

- Öffentliche Client-ID (eigene App-Registrierung in Entra ID, „Mobile & Desktop“).
- Scopes: `https://outlook.office.com/IMAP.AccessAsUser.All`,
  `https://outlook.office.com/SMTP.Send`, `offline_access`, `openid`, `email`.
- Login im System-Browser, Redirect auf `http://localhost:<port>`, PKCE.
- Refresh-Token im Schlüsselbund, Access-Token nur im Speicher.
- IMAP und SMTP authentifizieren dann per SASL `XOAUTH2`.
- Eine eigene App-Registrierung lässt sich unter Einstellungen › Konten eintragen.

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
Übernommene Dateien behalten ihren Apache-2.0-Hinweis und bekommen einen
Änderungsvermerk.

| Baustein aus Velo | Ziel bei uns | Anpassung |
|---|---|---|
| Rust-IMAP-Client inkl. XOAUTH2 (`src-tauri/src/imap/`) | `mail-imap` | native-tls → rustls, Sync-Logik nach Rust statt TypeScript, IDLE ergänzen |
| SMTP-Client (`src-tauri/src/smtp/`) | `mail-smtp` | auf Trait `MailSender` umstellen |
| Lokaler OAuth-PKCE-Server (`oauth.rs`) + Token-Refresh | `mail-auth` | Tenant `common` statt `consumers`, mitgelieferte Client-ID, Tokens im Schlüsselbund statt `velo.key` |
| Server-Autoerkennung (`autoDiscovery.ts`) | `mail-core::autoconfig` (Rust) | nach Rust portieren, um Mozilla-ISPDB/Autodiscover ergänzen |
| IMAP-Special-Use-Mapping (`folderMapper.ts`) | `mail-imap` → `FolderRole` | nach Rust portieren |
| Sichere HTML-Darstellung (DOMPurify + sandboxed iframe, externe Bilder blockieren) | `ui/` Lesebereich | nach Svelte übertragen |

Selbst gebaut wurde, was Velo nicht hat: POP3 (Grundgerüst),
Microsoft-365-Firmenkonten, Favicon-Avatare, Outlook-Ordnerbaum mit
Datumsgruppen, IMAP IDLE und die Synchronisation komplett im Rust-Teil
(läuft weiter, auch wenn das Fenster samt Oberfläche geschlossen ist und nur das Tray-Symbol bleibt).

## Stand

Die ursprünglichen Meilensteine (Grundgerüst, IMAP mit Cache, SMTP und Editor,
OAuth2 für Google und Microsoft, Pakete für Windows und Linux, Darstellung,
Suche, Benachrichtigungen, sichere HTML-Ansicht) sind umgesetzt. POP3 ist erst
ein Grundgerüst.

Was schon da ist und was noch kommt, steht in [ROADMAP.md](ROADMAP.md).
