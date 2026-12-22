//! Lokaler Cache in SQLite, vollständig verschlüsselt mit SQLCipher
//! (AES-256, Seiten-HMAC, PBKDF2 entfällt, weil ein zufälliger 256-Bit-Rohschlüssel
//! verwendet wird). Den Schlüssel erzeugt und verwahrt die App im
//! Schlüsselbund des Betriebssystems; auf der Platte liegt nichts im Klartext,
//! auch nicht Volltextindex, Journal oder Mailinhalte.

use chrono::{DateTime, Utc};
use mail_core::{Address, CalEvent, Contact, Folder, FolderRole, FolderSync, FolderSyncState, FrequentAddress, MessageSummary};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Datenbankfehler: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Cache lässt sich mit diesem Schlüssel nicht öffnen (falscher Schlüssel oder beschädigt)")]
    WrongKey,
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// Länge des Rohschlüssels in Bytes (256 Bit).
pub const KEY_LEN: usize = 32;

const SCHEMA_VERSION: i32 = 6;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS folders (
    account_id   TEXT NOT NULL,
    path         TEXT NOT NULL,
    name         TEXT NOT NULL,
    role         TEXT NOT NULL,
    delimiter    TEXT,
    unread       INTEGER NOT NULL DEFAULT 0,
    total        INTEGER NOT NULL DEFAULT 0,
    uid_validity INTEGER,
    last_uid     INTEGER,
    PRIMARY KEY (account_id, path)
);
CREATE TABLE IF NOT EXISTS messages (
    account_id   TEXT NOT NULL,
    folder       TEXT NOT NULL,
    id           TEXT NOT NULL,
    from_name    TEXT,
    from_email   TEXT NOT NULL,
    subject      TEXT NOT NULL,
    preview      TEXT NOT NULL,
    date         INTEGER NOT NULL,
    seen         INTEGER NOT NULL DEFAULT 0,
    flagged      INTEGER NOT NULL DEFAULT 0,
    attachments  INTEGER NOT NULL DEFAULT 0,
    recipients   TEXT NOT NULL DEFAULT '',
    keywords     TEXT NOT NULL DEFAULT '',
    importance   INTEGER NOT NULL DEFAULT 0,
    verified     INTEGER,
    PRIMARY KEY (account_id, folder, id)
);
CREATE INDEX IF NOT EXISTS messages_by_date ON messages(account_id, folder, date DESC);
CREATE TABLE IF NOT EXISTS bodies (
    account_id   TEXT NOT NULL,
    folder       TEXT NOT NULL,
    id           TEXT NOT NULL,
    raw          BLOB NOT NULL,
    PRIMARY KEY (account_id, folder, id)
);
CREATE TABLE IF NOT EXISTS contacts (
    id           INTEGER PRIMARY KEY,
    name         TEXT NOT NULL DEFAULT '',
    email        TEXT NOT NULL,
    phone        TEXT NOT NULL DEFAULT '',
    note         TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS events (
    id           INTEGER PRIMARY KEY,
    uid          TEXT NOT NULL DEFAULT '',
    title        TEXT NOT NULL,
    start        INTEGER NOT NULL,
    end_at       INTEGER NOT NULL,
    all_day      INTEGER NOT NULL DEFAULT 0,
    location     TEXT NOT NULL DEFAULT '',
    description  TEXT NOT NULL DEFAULT '',
    organizer    TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS events_by_start ON events(start);
"#;

/// Ab Version 3: Adressbuch und Kalender. Nur neue Tabellen, bestehende Daten bleiben unberührt.
const V3: &str = "CREATE TABLE IF NOT EXISTS contacts (
    id INTEGER PRIMARY KEY, name TEXT NOT NULL DEFAULT '', email TEXT NOT NULL,
    phone TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '');
CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY, uid TEXT NOT NULL DEFAULT '', title TEXT NOT NULL,
    start INTEGER NOT NULL, end_at INTEGER NOT NULL, all_day INTEGER NOT NULL DEFAULT 0,
    location TEXT NOT NULL DEFAULT '', description TEXT NOT NULL DEFAULT '', organizer TEXT NOT NULL DEFAULT '');
CREATE INDEX IF NOT EXISTS events_by_start ON events(start);";

/// Postausgang: fertig gebaute Mails, die mangels Verbindung noch nicht gesendet
/// wurden. Liegt wie alles hier in der verschlüsselten Datei. Rein additiv.
const OUTBOX: &str = "CREATE TABLE IF NOT EXISTS outbox (
    id INTEGER PRIMARY KEY, created INTEGER NOT NULL, sender TEXT NOT NULL,
    recipients TEXT NOT NULL, subject TEXT NOT NULL DEFAULT '', raw BLOB NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0, last_error TEXT NOT NULL DEFAULT '');
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);";

/// Tags, die der Server nicht speichern kann (z. B. Outlook.com, POP3): nur lokal.
/// Der Abgleich überschreibt `messages.keywords`, diese Tabelle bleibt davon unberührt.
/// Rein additiv.
const LOCAL_TAGS: &str = "CREATE TABLE IF NOT EXISTS local_tags (
    account_id TEXT NOT NULL, folder TEXT NOT NULL, id TEXT NOT NULL, keyword TEXT NOT NULL,
    PRIMARY KEY (account_id, folder, id, keyword));";

/// Empfänger der hier gesendeten Mails (Empfänger-Verlauf), unabhängig vom Gesendet-Ordner:
/// Dessen Kopie kommt später, und Outlook.com schreibt darin manchmal Adressen um. Rein additiv.
const SENT_TO: &str = "CREATE TABLE IF NOT EXISTS sent_to (
    email TEXT PRIMARY KEY, name TEXT, count INTEGER NOT NULL, last INTEGER NOT NULL);";

/// Website-Symbole (Favicons) der Absender-Domains, damit sie nicht bei jedem
/// Anzeigen neu aus dem Netz kommen. `data` NULL heißt: keins gefunden.
/// Liegt verschlüsselt im lokalen Speicher, verrät also nicht, mit wem man schreibt.
/// Rein additiv.
const FAVICONS: &str = "CREATE TABLE IF NOT EXISTS favicons (
    domain TEXT PRIMARY KEY, fetched INTEGER NOT NULL, mime TEXT NOT NULL DEFAULT '', data BLOB);";

/// Kleiner Index nur über ungelesene Mails: Die Ordnerliste zählt sie nach jeder Änderung für
/// jeden Ordner. Ohne ihn liest SQLite dafür alle Mails des Kontos. Rein additiv.
const UNREAD_INDEX: &str = "CREATE INDEX IF NOT EXISTS messages_unread ON messages(account_id, folder) WHERE seen = 0;";

/// Volltextindex über die gespeicherten Mailtexte (FTS5). `texts` ordnet jeder Mail eine feste
/// Nummer zu: Die `rowid` von `bodies` ändert sich beim Komprimieren (VACUUM). Der Index speichert
/// nur die Wörter, nicht den Text selbst. Verschwindet ein Mailtext, räumt der Auslöser den Index
/// mit auf. Rein additiv.
const FULLTEXT: &str = "CREATE TABLE IF NOT EXISTS texts (
    nr INTEGER PRIMARY KEY, account_id TEXT NOT NULL, folder TEXT NOT NULL, id TEXT NOT NULL,
    UNIQUE (account_id, folder, id));
CREATE VIRTUAL TABLE IF NOT EXISTS words USING fts5(
    body, content='', contentless_delete=1, tokenize='unicode61 remove_diacritics 0');
CREATE TRIGGER IF NOT EXISTS bodies_gone AFTER DELETE ON bodies BEGIN
    DELETE FROM words WHERE rowid = (SELECT nr FROM texts WHERE account_id=old.account_id AND folder=old.folder AND id=old.id);
    DELETE FROM texts WHERE account_id=old.account_id AND folder=old.folder AND id=old.id;
END;";

/// Seit wann eine Mail in Papierkorb oder Junk liegt, für das automatische Leeren. Das Datum der
/// Mail selbst taugt dafür nicht: Eine alte Mail, die gerade gelöscht wurde, wäre sofort weg.
/// `validity` ist die UIDVALIDITY des Ordners; ändert sie sich, zählt alles von vorn. Rein additiv.
const LYING: &str = "CREATE TABLE IF NOT EXISTS lying (
    account_id TEXT NOT NULL, folder TEXT NOT NULL, id TEXT NOT NULL, validity INTEGER NOT NULL, since INTEGER NOT NULL,
    PRIMARY KEY (account_id, folder, id));";

/// Trägt den Text einer Mail in den Volltextindex ein (ersetzt einen früheren Eintrag).
fn index_text(tx: &Connection, account_id: &str, folder: &str, id: &str, raw: &[u8]) -> Result<()> {
    tx.execute("INSERT OR IGNORE INTO texts (account_id, folder, id) VALUES (?1,?2,?3)", params![account_id, folder, id])?;
    let nr: i64 = tx.query_row("SELECT nr FROM texts WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id], |r| r.get(0))?;
    tx.execute("INSERT OR REPLACE INTO words (rowid, body) VALUES (?1, ?2)", params![nr, mail_core::parse::search_text(raw)])?;
    Ok(())
}

/// Zwischengespeichertes Favicon: Abrufzeit (Unix-Sekunden) und Bild (Typ, Bytes) oder keins.
#[derive(Debug, Clone, PartialEq)]
pub struct CachedFavicon {
    pub fetched: i64,
    pub image: Option<(String, Vec<u8>)>,
}

/// Eintrag im Postausgang (ohne Inhalt).
/// Kennzahlen des Mail-Caches eines Kontos.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CacheStats {
    pub messages: u64,
    /// Mails, deren Text (samt Anhängen) lokal liegt.
    pub bodies: u64,
    pub body_bytes: u64,
    /// Freier Platz in der Datei, den „Komprimieren“ zurückgibt.
    pub free_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct OutboxItem {
    pub id: i64,
    pub created: i64,
    pub subject: String,
    pub recipients: Vec<String>,
    pub attempts: u32,
    pub last_error: String,
    /// Frühester Sendezeitpunkt (Unix-Sekunden); 0 = sofort. Für „Senden rückgängig“
    /// (wenige Sekunden) und „Später senden“.
    pub send_at: i64,
}

pub struct Store {
    conn: Connection,
}

fn role_str(r: FolderRole) -> &'static str {
    match r {
        FolderRole::Inbox => "inbox",
        FolderRole::Sent => "sent",
        FolderRole::Drafts => "drafts",
        FolderRole::Trash => "trash",
        FolderRole::Junk => "junk",
        FolderRole::Archive => "archive",
        FolderRole::Other => "other",
    }
}

fn role_from(s: &str) -> FolderRole {
    match s {
        "inbox" => FolderRole::Inbox,
        "sent" => FolderRole::Sent,
        "drafts" => FolderRole::Drafts,
        "trash" => FolderRole::Trash,
        "junk" => FolderRole::Junk,
        "archive" => FolderRole::Archive,
        _ => FolderRole::Other,
    }
}

/// Reihenfolge wie in Outlook: Posteingang, Entwürfe, Gesendet, … , Rest alphabetisch.
fn role_rank(r: FolderRole) -> u8 {
    match r {
        FolderRole::Inbox => 0,
        FolderRole::Drafts => 1,
        FolderRole::Sent => 2,
        FolderRole::Archive => 3,
        FolderRole::Junk => 4,
        FolderRole::Trash => 5,
        FolderRole::Other => 6,
    }
}

fn hex(key: &[u8; KEY_LEN]) -> String {
    key.iter().map(|b| format!("{b:02x}")).collect()
}

const SUMMARY_COLS: &str =
    "account_id, folder, id, from_name, from_email, subject, preview, date, seen, flagged, attachments, recipients, keywords, importance, verified";

/// Wie `SUMMARY_COLS`, aber zum Lesen: Tags vom Server und nur lokal gespeicherte zusammen.
const READ_COLS: &str = "account_id, folder, id, from_name, from_email, subject, preview, date, seen, flagged, attachments, recipients,
    keywords || ' ' || coalesce((SELECT group_concat(t.keyword, ' ') FROM local_tags t
        WHERE t.account_id = messages.account_id AND t.folder = messages.folder AND t.id = messages.id), ''), importance, verified";

/// Empfänger als Text: Einträge durch U+001E getrennt, Name und Adresse durch U+001F.
fn encode_addrs(list: &[Address]) -> String {
    list.iter()
        .map(|a| format!("{}\u{1f}{}", a.name.as_deref().unwrap_or(""), a.email))
        .collect::<Vec<_>>()
        .join("\u{1e}")
}

fn decode_addrs(s: &str) -> Vec<Address> {
    s.split('\u{1e}')
        .filter(|x| !x.is_empty())
        .map(|x| {
            let (name, email) = x.split_once('\u{1f}').unwrap_or(("", x));
            Address { name: (!name.is_empty()).then(|| name.to_string()), email: email.to_string() }
        })
        .collect()
}

fn summary_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<MessageSummary> {
    Ok(MessageSummary {
        account_id: r.get(0)?,
        folder: r.get(1)?,
        id: r.get(2)?,
        from: Address { name: r.get(3)?, email: r.get(4)? },
        subject: r.get(5)?,
        preview: r.get(6)?,
        date: DateTime::<Utc>::from_timestamp(r.get(7)?, 0).unwrap_or_default(),
        seen: r.get(8)?,
        flagged: r.get(9)?,
        has_attachments: r.get(10)?,
        to: decode_addrs(&r.get::<_, String>(11)?),
        keywords: {
            // Server- und lokale Tags zusammen; doppelte (ohne Groß-/Kleinschreibung) nur einmal.
            let mut out: Vec<String> = Vec::new();
            for k in r.get::<_, String>(12)?.split(' ').filter(|k| !k.is_empty()) {
                if !out.iter().any(|o| o.eq_ignore_ascii_case(k)) {
                    out.push(k.to_string());
                }
            }
            out
        },
        importance: mail_core::Importance::from_i64(r.get(13)?),
        verified: r.get(14)?,
    })
}

/// OpenSSL (von SQLCipher für Verschlüsselung und Zufallszahlen genutzt) räumt sich
/// standardmäßig per `atexit` auf, sobald das Programm endet. Laufen dann noch andere
/// Threads, die gerade in eine Datenbank schreiben (etwa ein Abgleich beim Beenden),
/// liefert `RAND_bytes()` 0 und SQLCipher meldet „RAND_bytes() returned 0“ beim
/// Verschlüsseln einer Seite. Mit `OPENSSL_INIT_NO_ATEXIT` bleibt OpenSSL bis zum
/// letzten Thread nutzbar; den Speicher gibt ohnehin das Betriebssystem frei.
fn openssl_no_atexit() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    unsafe extern "C" {
        fn OPENSSL_init_crypto(opts: u64, settings: *const std::ffi::c_void) -> std::ffi::c_int;
    }
    const OPENSSL_INIT_NO_ATEXIT: u64 = 0x0008_0000;
    // SAFETY: Erlaubter Aufruf vor jeder anderen OpenSSL-Nutzung; ohne Einstellungen (NULL).
    ONCE.call_once(|| unsafe {
        OPENSSL_init_crypto(OPENSSL_INIT_NO_ATEXIT, std::ptr::null());
    });
}

/// Pfad als SQLite-URI, damit sich Öffnungsoptionen anhängen lassen.
fn file_uri(path: &Path, options: &str) -> String {
    let mut p = path.to_string_lossy().replace('\\', "/");
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    let safe: String = p.replace('%', "%25").replace('?', "%3f").replace('#', "%23");
    format!("file://{safe}?{options}")
}

/// Öffnet eine fremde Datei nur zum Lesen, ohne sie oder ihr Journal zu verändern. Gibt es ein
/// gefülltes Journal, ist das andere Programm wohl offen: Dann liest SQLite unter den üblichen
/// Sperren mit. Sonst gilt die Datei als unveränderlich, und es entstehen keine Hilfsdateien.
fn open_foreign(path: &Path) -> Result<Connection> {
    use rusqlite::OpenFlags;
    openssl_no_atexit();
    let wal = std::fs::metadata(format!("{}-wal", path.display())).is_ok_and(|m| m.len() > 0);
    let options = if wal { "mode=ro" } else { "mode=ro&immutable=1" };
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(file_uri(path, options), flags)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(conn)
}

/// Kopiert eine verschlüsselte Datei samt Journal nach `dest` (gleicher Schlüssel). Die Quelle
/// wird nur gelesen und darf gerade in Benutzung sein.
pub fn snapshot(source: &Path, key: &[u8; KEY_LEN], dest: &Path) -> Result<()> {
    let from = open_foreign(source)?;
    let mut to = Connection::open(dest)?;
    for c in [&from, &to] {
        c.execute_batch(&format!("PRAGMA key = \"x'{}'\";", hex(key)))?;
    }
    if from.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)).is_err() {
        return Err(StoreError::WrongKey);
    }
    let copy = rusqlite::backup::Backup::new(&from, &mut to)?;
    copy.run_to_completion(2000, std::time::Duration::ZERO, None)?;
    Ok(())
}

/// Einzelner Wert aus der Tabelle `kv` einer fremden Datei, ohne sie zu kopieren.
pub fn foreign_value(source: &Path, key: &[u8; KEY_LEN], name: &str) -> Result<Option<String>> {
    let conn = open_foreign(source)?;
    conn.execute_batch(&format!("PRAGMA key = \"x'{}'\";", hex(key)))?;
    Ok(conn.query_row("SELECT value FROM kv WHERE key=?1", [name], |r| r.get(0)).optional()?)
}

/// Liest einen Wert aus dem `localStorage` einer WebKitGTK-Ansicht (SQLite, Werte in UTF-16).
/// Auch hier wird nur gelesen.
pub fn web_storage_value(path: &Path, key: &str) -> Result<Option<String>> {
    let raw: Option<Vec<u8>> = open_foreign(path)?
        .query_row("SELECT CAST(value AS BLOB) FROM ItemTable WHERE key = ?1", [key], |r| r.get(0))
        .optional()?;
    Ok(raw.map(|b| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())))
}

impl Store {
    /// Öffnet (oder erstellt) den verschlüsselten Cache.
    pub fn open(path: &Path, key: &[u8; KEY_LEN]) -> Result<Self> {
        Self::init(Connection::open(path)?, key)
    }

    /// Nur für Tests: verschlüsselte In-Memory-Datenbank.
    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?, &[7u8; KEY_LEN])
    }

    fn init(conn: Connection, key: &[u8; KEY_LEN]) -> Result<Self> {
        openssl_no_atexit();
        // Rohschlüssel (x'…') statt Passphrase: keine Schlüsselableitung nötig.
        conn.execute_batch(&format!("PRAGMA key = \"x'{}'\";", hex(key)))?;
        // Erster echter Zugriff prüft den Schlüssel.
        // Nur „keine Datenbank“ heißt falscher Schlüssel oder beschädigt. Ist die Datei gesperrt oder
        // die Platte nicht lesbar, bleibt es beim Datenbankfehler, sonst gälte der Inhalt als wertlos.
        if let Err(e) = conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)) {
            return Err(match e.sqlite_error_code() {
                Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt) => StoreError::WrongKey,
                _ => e.into(),
            });
        }
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA secure_delete = ON;",
        )?;
        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 0 {
            conn.execute_batch(SCHEMA)?;
        }
        if version == 1 {
            // Version 2: Empfänger in der Übersicht. Gesendet und Entwürfe werden beim
            // nächsten Abgleich neu geladen, damit auch ältere Mails ihre Empfänger zeigen.
            // Es ist nur der lokale Zwischenspeicher betroffen, auf dem Server ändert sich nichts.
            conn.execute_batch(
                "BEGIN;
                 ALTER TABLE messages ADD COLUMN recipients TEXT NOT NULL DEFAULT '';
                 UPDATE folders SET uid_validity = NULL, last_uid = NULL WHERE role IN ('sent', 'drafts');
                 COMMIT;",
            )?;
        }
        if (1..4).contains(&version) {
            // Version 4: Tags (IMAP-Schlüsselwörter). Rein additiv; der nächste
            // Abgleich liest die Flags ohnehin neu und füllt die Spalte.
            conn.execute_batch("ALTER TABLE messages ADD COLUMN keywords TEXT NOT NULL DEFAULT '';")?;
        }
        if (1..5).contains(&version) {
            // Version 5: Wichtigkeit (hoch/niedrig). Rein additiv; bereits gespeicherte
            // Mails gelten als normal, neue bringen den Wert aus den Kopfzeilen mit.
            conn.execute_batch("ALTER TABLE messages ADD COLUMN importance INTEGER NOT NULL DEFAULT 0;")?;
        }
        if (1..6).contains(&version) {
            // Version 6: DMARC-Ergebnis je Mail (Logos nur bei bestätigtem Absender). Ältere
            // Einträge bleiben „unbekannt“ (NULL) und werden beim Abgleich nachgeholt.
            conn.execute_batch("ALTER TABLE messages ADD COLUMN verified INTEGER;")?;
        }
        if (1..6).contains(&version) {
            // Absenderbilder werden seit Version 6 anders gesucht (große Symbole, nur Hauptdomain).
            // Die alten kleinen Favicons verwerfen; die Tabelle legt FAVICONS gleich neu an.
            conn.execute_batch("DROP TABLE IF EXISTS favicons;")?;
        }
        // Neue Tabellen sind rein additiv; bei jedem Start sicherstellen (idempotent),
        // so fehlt auch nach einem Zwischenstand keine.
        conn.execute_batch(V3)?;
        conn.execute_batch(OUTBOX)?;
        // Sendezeitpunkt im Postausgang (0.3.6), rein additiv.
        let has_send_at = conn.prepare("SELECT send_at FROM outbox LIMIT 0").is_ok();
        if !has_send_at {
            conn.execute_batch("ALTER TABLE outbox ADD COLUMN send_at INTEGER NOT NULL DEFAULT 0;")?;
        }
        conn.execute_batch(LOCAL_TAGS)?;
        conn.execute_batch(SENT_TO)?;
        conn.execute_batch(FAVICONS)?;
        conn.execute_batch(UNREAD_INDEX)?;
        conn.execute_batch(FULLTEXT)?;
        conn.execute_batch(LYING)?;
        if version < SCHEMA_VERSION {
            conn.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))?;
        }
        Ok(Self { conn })
    }

    /// Gibt die SQLCipher-Version zurück; leer, wenn SQLite ohne Verschlüsselung läuft.
    pub fn cipher_version(&self) -> Result<Option<String>> {
        Ok(self.conn.query_row("PRAGMA cipher_version", [], |r| r.get(0)).optional()?)
    }

    // ---------- Ordner ----------

    /// Ersetzt die Ordnerliste eines Kontos; Sync-Stand bekannter Ordner bleibt erhalten.
    pub fn replace_folders(&mut self, account_id: &str, folders: &[Folder]) -> Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut up = tx.prepare(
                "INSERT INTO folders (account_id, path, name, role, delimiter, unread, total)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)
                 ON CONFLICT(account_id, path) DO UPDATE SET name=excluded.name, role=excluded.role,
                   delimiter=excluded.delimiter, unread=excluded.unread, total=excluded.total",
            )?;
            for f in folders {
                up.execute(params![account_id, f.path, f.name, role_str(f.role), f.delimiter, f.unread, f.total])?;
            }
            let keep: Vec<&str> = folders.iter().map(|f| f.path.as_str()).collect();
            let existing: Vec<String> = tx
                .prepare("SELECT path FROM folders WHERE account_id=?1")?
                .query_map([account_id], |r| r.get(0))?
                .collect::<std::result::Result<_, _>>()?;
            for path in existing.iter().filter(|p| !keep.contains(&p.as_str())) {
                tx.execute("DELETE FROM messages WHERE account_id=?1 AND folder=?2", params![account_id, path])?;
                tx.execute("DELETE FROM bodies WHERE account_id=?1 AND folder=?2", params![account_id, path])?;
                tx.execute("DELETE FROM folders WHERE account_id=?1 AND path=?2", params![account_id, path])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Trägt einen gerade auf dem Server angelegten Ordner ein, ohne die ganze Liste neu zu laden.
    pub fn add_folder(&mut self, f: &Folder) -> Result<()> {
        self.conn.execute(
            "INSERT INTO folders (account_id, path, name, role, delimiter, unread, total)
             VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(account_id, path) DO NOTHING",
            params![f.account_id, f.path, f.name, role_str(f.role), f.delimiter, f.unread, f.total],
        )?;
        Ok(())
    }

    /// Entfernt gelöschte Ordner samt ihrer zwischengespeicherten Mails.
    pub fn remove_folders(&mut self, account_id: &str, paths: &[String]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for path in paths {
            tx.execute("DELETE FROM messages WHERE account_id=?1 AND folder=?2", params![account_id, path])?;
            tx.execute("DELETE FROM bodies WHERE account_id=?1 AND folder=?2", params![account_id, path])?;
            tx.execute("DELETE FROM folders WHERE account_id=?1 AND path=?2", params![account_id, path])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn folders(&self, account_id: &str) -> Result<Vec<Folder>> {
        let mut stmt = self.conn.prepare(
            "SELECT f.account_id, f.path, f.name, f.role, f.delimiter, f.total,
                    (SELECT count(*) FROM messages m WHERE m.account_id=f.account_id AND m.folder=f.path AND m.seen=0),
                    f.unread, f.uid_validity
             FROM folders f WHERE f.account_id=?1",
        )?;
        let mut out: Vec<Folder> = stmt
            .query_map([account_id], |r| {
                let synced: Option<i64> = r.get(8)?;
                Ok(Folder {
                    account_id: r.get(0)?,
                    path: r.get(1)?,
                    name: r.get(2)?,
                    role: role_from(&r.get::<_, String>(3)?),
                    delimiter: r.get(4)?,
                    total: r.get(5)?,
                    // Abgeglichene Ordner zählen lokal (sofort aktuell nach „gelesen“),
                    // sonst gilt die Zahl vom Server.
                    unread: if synced.is_some() { r.get(6)? } else { r.get(7)? },
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        out.sort_by(|a, b| role_rank(a.role).cmp(&role_rank(b.role)).then_with(|| a.path.to_lowercase().cmp(&b.path.to_lowercase())));
        Ok(out)
    }

    pub fn sync_state(&self, account_id: &str, folder: &str) -> Result<Option<FolderSyncState>> {
        Ok(self
            .conn
            .query_row(
                "SELECT uid_validity, last_uid FROM folders WHERE account_id=?1 AND path=?2 AND uid_validity IS NOT NULL",
                params![account_id, folder],
                |r| Ok(FolderSyncState { uid_validity: r.get(0)?, last_uid: r.get(1)? }),
            )
            .optional()?)
    }

    /// Übernimmt das Ergebnis eines Ordnerabgleichs in einer Transaktion.
    /// Gibt zurück, ob sich an den angezeigten Mails etwas geändert hat.
    pub fn apply_sync(&mut self, account_id: &str, folder: &str, sync: &FolderSync) -> Result<bool> {
        let mut changed = sync.reset || !sync.new_messages.is_empty();
        let tx = self.conn.transaction()?;
        {
            if sync.reset {
                tx.execute("DELETE FROM messages WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
                tx.execute("DELETE FROM bodies WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
            } else {
                // Lokal bekannte Nachrichten, die nicht mehr auf dem Server liegen, entfernen.
                tx.execute_batch("CREATE TEMP TABLE IF NOT EXISTS present(id TEXT PRIMARY KEY); DELETE FROM present;")?;
                let mut ins = tx.prepare("INSERT OR IGNORE INTO present VALUES (?1)")?;
                for id in &sync.present_ids {
                    ins.execute([id])?;
                }
                drop(ins);
                tx.execute(
                    "DELETE FROM bodies WHERE account_id=?1 AND folder=?2 AND id NOT IN (SELECT id FROM present)",
                    params![account_id, folder],
                )?;
                changed |= tx.execute(
                    "DELETE FROM messages WHERE account_id=?1 AND folder=?2 AND id NOT IN (SELECT id FROM present)",
                    params![account_id, folder],
                )? > 0;
                // Nur zählen, was sich wirklich geändert hat: Der Server meldet bei jedem Abgleich die
                // Flags aller Mails, die Oberfläche soll ihre Liste deshalb aber nicht neu laden.
                let mut upd = tx.prepare(
                    "UPDATE messages SET seen=?4, flagged=?5, keywords=?6 WHERE account_id=?1 AND folder=?2 AND id=?3
                     AND (seen<>?4 OR flagged<>?5 OR keywords<>?6)",
                )?;
                for u in &sync.flag_updates {
                    changed |= upd.execute(params![account_id, folder, u.id, u.seen, u.flagged, u.keywords.join(" ")])? > 0;
                }
            }
            let mut ins = tx.prepare(
                &format!("INSERT INTO messages ({SUMMARY_COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
                 ON CONFLICT(account_id, folder, id) DO UPDATE SET seen=excluded.seen, flagged=excluded.flagged, keywords=excluded.keywords,
                 verified=coalesce(excluded.verified, verified)"),
            )?;
            for m in &sync.new_messages {
                ins.execute(params![
                    account_id, folder, m.id, m.from.name, m.from.email, m.subject, m.preview,
                    m.date.timestamp(), m.seen, m.flagged, m.has_attachments, encode_addrs(&m.to), m.keywords.join(" "), m.importance.as_i64(), m.verified
                ])?;
            }
            if let Some(st) = sync.state {
                tx.execute(
                    "UPDATE folders SET uid_validity=?3, last_uid=?4 WHERE account_id=?1 AND path=?2",
                    params![account_id, folder, st.uid_validity, st.last_uid],
                )?;
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    // ---------- Adressbuch ----------

    pub fn contacts(&self) -> Result<Vec<Contact>> {
        let mut st = self.conn.prepare("SELECT id, name, email, phone, note FROM contacts ORDER BY lower(CASE name WHEN '' THEN email ELSE name END)")?;
        let rows = st.query_map([], |r| {
            Ok(Contact { id: r.get(0)?, name: r.get(1)?, email: r.get(2)?, phone: r.get(3)?, note: r.get(4)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Legt an (id 0) oder ändert; gibt die ID zurück.
    pub fn save_contact(&mut self, c: &Contact) -> Result<i64> {
        if c.id == 0 {
            self.conn.execute(
                "INSERT INTO contacts (name, email, phone, note) VALUES (?1, ?2, ?3, ?4)",
                params![c.name, c.email, c.phone, c.note],
            )?;
            Ok(self.conn.last_insert_rowid())
        } else {
            self.conn.execute(
                "UPDATE contacts SET name=?2, email=?3, phone=?4, note=?5 WHERE id=?1",
                params![c.id, c.name, c.email, c.phone, c.note],
            )?;
            Ok(c.id)
        }
    }

    pub fn delete_contact(&mut self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM contacts WHERE id=?1", [id])?;
        Ok(())
    }

    /// Häufigste Adressen: Absender aller Mails und Empfänger aus Gesendet,
    /// ohne die eigenen Adressen in `own`.
    pub fn frequent_addresses(&self, own: &[String], limit: usize) -> Result<Vec<FrequentAddress>> {
        let mut counts: std::collections::HashMap<String, (Option<String>, u32)> = Default::default();
        let mut add = |name: Option<String>, email: &str| {
            let key = email.trim().to_lowercase();
            if key.is_empty() || !key.contains('@') || mail_core::is_exchange_internal(&key) || own.iter().any(|o| o.eq_ignore_ascii_case(&key)) {
                return;
            }
            let e = counts.entry(key).or_insert((None, 0));
            e.1 += 1;
            if e.0.is_none() {
                e.0 = name.filter(|n| !n.trim().is_empty());
            }
        };
        // Absender aus Junk zählen nicht: Spam soll nicht in Vorschlägen und Kontakten landen.
        let mut st = self.conn.prepare(
            "SELECT m.from_name, m.from_email FROM messages m
             LEFT JOIN folders f ON f.account_id = m.account_id AND f.path = m.folder
             WHERE f.role IS NULL OR f.role <> 'junk'",
        )?;
        for row in st.query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)))? {
            let (n, e) = row?;
            add(n, &e);
        }
        let mut st = self.conn.prepare(
            "SELECT m.recipients FROM messages m JOIN folders f ON f.account_id = m.account_id AND f.path = m.folder
             WHERE f.role = 'sent'",
        )?;
        for row in st.query_map([], |r| r.get::<_, String>(0))? {
            for a in decode_addrs(&row?) {
                // Empfänger zählen mehr: an sie hat man selbst geschrieben.
                for _ in 0..3 {
                    add(a.name.clone(), &a.email);
                }
            }
        }
        let mut out: Vec<FrequentAddress> =
            counts.into_iter().map(|(email, (name, count))| FrequentAddress { name, email, count, last: 0 }).collect();
        out.sort_by(|a, b| b.count.cmp(&a.count).then(a.email.cmp(&b.email)));
        out.truncate(limit);
        Ok(out)
    }

    /// Merkt sich die Empfänger einer gerade gesendeten Mail (für `sent_addresses`).
    pub fn remember_recipients(&mut self, to: &[Address], at: i64) -> Result<()> {
        let tx = self.conn.transaction()?;
        for a in to {
            tx.execute(
                "INSERT INTO sent_to (email, name, count, last) VALUES (?1, ?2, 1, ?3)
                 ON CONFLICT(email) DO UPDATE SET name = COALESCE(excluded.name, name), count = count + 1, last = MAX(last, excluded.last)",
                params![a.email.trim().to_lowercase(), a.name.as_deref().filter(|n| !n.trim().is_empty()), at],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Empfänger-Verlauf eines Kontos: alle Adressen aus seinem Gesendet-Ordner und die der hier
    /// gesendeten Mails, zuletzt angeschriebene zuerst. Interne Exchange-Kennungen fallen weg;
    /// eigene Adressen bleiben, wer sich selbst schreibt, will sie auch wiederfinden.
    pub fn sent_addresses(&self, account_id: &str, limit: usize) -> Result<Vec<FrequentAddress>> {
        let mut found: std::collections::HashMap<String, FrequentAddress> = Default::default();
        let mut st = self.conn.prepare(
            "SELECT m.recipients, m.date FROM messages m JOIN folders f ON f.account_id = m.account_id AND f.path = m.folder
             WHERE f.role = 'sent' AND m.account_id = ?1 ORDER BY m.date DESC",
        )?;
        for row in st.query_map([account_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (list, date) = row?;
            for a in decode_addrs(&list) {
                let email = a.email.trim();
                if !email.contains('@') || mail_core::is_exchange_internal(email) {
                    continue;
                }
                let e = found.entry(email.to_lowercase()).or_insert(FrequentAddress { name: None, email: email.into(), count: 0, last: date });
                e.count += 1;
                if e.name.is_none() {
                    e.name = a.name.filter(|n| !n.trim().is_empty());
                }
            }
        }
        // Dieselben Mails liegen meist auch im Gesendet-Ordner: nicht doppelt zählen.
        let mut st = self.conn.prepare("SELECT email, name, count, last FROM sent_to")?;
        let rows = st.query_map([], |r| Ok(FrequentAddress { email: r.get(0)?, name: r.get(1)?, count: r.get(2)?, last: r.get(3)? }))?;
        for row in rows {
            let r = row?;
            let e = found.entry(r.email.clone()).or_insert_with(|| r.clone());
            e.count = e.count.max(r.count);
            e.last = e.last.max(r.last);
            if e.name.is_none() {
                e.name = r.name;
            }
        }
        let mut out: Vec<FrequentAddress> = found.into_values().collect();
        out.sort_by(|a, b| b.last.cmp(&a.last).then(b.count.cmp(&a.count)).then(a.email.cmp(&b.email)));
        out.truncate(limit);
        Ok(out)
    }

    // ---------- Kalender ----------

    /// Termine, die den Zeitraum [from, to) berühren, nach Beginn sortiert.
    pub fn events(&self, from: i64, to: i64) -> Result<Vec<CalEvent>> {
        let mut st = self.conn.prepare(
            "SELECT id, uid, title, start, end_at, all_day, location, description, organizer FROM events
             WHERE start < ?2 AND end_at > ?1 ORDER BY start, id",
        )?;
        let rows = st.query_map(params![from, to], |r| {
            Ok(CalEvent {
                id: r.get(0)?, uid: r.get(1)?, title: r.get(2)?, start: r.get(3)?, end: r.get(4)?,
                all_day: r.get(5)?, location: r.get(6)?, description: r.get(7)?, organizer: r.get(8)?,
                recurring: false, cancelled: false,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// ID eines Termins mit dieser UID (aus einer Einladung), falls schon übernommen.
    pub fn event_by_uid(&self, uid: &str) -> Result<Option<i64>> {
        if uid.is_empty() {
            return Ok(None);
        }
        Ok(self.conn.query_row("SELECT id FROM events WHERE uid=?1", [uid], |r| r.get(0)).optional()?)
    }

    /// Legt an (id 0, bei bekannter UID wird der vorhandene Termin aktualisiert) oder ändert.
    pub fn save_event(&mut self, e: &CalEvent) -> Result<i64> {
        let id = if e.id == 0 { self.event_by_uid(&e.uid)?.unwrap_or(0) } else { e.id };
        if id == 0 {
            self.conn.execute(
                "INSERT INTO events (uid, title, start, end_at, all_day, location, description, organizer)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![e.uid, e.title, e.start, e.end, e.all_day, e.location, e.description, e.organizer],
            )?;
            Ok(self.conn.last_insert_rowid())
        } else {
            self.conn.execute(
                "UPDATE events SET uid=?2, title=?3, start=?4, end_at=?5, all_day=?6, location=?7, description=?8, organizer=?9 WHERE id=?1",
                params![id, e.uid, e.title, e.start, e.end, e.all_day, e.location, e.description, e.organizer],
            )?;
            Ok(id)
        }
    }

    pub fn delete_event(&mut self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM events WHERE id=?1", [id])?;
        Ok(())
    }

    // ---------- Nachrichten ----------

    pub fn upsert(&mut self, items: &[MessageSummary]) -> Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                &format!("INSERT INTO messages ({SUMMARY_COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
                 ON CONFLICT(account_id, folder, id) DO UPDATE SET seen=excluded.seen, flagged=excluded.flagged, keywords=excluded.keywords,
                 verified=coalesce(excluded.verified, verified)"),
            )?;
            for m in items {
                stmt.execute(params![
                    m.account_id, m.folder, m.id, m.from.name, m.from.email, m.subject, m.preview,
                    m.date.timestamp(), m.seen, m.flagged, m.has_attachments, encode_addrs(&m.to), m.keywords.join(" "), m.importance.as_i64(), m.verified
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Mails ohne DMARC-Ergebnis (aus älteren Versionen), neueste zuerst.
    pub fn unverified(&self, account_id: &str, folder: &str, limit: u32) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM messages WHERE account_id=?1 AND folder=?2 AND verified IS NULL ORDER BY date DESC LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![account_id, folder, limit], |r| r.get(0))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// DMARC-Ergebnisse nachtragen (andere Felder bleiben, wie sie sind).
    pub fn set_verified(&mut self, account_id: &str, folder: &str, items: &[(String, bool)]) -> Result<()> {
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE messages SET verified=?4 WHERE account_id=?1 AND folder=?2 AND id=?3")?;
            for (id, ok) in items {
                stmt.execute(params![account_id, folder, id, ok])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list(&self, account_id: &str, folder: &str, limit: u32, offset: u32) -> Result<Vec<MessageSummary>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {READ_COLS} FROM messages WHERE account_id=?1 AND folder=?2 ORDER BY date DESC LIMIT ?3 OFFSET ?4"
        ))?;
        let rows = stmt.query_map(params![account_id, folder, limit, offset], summary_row)?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Sucht in allen zwischengespeicherten Nachrichten eines Kontos: Betreff, Absender, Empfänger,
    /// Vorschau und der ganze Text der gespeicherten Mails. Jedes Wort muss vorkommen; Groß- und
    /// Kleinschreibung zählen nicht (auch bei Umlauten). Im Mailtext zählen Wortanfänge.
    /// Versteht Operatoren wie `from:`, `subject:`, `has:attachment`, `is:unread`
    /// (siehe `mail_core::query`). `folder` beschränkt die Suche auf einen Ordner.
    pub fn search(&self, account_id: &str, folder: Option<&str>, query: &str, limit: u32) -> Result<Vec<MessageSummary>> {
        let q = mail_core::query::Query::parse(query);
        if q.is_empty() {
            return Ok(Vec::new());
        }
        // Je Wort die Mails, in deren Text es vorkommt.
        let mut in_text = std::collections::HashMap::new();
        for w in q.words.iter().chain(&q.not_words) {
            if !in_text.contains_key(w.as_str()) {
                in_text.insert(w.as_str(), self.text_hits(account_id, w)?);
            }
        }
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {READ_COLS} FROM messages WHERE account_id=?1 AND (?2 IS NULL OR folder=?2) ORDER BY date DESC"
        ))?;
        let rows = stmt.query_map(params![account_id, folder], summary_row)?;
        let mut out = Vec::new();
        for row in rows {
            let m = row?;
            let key = (m.folder.clone(), m.id.clone());
            if q.matches_with(&m, |w| in_text.get(w).is_some_and(|hits| hits.contains(&key))) {
                out.push(m);
                if out.len() as u32 >= limit {
                    break;
                }
            }
        }
        Ok(out)
    }

    /// Ordner und IDs der Mails, deren Text ein Wort mit diesem Anfang (oder die Wortfolge) enthält.
    fn text_hits(&self, account_id: &str, word: &str) -> Result<std::collections::HashSet<(String, String)>> {
        // Als Zeichenkette in Anführungszeichen hat nichts darin eine Sonderbedeutung.
        if !word.chars().any(char::is_alphanumeric) {
            return Ok(Default::default());
        }
        let expr = format!("\"{}\"*", word.replace('"', " ").replace('\0', " "));
        let mut stmt = self.conn.prepare(
            "SELECT t.folder, t.id FROM words w JOIN texts t ON t.nr = w.rowid WHERE words MATCH ?1 AND t.account_id=?2",
        )?;
        let rows = stmt.query_map(params![expr, account_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Nimmt bis zu `limit` gespeicherte Mailtexte in den Volltextindex auf, die noch fehlen (aus
    /// der Zeit vor dem Index). Gibt zurück, wie viele es waren; 0 heißt fertig.
    pub fn index_missing(&mut self, limit: u32) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let rows: Vec<(String, String, String, Vec<u8>)> = tx
            .prepare(
                "SELECT account_id, folder, id, raw FROM bodies b
                 WHERE NOT EXISTS (SELECT 1 FROM texts t WHERE t.account_id=b.account_id AND t.folder=b.folder AND t.id=b.id) LIMIT ?1",
            )?
            .query_map([limit], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<_, _>>()?;
        for (account, folder, id, raw) in &rows {
            index_text(&tx, account, folder, id, raw)?;
        }
        tx.commit()?;
        Ok(rows.len())
    }

    pub fn summary(&self, account_id: &str, folder: &str, id: &str) -> Result<Option<MessageSummary>> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {READ_COLS} FROM messages WHERE account_id=?1 AND folder=?2 AND id=?3"),
                params![account_id, folder, id],
                summary_row,
            )
            .optional()?)
    }

    pub fn set_seen(&mut self, account_id: &str, folder: &str, id: &str, seen: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET seen=?4 WHERE account_id=?1 AND folder=?2 AND id=?3",
            params![account_id, folder, id, seen],
        )?;
        Ok(())
    }

    pub fn set_flagged(&mut self, account_id: &str, folder: &str, id: &str, flagged: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET flagged=?4 WHERE account_id=?1 AND folder=?2 AND id=?3",
            params![account_id, folder, id, flagged],
        )?;
        Ok(())
    }

    /// Setzt oder entfernt ein Schlüsselwort (Tag) im Zwischenspeicher.
    pub fn set_keyword(&mut self, account_id: &str, folder: &str, id: &str, keyword: &str, on: bool) -> Result<()> {
        let tx = self.conn.transaction()?;
        let cur: Option<String> = tx
            .query_row("SELECT keywords FROM messages WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id], |r| r.get(0))
            .optional()?;
        if let Some(cur) = cur {
            let mut list: Vec<&str> = cur.split(' ').filter(|k| !k.is_empty() && !k.eq_ignore_ascii_case(keyword)).collect();
            if on {
                list.push(keyword);
            }
            list.sort_unstable();
            tx.execute("UPDATE messages SET keywords=?4 WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id, list.join(" ")])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Setzt oder entfernt einen nur lokal gespeicherten Tag.
    pub fn set_local_tag(&mut self, account_id: &str, folder: &str, id: &str, keyword: &str, on: bool) -> Result<()> {
        if on {
            self.conn.execute(
                "INSERT OR IGNORE INTO local_tags (account_id, folder, id, keyword) VALUES (?1, ?2, ?3, ?4)",
                params![account_id, folder, id, keyword],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM local_tags WHERE account_id=?1 AND folder=?2 AND id=?3 AND lower(keyword)=lower(?4)",
                params![account_id, folder, id, keyword],
            )?;
        }
        Ok(())
    }

    /// Alle Nachrichten eines Ordners als gelesen markieren.
    pub fn set_folder_seen(&mut self, account_id: &str, folder: &str) -> Result<()> {
        self.conn.execute("UPDATE messages SET seen=1 WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
        Ok(())
    }

    /// Alle Nachrichten eines Ordners samt Inhalt aus dem Cache entfernen.
    pub fn clear_folder(&mut self, account_id: &str, folder: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM bodies WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
        tx.execute("DELETE FROM messages WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
        tx.commit()?;
        Ok(())
    }

    /// Mails, die seit mindestens `days` Tagen in diesem Ordner liegen. Merkt sich dabei neu
    /// hinzugekommene mit dem Zeitpunkt `now`; beim ersten Aufruf ist deshalb nie etwas fällig.
    pub fn lying_since(&mut self, account_id: &str, folder: &str, days: u32, now: i64) -> Result<Vec<String>> {
        let Some(validity) = self.sync_state(account_id, folder)?.map(|s| s.uid_validity) else { return Ok(Vec::new()) };
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM lying WHERE account_id=?1 AND folder=?2 AND validity<>?3", params![account_id, folder, validity])?;
        tx.execute(
            "INSERT OR IGNORE INTO lying (account_id, folder, id, validity, since) SELECT account_id, folder, id, ?3, ?4 FROM messages WHERE account_id=?1 AND folder=?2",
            params![account_id, folder, validity, now],
        )?;
        let due = tx
            .prepare("SELECT id FROM lying WHERE account_id=?1 AND folder=?2 AND since<=?3")?
            .query_map(params![account_id, folder, now - i64::from(days) * 86_400], |r| r.get(0))?
            .collect::<std::result::Result<_, _>>()?;
        tx.commit()?;
        Ok(due)
    }

    /// Gemerkte Liegezeiten vergessen: die von `ids` oder (`None`) des ganzen Ordners.
    pub fn forget_lying(&mut self, account_id: &str, folder: &str, ids: Option<&[String]>) -> Result<()> {
        let Some(ids) = ids else {
            self.conn.execute("DELETE FROM lying WHERE account_id=?1 AND folder=?2", params![account_id, folder])?;
            return Ok(());
        };
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("DELETE FROM lying WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Gesamtzahl eines Ordners sofort anpassen (Entwurf gespeichert oder verworfen), damit
    /// der Zähler „[n]“ nicht bis zum nächsten Abgleich mit dem Server veraltet ist.
    pub fn adjust_total(&mut self, account_id: &str, folder: &str, delta: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE folders SET total = max(0, total + ?3) WHERE account_id=?1 AND path=?2",
            params![account_id, folder, delta],
        )?;
        Ok(())
    }

    /// Entfernt eine Nachricht samt Inhalt aus dem Cache (gelöscht, verschoben oder verworfen).
    /// Lag sie im Cache, sinkt die Gesamtzahl des Ordners gleich mit; sonst stünde der
    /// Zähler „[n]“ bis zum nächsten Abgleich mit dem Server auf dem alten Wert.
    /// Gibt zurück, ob die Nachricht im Cache lag.
    pub fn delete_message(&mut self, account_id: &str, folder: &str, id: &str) -> Result<bool> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM bodies WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id])?;
        let removed = tx.execute("DELETE FROM messages WHERE account_id=?1 AND folder=?2 AND id=?3", params![account_id, folder, id])? > 0;
        if removed {
            tx.execute(
                "UPDATE folders SET total = max(0, total - 1) WHERE account_id=?1 AND path=?2",
                params![account_id, folder],
            )?;
        }
        tx.commit()?;
        Ok(removed)
    }

    /// Datum der ältesten lokal gespeicherten Nachricht und alle lokalen IDs eines Ordners
    /// (für „ältere Nachrichten laden“).
    pub fn oldest_and_ids(&self, account_id: &str, folder: &str) -> Result<(Option<DateTime<Utc>>, std::collections::HashSet<String>)> {
        let mut stmt = self.conn.prepare("SELECT id, date FROM messages WHERE account_id=?1 AND folder=?2")?;
        let mut ids = std::collections::HashSet::new();
        let mut oldest: Option<i64> = None;
        for row in stmt.query_map(params![account_id, folder], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (id, date) = row?;
            oldest = Some(oldest.map_or(date, |o| o.min(date)));
            ids.insert(id);
        }
        Ok((oldest.and_then(|t| DateTime::<Utc>::from_timestamp(t, 0)), ids))
    }

    /// Entfernt lokal gespeicherte Nachrichten eines Kontos, die älter als `before` sind
    /// (Zeitraum für die Offline-Ablage). Auf dem Server bleiben sie liegen.
    pub fn prune_before(&mut self, account_id: &str, before: i64) -> Result<usize> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM bodies WHERE rowid IN (SELECT b.rowid FROM bodies b JOIN messages m
               ON m.account_id=b.account_id AND m.folder=b.folder AND m.id=b.id WHERE m.account_id=?1 AND m.date < ?2)",
            params![account_id, before],
        )?;
        let n = tx.execute("DELETE FROM messages WHERE account_id=?1 AND date < ?2", params![account_id, before])?;
        tx.commit()?;
        Ok(n)
    }

    /// Alle Ordner eines Kontos beim nächsten Abgleich neu laden (z. B. nach Änderung des Offline-Zeitraums).
    pub fn reset_sync(&mut self, account_id: &str) -> Result<()> {
        self.conn.execute("UPDATE folders SET uid_validity=NULL, last_uid=NULL WHERE account_id=?1", params![account_id])?;
        Ok(())
    }

    /// IDs der neuesten Nachrichten ohne geladenen Inhalt (für die Vorschau).
    pub fn missing_bodies(&self, account_id: &str, folder: &str, limit: u32) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT m.id FROM messages m WHERE m.account_id=?1 AND m.folder=?2
               AND NOT EXISTS (SELECT 1 FROM bodies b WHERE b.account_id=m.account_id AND b.folder=m.folder AND b.id=m.id)
             ORDER BY m.date DESC LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![account_id, folder, limit], |r| r.get(0))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    pub fn body(&self, account_id: &str, folder: &str, id: &str) -> Result<Option<Vec<u8>>> {
        Ok(self
            .conn
            .query_row(
                "SELECT raw FROM bodies WHERE account_id=?1 AND folder=?2 AND id=?3",
                params![account_id, folder, id],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Speichert den Rohinhalt und aktualisiert Vorschau und Anhang-Kennzeichen.
    pub fn put_body(&mut self, account_id: &str, folder: &str, id: &str, raw: &[u8], preview: &str, has_attachments: bool) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO bodies VALUES (?1,?2,?3,?4)",
            params![account_id, folder, id, raw],
        )?;
        index_text(&tx, account_id, folder, id, raw)?;
        tx.execute(
            "UPDATE messages SET preview=?4, attachments=?5 WHERE account_id=?1 AND folder=?2 AND id=?3",
            params![account_id, folder, id, preview, has_attachments],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Übernimmt Kontakte und Termine aus einer anderen verschlüsselten Datei
    /// (früherer gemeinsamer Cache). Nur wenn hier noch keine vorhanden sind,
    /// damit ein zweiter Aufruf nichts verdoppelt.
    pub fn import_local(&mut self, path: &Path, key: &[u8; KEY_LEN]) -> Result<()> {
        let have: i64 = self.conn.query_row("SELECT (SELECT count(*) FROM contacts) + (SELECT count(*) FROM events)", [], |r| r.get(0))?;
        if have > 0 {
            return Ok(());
        }
        let file = path.to_string_lossy().replace('\'', "''");
        self.conn.execute_batch(&format!("ATTACH DATABASE '{file}' AS old KEY \"x'{}'\";", hex(key)))?;
        let res = (|| -> Result<()> {
            // Schlüssel prüfen, bevor kopiert wird.
            if self.conn.query_row("SELECT count(*) FROM old.sqlite_master", [], |r| r.get::<_, i64>(0)).is_err() {
                return Err(StoreError::WrongKey);
            }
            let tx = self.conn.transaction()?;
            for table in ["contacts", "events"] {
                let cols: Vec<String> = {
                    let mut st = tx.prepare(&format!("PRAGMA old.table_info({table})"))?;
                    let rows = st.query_map([], |r| r.get::<_, String>(1))?;
                    rows.collect::<rusqlite::Result<_>>()?
                };
                if cols.is_empty() {
                    continue;
                }
                let list = cols.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
                tx.execute(&format!("INSERT INTO main.{table} ({list}) SELECT {list} FROM old.{table}"), [])?;
            }
            tx.commit()?;
            Ok(())
        })();
        let _ = self.conn.execute_batch("DETACH DATABASE old;");
        res
    }

    /// Übernimmt Kontakte und Termine aus `other`, die es hier noch nicht gibt: Kontakte nach
    /// Adresse, Termine nach Kennung oder, ohne Kennung, nach Titel und Zeit. Vorhandenes bleibt,
    /// wie es ist. Gibt die Zahl neuer Kontakte und Termine zurück.
    pub fn merge_local(&mut self, other: &Store) -> Result<(usize, usize)> {
        let mail = |c: &Contact| c.email.trim().to_lowercase();
        let mut known: std::collections::HashSet<String> = self.contacts()?.iter().map(mail).collect();
        let (mut contacts, mut events) = (0, 0);
        for c in other.contacts()? {
            if known.insert(mail(&c)) {
                self.save_contact(&Contact { id: 0, ..c })?;
                contacts += 1;
            }
        }
        let same = |a: &CalEvent, b: &CalEvent| {
            if a.uid.is_empty() || b.uid.is_empty() { (&a.title, a.start, a.end) == (&b.title, b.start, b.end) } else { a.uid == b.uid }
        };
        let have = self.events(i64::MIN, i64::MAX)?;
        for e in other.events(i64::MIN, i64::MAX)? {
            if !have.iter().any(|h| same(h, &e)) {
                self.save_event(&CalEvent { id: 0, ..e })?;
                events += 1;
            }
        }
        Ok((contacts, events))
    }

    /// Inhalt des Caches für ein Konto: Mails, gespeicherte Mailtexte und deren Größe,
    /// dazu der freie Platz in der Datei, den „Komprimieren“ zurückgibt.
    pub fn cache_stats(&self, account_id: &str) -> Result<CacheStats> {
        let messages: i64 = self.conn.query_row("SELECT COUNT(*) FROM messages WHERE account_id=?1", [account_id], |r| r.get(0))?;
        let (bodies, body_bytes): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(LENGTH(raw)), 0) FROM bodies WHERE account_id=?1",
            [account_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let page: i64 = self.conn.query_row("SELECT CAST(page_size AS INTEGER) FROM pragma_page_size()", [], |r| r.get(0))?;
        let free: i64 = self.conn.query_row("SELECT CAST(freelist_count AS INTEGER) FROM pragma_freelist_count()", [], |r| r.get(0))?;
        Ok(CacheStats { messages: messages as u64, bodies: bodies as u64, body_bytes: body_bytes as u64, free_bytes: (page * free) as u64 })
    }

    /// Leert den Mail-Cache des Kontos: Mails und Mailtexte weg, die Ordner bleiben,
    /// ihr Abgleichstand wird zurückgesetzt, damit der nächste Abgleich neu lädt.
    /// Postausgang, Regeln und lokale Tags bleiben erhalten.
    pub fn clear_mail_cache(&mut self, account_id: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        for t in ["bodies", "messages"] {
            tx.execute(&format!("DELETE FROM {t} WHERE account_id=?1"), [account_id])?;
        }
        tx.execute("UPDATE folders SET uid_validity=NULL, last_uid=NULL WHERE account_id=?1", [account_id])?;
        tx.commit()?;
        self.compact()
    }

    /// Gibt freien Platz in der Datei an das System zurück (SQLite VACUUM).
    pub fn compact(&mut self) -> Result<()> {
        self.conn.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    pub fn remove_account(&mut self, account_id: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        for t in ["bodies", "messages"] {
            tx.execute(&format!("DELETE FROM {t} WHERE account_id=?1"), [account_id])?;
        }
        tx.execute("DELETE FROM folders WHERE account_id=?1", [account_id])?;
        tx.commit()?;
        self.conn.execute_batch("VACUUM;")?;
        Ok(())
    }

    // ---- Einstellungen des Kontos (etwa Regeln), verschlüsselt wie der Rest ----

    pub fn get_value(&self, key: &str) -> Result<Option<String>> {
        Ok(self.conn.query_row("SELECT value FROM kv WHERE key=?1", [key], |r| r.get(0)).optional()?)
    }

    pub fn set_value(&mut self, key: &str, value: &str) -> Result<()> {
        self.conn.execute("INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, value])?;
        Ok(())
    }

    pub fn remove_value(&mut self, key: &str) -> Result<()> {
        self.conn.execute("DELETE FROM kv WHERE key=?1", [key])?;
        Ok(())
    }

    // ---- Favicons ----

    pub fn favicon(&self, domain: &str) -> Result<Option<CachedFavicon>> {
        Ok(self
            .conn
            .query_row("SELECT fetched, mime, data FROM favicons WHERE domain=?1", [domain], |r| {
                let data: Option<Vec<u8>> = r.get(2)?;
                Ok(CachedFavicon { fetched: r.get(0)?, image: data.map(|d| (r.get::<_, String>(1).unwrap_or_default(), d)) })
            })
            .optional()?)
    }

    pub fn put_favicon(&mut self, domain: &str, fetched: i64, image: Option<(&str, &[u8])>) -> Result<()> {
        let (mime, data) = match image {
            Some((m, d)) => (m, Some(d)),
            None => ("", None),
        };
        self.conn.execute(
            "INSERT INTO favicons (domain, fetched, mime, data) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(domain) DO UPDATE SET fetched=excluded.fetched, mime=excluded.mime, data=excluded.data",
            params![domain, fetched, mime, data],
        )?;
        Ok(())
    }

    // ---- Postausgang ----

    pub fn outbox_add(&mut self, sender: &str, recipients: &[String], subject: &str, raw: &[u8], send_at: i64) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO outbox (created, sender, recipients, subject, raw, send_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![Utc::now().timestamp(), sender, recipients.join("\n"), subject, raw, send_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn outbox(&self) -> Result<Vec<OutboxItem>> {
        let mut stmt = self.conn.prepare("SELECT id, created, subject, recipients, attempts, last_error, send_at FROM outbox ORDER BY id")?;
        let rows = stmt.query_map([], |r| {
            let rcpt: String = r.get(3)?;
            Ok(OutboxItem {
                id: r.get(0)?,
                created: r.get(1)?,
                subject: r.get(2)?,
                recipients: rcpt.split('\n').filter(|s| !s.is_empty()).map(String::from).collect(),
                attempts: r.get(4)?,
                last_error: r.get(5)?,
                send_at: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Absender, Empfänger und Rohmail eines Eintrags.
    pub fn outbox_message(&self, id: i64) -> Result<Option<(String, Vec<String>, Vec<u8>)>> {
        Ok(self
            .conn
            .query_row("SELECT sender, recipients, raw FROM outbox WHERE id=?1", [id], |r| {
                let rcpt: String = r.get(1)?;
                Ok((r.get(0)?, rcpt.split('\n').filter(|s| !s.is_empty()).map(String::from).collect(), r.get(2)?))
            })
            .optional()?)
    }

    pub fn outbox_failed(&mut self, id: i64, error: &str) -> Result<()> {
        self.conn.execute("UPDATE outbox SET attempts = attempts + 1, last_error = ?2 WHERE id=?1", params![id, error])?;
        Ok(())
    }

    /// Eintrag nicht mehr automatisch senden (etwa „möglicherweise gesendet“); von Hand geht es weiter.
    pub fn outbox_stop(&mut self, id: i64, error: &str) -> Result<()> {
        self.conn.execute("UPDATE outbox SET attempts = MAX(attempts, 3), last_error = ?2 WHERE id=?1", params![id, error])?;
        Ok(())
    }

    /// Neuer Sendezeitpunkt (Unix-Sekunden, 0 = sofort). Frühere Fehlversuche zählen nicht mehr,
    /// damit die Mail zum neuen Zeitpunkt auch wirklich rausgeht.
    pub fn outbox_schedule(&mut self, id: i64, send_at: i64) -> Result<bool> {
        Ok(self.conn.execute("UPDATE outbox SET send_at=?2, attempts=0, last_error='' WHERE id=?1", params![id, send_at])? > 0)
    }

    pub fn outbox_remove(&mut self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM outbox WHERE id=?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_core::FlagUpdate;

    #[test]
    fn merkt_wichtigkeit() {
        let mut s = Store::in_memory().unwrap();
        let mut hoch = msg("1", 100, false);
        hoch.importance = mail_core::Importance::High;
        let mut niedrig = msg("2", 200, false);
        niedrig.importance = mail_core::Importance::Low;
        s.upsert(&[hoch, niedrig]).unwrap();
        assert_eq!(s.summary("a", "INBOX", "1").unwrap().unwrap().importance, mail_core::Importance::High);
        assert_eq!(s.summary("a", "INBOX", "2").unwrap().unwrap().importance, mail_core::Importance::Low);
    }

    fn msg(id: &str, ts: i64, seen: bool) -> MessageSummary {
        MessageSummary {
            id: id.into(),
            account_id: "a".into(),
            folder: "INBOX".into(),
            from: Address { name: Some("X".into()), email: "x@y.de".into() },
            subject: format!("Betreff {id}"),
            preview: String::new(),
            date: DateTime::<Utc>::from_timestamp(ts, 0).unwrap(),
            seen,
            flagged: false,
            has_attachments: false,
            to: vec![Address { name: Some("Anna".into()), email: "anna@example.net".into() }, Address { name: None, email: "b@c.de".into() }],
            keywords: vec![],
            importance: Default::default(),
            verified: Some(true),
        }
    }

    fn inbox() -> Folder {
        Folder { account_id: "a".into(), path: "INBOX".into(), name: "INBOX".into(), role: FolderRole::Inbox, unread: 0, total: 0, delimiter: Some("/".into()) }
    }

    #[test]
    fn gesamtzahl_anpassen_bleibt_nicht_negativ() {
        let mut s = Store::in_memory().unwrap();
        let mut f = inbox();
        f.total = 2;
        s.replace_folders("a", &[f]).unwrap();
        s.adjust_total("a", "INBOX", 1).unwrap();
        assert_eq!(s.folders("a").unwrap()[0].total, 3);
        s.adjust_total("a", "INBOX", -5).unwrap();
        assert_eq!(s.folders("a").unwrap()[0].total, 0);
    }

    #[test]
    fn upsert_and_list_sorted() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 100, false), msg("2", 200, false)]).unwrap();
        s.upsert(&[msg("1", 100, true)]).unwrap();
        let l = s.list("a", "INBOX", 50, 0).unwrap();
        assert_eq!(l.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["2", "1"]);
        assert!(l[1].seen);
    }

    #[test]
    fn prune_and_oldest_uid() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("5", 100, false), msg("9", 200, false), msg("12", 300, false)]).unwrap();
        s.put_body("a", "INBOX", "5", b"alt", "", false).unwrap();
        assert_eq!(s.oldest_and_ids("a", "INBOX").unwrap().0.unwrap().timestamp(), 100);
        assert_eq!(s.prune_before("a", 150).unwrap(), 1);
        assert!(s.body("a", "INBOX", "5").unwrap().is_none());
        let (oldest, ids) = s.oldest_and_ids("a", "INBOX").unwrap();
        assert_eq!(oldest.unwrap().timestamp(), 200);
        assert_eq!(ids.len(), 2);
        assert!(s.oldest_and_ids("a", "Leer").unwrap().0.is_none());
    }

    #[test]
    fn contacts_and_frequent_addresses() {
        let mut s = Store::in_memory().unwrap();
        let id = s.save_contact(&Contact { name: "Zora".into(), email: "z@x.de".into(), ..Default::default() }).unwrap();
        s.save_contact(&Contact { name: "".into(), email: "anna@x.de".into(), ..Default::default() }).unwrap();
        let mut c = s.contacts().unwrap();
        assert_eq!(c.iter().map(|c| c.email.as_str()).collect::<Vec<_>>(), ["anna@x.de", "z@x.de"]);
        c[1].phone = "0123".into();
        assert_eq!(s.save_contact(&c[1]).unwrap(), id);
        assert_eq!(s.contacts().unwrap()[1].phone, "0123");
        s.delete_contact(id).unwrap();
        assert_eq!(s.contacts().unwrap().len(), 1);

        s.upsert(&[msg("1", 100, false), msg("2", 200, false)]).unwrap();
        let f = s.frequent_addresses(&["ich@example.org".into()], 10).unwrap();
        assert!(!f.is_empty());
        assert!(f.iter().all(|a| a.email != "ich@example.org"));
    }

    #[test]
    fn events_by_range_and_uid() {
        let mut s = Store::in_memory().unwrap();
        let ev = CalEvent { uid: "u1".into(), title: "A".into(), start: 1000, end: 2000, ..Default::default() };
        let id = s.save_event(&ev).unwrap();
        // Gleiche UID erneut übernommen: kein zweiter Termin.
        assert_eq!(s.save_event(&CalEvent { title: "A2".into(), ..ev.clone() }).unwrap(), id);
        s.save_event(&CalEvent { title: "B".into(), start: 5000, end: 6000, ..Default::default() }).unwrap();
        assert_eq!(s.events(0, 3000).unwrap().iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["A2"]);
        assert_eq!(s.events(1500, 5500).unwrap().len(), 2);
        assert_eq!(s.events(2000, 5000).unwrap().len(), 0);
        s.delete_event(id).unwrap();
        assert_eq!(s.event_by_uid("u1").unwrap(), None);
    }

    #[test]
    fn recipients_round_trip() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 100, false)]).unwrap();
        let m = s.summary("a", "INBOX", "1").unwrap().unwrap();
        assert_eq!(m.to, msg("1", 100, false).to);
    }

    #[test]
    fn migrates_v1_cache_and_resyncs_sent() {
        let dir = std::env::temp_dir().join(format!("bk-mig-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("v1.db");
        let _ = std::fs::remove_file(&path);
        let key = [3u8; KEY_LEN];
        {
            // Zwischenspeicher im Format von Version 1 anlegen.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(&format!("PRAGMA key = \"x'{}'\";", hex(&key))).unwrap();
            let v1 = SCHEMA
                .replace("    recipients   TEXT NOT NULL DEFAULT '',\n", "")
                .replace("    keywords     TEXT NOT NULL DEFAULT '',\n", "")
                .replace("    importance   INTEGER NOT NULL DEFAULT 0,\n", "")
                .replace("    verified     INTEGER,\n", "");
            assert_ne!(v1, SCHEMA);
            conn.execute_batch(&v1).unwrap();
            conn.execute_batch(
                "INSERT INTO folders VALUES ('a','INBOX','INBOX','inbox',NULL,0,0,7,10);
                 INSERT INTO folders VALUES ('a','Sent','Sent','sent',NULL,0,0,7,10);
                 INSERT INTO messages VALUES ('a','Sent','1',NULL,'me@x.de','Hallo','',100,1,0,0);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
        }
        let mut s = Store::open(&path, &key).unwrap();
        let old = s.summary("a", "Sent", "1").unwrap().unwrap();
        assert!(old.to.is_empty());
        assert!(old.keywords.is_empty());
        assert_eq!(old.importance, mail_core::Importance::Normal);
        assert_eq!(old.verified, None);
        assert_eq!(s.unverified("a", "Sent", 10).unwrap(), ["1"]);
        s.set_verified("a", "Sent", &[("1".into(), true)]).unwrap();
        assert_eq!(s.summary("a", "Sent", "1").unwrap().unwrap().verified, Some(true));
        assert!(s.unverified("a", "Sent", 10).unwrap().is_empty());
        s.set_keyword("a", "Sent", "1", "$label1", true).unwrap();
        s.set_keyword("a", "Sent", "1", "projekt", true).unwrap();
        s.set_keyword("a", "Sent", "1", "$Label1", false).unwrap();
        assert_eq!(s.summary("a", "Sent", "1").unwrap().unwrap().keywords, ["projekt"]);
        assert!(s.contacts().unwrap().is_empty());
        assert!(s.sync_state("a", "Sent").unwrap().is_none(), "Gesendet wird neu geladen");
        assert!(s.sync_state("a", "INBOX").unwrap().is_some(), "Posteingang bleibt");
        drop(s);
        // Ein zweites Öffnen migriert nicht noch einmal.
        let s = Store::open(&path, &key).unwrap();
        assert!(s.sync_state("a", "INBOX").unwrap().is_some());
        drop(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_tags_survive_sync() {
        let mut s = Store::in_memory().unwrap();
        s.replace_folders("a", &[inbox()]).unwrap();
        let st = FolderSyncState { uid_validity: 9, last_uid: 1 };
        let sync = |updates: Vec<FlagUpdate>| FolderSync {
            state: Some(st), reset: false, new_messages: vec![], flag_updates: updates, present_ids: vec!["1".into()], fill_ids: vec![],
        };
        s.upsert(&[msg("1", 1, false)]).unwrap();
        s.set_local_tag("a", "INBOX", "1", "projekt", true).unwrap();
        s.set_local_tag("a", "INBOX", "1", "projekt", true).unwrap();
        // Der Server kennt nur $label1; der Abgleich überschreibt dessen Tags, die lokalen bleiben.
        s.apply_sync("a", "INBOX", &sync(vec![FlagUpdate { id: "1".into(), seen: false, flagged: false, keywords: vec!["$label1".into(), "Projekt".into()] }])).unwrap();
        assert_eq!(s.summary("a", "INBOX", "1").unwrap().unwrap().keywords, ["$label1", "Projekt"]);
        s.apply_sync("a", "INBOX", &sync(vec![FlagUpdate { id: "1".into(), seen: false, flagged: false, keywords: vec![] }])).unwrap();
        assert_eq!(s.summary("a", "INBOX", "1").unwrap().unwrap().keywords, ["projekt"]);
        assert_eq!(s.list("a", "INBOX", 10, 0).unwrap()[0].keywords, ["projekt"]);
        s.set_local_tag("a", "INBOX", "1", "PROJEKT", false).unwrap();
        assert!(s.summary("a", "INBOX", "1").unwrap().unwrap().keywords.is_empty());
    }

    #[test]
    fn local_search_across_folders() {
        let mut s = Store::in_memory().unwrap();
        let mut a = msg("1", 100, false);
        a.subject = "Rechnung Äpfel".into();
        let mut b = msg("2", 200, false);
        b.folder = "Archiv".into();
        b.preview = "die äpfel sind da".into();
        s.upsert(&[a, b, msg("3", 300, false)]).unwrap();
        let r = s.search("a", None, "ÄPFEL", 50).unwrap();
        assert_eq!(r.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["2", "1"]);
        assert_eq!(s.search("a", None, "rechnung äpfel", 50).unwrap().len(), 1);
        assert!(s.search("a", None, "  ", 50).unwrap().is_empty());
        assert!(s.search("b", None, "äpfel", 50).unwrap().is_empty());
    }

    #[test]
    fn deleting_lowers_the_total() {
        let mut s = Store::in_memory().unwrap();
        let mut f = inbox();
        f.total = 3;
        s.replace_folders("a", &[f]).unwrap();
        s.apply_sync("a", "INBOX", &FolderSync {
            state: Some(FolderSyncState { uid_validity: 1, last_uid: 2 }), reset: true,
            new_messages: vec![msg("1", 1, false), msg("2", 2, true)],
            flag_updates: vec![], present_ids: vec![], fill_ids: vec![],
        }).unwrap();
        let total = |s: &Store| s.folders("a").unwrap()[0].total;
        let before = total(&s);
        assert!(s.delete_message("a", "INBOX", "1").unwrap());
        assert_eq!(total(&s), before - 1);
        // Nicht (mehr) im Cache: Zähler bleibt.
        assert!(!s.delete_message("a", "INBOX", "1").unwrap());
        assert_eq!(total(&s), before - 1);
    }

    #[test]
    fn sync_applies_new_flags_and_deletions() {
        let mut s = Store::in_memory().unwrap();
        s.replace_folders("a", &[inbox()]).unwrap();
        let st = FolderSyncState { uid_validity: 9, last_uid: 3 };
        s.apply_sync("a", "INBOX", &FolderSync {
            state: Some(st), reset: true,
            new_messages: vec![msg("1", 1, false), msg("2", 2, false), msg("3", 3, false)],
            flag_updates: vec![], present_ids: vec![], fill_ids: vec![],
        }).unwrap();
        s.put_body("a", "INBOX", "2", b"raw", "Vorschau", true).unwrap();
        assert_eq!(s.sync_state("a", "INBOX").unwrap(), Some(st));
        assert_eq!(s.folders("a").unwrap()[0].unread, 3);

        // Nachricht 2 gelöscht, 1 gelesen, 4 neu.
        s.apply_sync("a", "INBOX", &FolderSync {
            state: Some(FolderSyncState { uid_validity: 9, last_uid: 4 }), reset: false,
            new_messages: vec![msg("4", 4, false)],
            flag_updates: vec![FlagUpdate { id: "1".into(), seen: true, flagged: true, keywords: vec!["$label1".into(), "projekt".into()] }, FlagUpdate { id: "3".into(), seen: false, flagged: false, keywords: vec![] }],
            present_ids: vec!["1".into(), "3".into(), "4".into()],
            fill_ids: vec![],
        }).unwrap();
        let ids: Vec<String> = s.list("a", "INBOX", 10, 0).unwrap().into_iter().map(|m| m.id).collect();
        assert_eq!(ids, ["4", "3", "1"]);
        assert!(s.summary("a", "INBOX", "1").unwrap().unwrap().flagged);
        assert_eq!(s.summary("a", "INBOX", "1").unwrap().unwrap().keywords, ["$label1", "projekt"]);
        assert!(s.body("a", "INBOX", "2").unwrap().is_none());
        assert_eq!(s.folders("a").unwrap()[0].unread, 2);
        assert_eq!(s.missing_bodies("a", "INBOX", 10).unwrap(), ["4", "3", "1"]);
    }

    #[test]
    fn file_is_encrypted_and_needs_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.db");
        let key = [42u8; KEY_LEN];
        {
            let mut s = Store::open(&path, &key).unwrap();
            assert!(s.cipher_version().unwrap().is_some(), "SQLCipher muss aktiv sein");
            s.upsert(&[msg("1", 1, false)]).unwrap();
            s.put_body("a", "INBOX", "1", b"GEHEIMER-INHALT-0815", "Vorschau", false).unwrap();
        }
        let mut bytes = std::fs::read(&path).unwrap();
        if let Ok(wal) = std::fs::read(path.with_extension("db-wal")) {
            bytes.extend(wal);
        }
        let hay = String::from_utf8_lossy(&bytes);
        assert!(!hay.contains("GEHEIMER-INHALT"), "Klartext im Cache gefunden");
        assert!(!hay.contains("SQLite format 3"), "Dateikopf unverschlüsselt");

        assert!(matches!(Store::open(&path, &[1u8; KEY_LEN]), Err(StoreError::WrongKey)));
        let s = Store::open(&path, &key).unwrap();
        assert_eq!(s.body("a", "INBOX", "1").unwrap().unwrap(), b"GEHEIMER-INHALT-0815");
    }

    #[test]
    fn key_values() {
        let mut s = Store::in_memory().unwrap();
        assert_eq!(s.get_value("rules").unwrap(), None);
        s.set_value("rules", "[1]").unwrap();
        s.set_value("rules", "[2]").unwrap();
        assert_eq!(s.get_value("rules").unwrap().as_deref(), Some("[2]"));
    }

    #[test]
    fn abgleich_meldet_nur_echte_aenderungen() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 100, false)]).unwrap();
        let sync = |seen| FolderSync {
            present_ids: vec!["1".into()],
            flag_updates: vec![FlagUpdate { id: "1".into(), seen, flagged: false, keywords: vec![] }],
            ..Default::default()
        };
        let m = msg("1", 100, false);
        assert!(!s.apply_sync(&m.account_id, &m.folder, &sync(false)).unwrap());
        assert!(s.apply_sync(&m.account_id, &m.folder, &sync(true)).unwrap());
        assert!(!s.apply_sync(&m.account_id, &m.folder, &sync(true)).unwrap());
        assert!(s.apply_sync(&m.account_id, &m.folder, &FolderSync::default()).unwrap(), "auf dem Server gelöscht");
    }

    #[test]
    fn kopie_laesst_die_quelle_unveraendert() {
        let dir = std::env::temp_dir().join(format!("bk-kopie #% {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (src, dest) = (dir.join("alt.db"), dir.join("neu.db"));
        let contact = |email: &str| Contact { id: 0, name: String::new(), email: email.into(), phone: String::new(), note: String::new() };
        let mut old = Store::open(&src, &[1; KEY_LEN]).unwrap();
        old.save_contact(&contact("a@x.de")).unwrap();
        // Das andere Programm ist offen, der Inhalt steckt noch im Journal.
        let wal = dir.join("alt.db-wal");
        let before = (std::fs::read(&src).unwrap(), std::fs::read(&wal).unwrap());
        assert!(!before.1.is_empty());
        snapshot(&src, &[1; KEY_LEN], &dest).unwrap();
        assert_eq!(before, (std::fs::read(&src).unwrap(), std::fs::read(&wal).unwrap()));
        // Danach geschlossen: Es entsteht auch keine Hilfsdatei.
        drop(old);
        let before = std::fs::read(&src).unwrap();
        assert!(matches!(snapshot(&src, &[2; KEY_LEN], &dir.join("falsch.db")), Err(StoreError::WrongKey)));
        let second = dir.join("neu2.db");
        snapshot(&src, &[1; KEY_LEN], &second).unwrap();
        assert_eq!(std::fs::read(&src).unwrap(), before);
        assert!(!wal.exists() && !dir.join("alt.db-shm").exists());
        for copy in [&dest, &second] {
            assert_eq!(Store::open(copy, &[1; KEY_LEN]).unwrap().contacts().unwrap()[0].email, "a@x.de");
        }
        assert!(Connection::open(&dest).unwrap().query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0)).is_err(), "Kopie ist verschlüsselt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn zusammenfuehren_ohne_doppelte() {
        let (mut old, mut new) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
        let contact = |email: &str, name: &str| Contact { id: 0, name: name.into(), email: email.into(), phone: String::new(), note: String::new() };
        let event = |uid: &str, title: &str| CalEvent {
            id: 0, uid: uid.into(), title: title.into(), start: 10, end: 20, all_day: false, location: String::new(),
            description: String::new(), organizer: String::new(), recurring: false, cancelled: false,
        };
        old.save_contact(&contact("A@x.de", "Alt")).unwrap();
        old.save_contact(&contact("b@x.de", "Berta")).unwrap();
        for e in [event("u1", "Eins"), event("", "Zwei"), event("", "Drei")] {
            old.save_event(&e).unwrap();
        }
        new.save_contact(&contact("a@x.de", "Neu")).unwrap();
        new.save_event(&event("u1", "Geändert")).unwrap();
        new.save_event(&event("", "Zwei")).unwrap();
        assert_eq!(new.merge_local(&old).unwrap(), (1, 1));
        assert_eq!(new.merge_local(&old).unwrap(), (0, 0));
        assert!(new.contacts().unwrap().iter().any(|c| c.name == "Neu"));
        assert_eq!(new.events(0, 100).unwrap().len(), 3);
    }

    #[test]
    fn outbox_roundtrip() {
        let mut s = Store::in_memory().unwrap();
        let id = s.outbox_add("ich@x.de", &["a@b.de".into(), "c@d.de".into()], "Hallo", b"raw", 42).unwrap();
        assert_eq!(s.outbox().unwrap()[0].send_at, 42);
        let list = s.outbox().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].subject.as_str(), list[0].recipients.len(), list[0].attempts), ("Hallo", 2, 0));
        s.outbox_failed(id, "kaputt").unwrap();
        assert_eq!(s.outbox().unwrap()[0].last_error, "kaputt");
        s.outbox_stop(id, "vielleicht angekommen").unwrap();
        assert_eq!((s.outbox().unwrap()[0].attempts, s.outbox().unwrap()[0].last_error.as_str()), (3, "vielleicht angekommen"));
        assert_eq!(s.outbox_message(id).unwrap().unwrap(), ("ich@x.de".into(), vec!["a@b.de".into(), "c@d.de".into()], b"raw".to_vec()));
        s.outbox_remove(id).unwrap();
        assert!(s.outbox().unwrap().is_empty());
    }

    #[test]
    fn favicons_merken_auch_wenn_keins_da() {
        let mut s = Store::in_memory().unwrap();
        assert!(s.favicon("firma.de").unwrap().is_none());
        s.put_favicon("firma.de", 100, Some(("image/png", b"png"))).unwrap();
        s.put_favicon("leer.de", 50, None).unwrap();
        assert_eq!(s.favicon("firma.de").unwrap().unwrap(), CachedFavicon { fetched: 100, image: Some(("image/png".into(), b"png".to_vec())) });
        assert_eq!(s.favicon("leer.de").unwrap().unwrap(), CachedFavicon { fetched: 50, image: None });
        s.put_favicon("firma.de", 200, None).unwrap();
        assert_eq!(s.favicon("firma.de").unwrap().unwrap().image, None);
    }

    #[test]
    fn ordner_gelesen_und_leeren() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 100, false), msg("2", 200, false)]).unwrap();
        s.put_body("a", "INBOX", "1", b"x", "x", false).unwrap();
        s.set_folder_seen("a", "INBOX").unwrap();
        assert!(s.list("a", "INBOX", 10, 0).unwrap().iter().all(|m| m.seen));
        s.clear_folder("a", "INBOX").unwrap();
        assert!(s.list("a", "INBOX", 10, 0).unwrap().is_empty());
        assert!(s.body("a", "INBOX", "1").unwrap().is_none());
    }


    #[test]
    fn junk_absender_nicht_in_vorschlaegen() {
        let mut s = Store::in_memory().unwrap();
        let junk = Folder { path: "Junk".into(), name: "Junk".into(), role: FolderRole::Junk, ..inbox() };
        s.replace_folders("a", &[inbox(), junk]).unwrap();
        let mut spam = msg("9", 100, false);
        spam.folder = "Junk".into();
        spam.from.email = "spam@evil.test".into();
        s.upsert(&[msg("1", 100, false), spam]).unwrap();
        let f = s.frequent_addresses(&[], 10).unwrap();
        assert!(f.iter().any(|a| a.email == "x@y.de"));
        assert!(!f.iter().any(|a| a.email == "spam@evil.test"));
    }

    #[test]
    fn empfaenger_verlauf_je_konto() {
        let mut s = Store::in_memory().unwrap();
        let sent = Folder { path: "Sent".into(), name: "Gesendet".into(), role: FolderRole::Sent, ..inbox() };
        s.replace_folders("a", &[inbox(), sent.clone()]).unwrap();
        s.replace_folders("b", &[Folder { account_id: "b".into(), ..sent }]).unwrap();
        let mut m1 = msg("1", 100, false);
        m1.folder = "Sent".into();
        let mut m2 = msg("2", 200, false);
        m2.folder = "Sent".into();
        m2.to = vec![Address { name: None, email: "Anna@Example.net".into() }, Address { name: None, email: "ich@a.de".into() }];
        let mut other = msg("3", 300, false);
        other.account_id = "b".into();
        other.folder = "Sent".into();
        other.to = vec![Address { name: None, email: "nur-b@x.de".into() }];
        // Posteingang zählt nicht: dort hat das Konto nichts gesendet.
        let mut inb = msg("4", 400, false);
        inb.to = vec![Address { name: None, email: "fremd@x.de".into() }];
        s.upsert(&[m1, m2, other, inb]).unwrap();
        let list = |s: &Store| s.sent_addresses("a", 10).unwrap().into_iter().map(|a| (a.email.to_lowercase(), a.count)).collect::<Vec<_>>();
        let e = |a: &str, n: u32| (a.to_string(), n);
        // Zuletzt angeschriebene zuerst; auch die eigene Adresse, wenn man sich selbst geschrieben hat.
        assert_eq!(list(&s), [e("anna@example.net", 2), e("ich@a.de", 1), e("b@c.de", 1)]);
        assert_eq!(s.sent_addresses("a", 10).unwrap()[0].name.as_deref(), Some("Anna"));
        assert_eq!(s.sent_addresses("b", 10).unwrap().len(), 1);

        // Gerade gesendet: gleich dabei und ganz oben, auch ohne Kopie im Gesendet-Ordner.
        let neu = Address { name: Some("Neu".into()), email: "Neu@x.de".into() };
        s.remember_recipients(&[neu, Address { name: None, email: "b@c.de".into() }], 900).unwrap();
        assert_eq!(list(&s), [e("b@c.de", 1), e("neu@x.de", 1), e("anna@example.net", 2), e("ich@a.de", 1)]);

        // Die vom Server umgeschriebene Kopie taucht nirgends auf.
        let mut m = msg("5", 950, false);
        m.folder = "Sent".into();
        m.to = vec![Address { name: Some("Neu".into()), email: "IMCEAEX-_O=First+20Organization_cn=0003@sct-1.templatetenant".into() }];
        s.upsert(&[m]).unwrap();
        assert_eq!(list(&s).len(), 4);
        assert!(!s.frequent_addresses(&[], 50).unwrap().iter().any(|a| a.email.starts_with("imceaex")));
    }

    #[test]
    fn cache_leeren_und_komprimieren() {
        let mut s = Store::in_memory().unwrap();
        s.replace_folders("a", &[inbox()]).unwrap();
        s.upsert(&[msg("1", 100, false), msg("2", 200, false)]).unwrap();
        s.put_body("a", "INBOX", "1", &vec![b'x'; 5000], "", false).unwrap();
        let st = s.cache_stats("a").unwrap();
        assert_eq!((st.messages, st.bodies, st.body_bytes), (2, 1, 5000));
        s.clear_mail_cache("a").unwrap();
        assert_eq!(s.cache_stats("a").unwrap(), CacheStats::default());
        // Ordner bleiben, damit die Ordnerleiste nicht leer wird.
        assert_eq!(s.folders("a").unwrap().len(), 1);
        s.compact().unwrap();
    }

    const BRIEF: &[u8] = b"From: anna@firma.de\r\nSubject: Hallo\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nDie Jahresrechnung liegt im \xc3\x9cbergabeordner, Aktenzeichen AB-4711.";

    fn treffer(s: &Store, q: &str) -> Vec<String> {
        s.search("a", None, q, 50).unwrap().into_iter().map(|m| m.id).collect()
    }

    #[test]
    fn volltextsuche_im_mailtext() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 1, true), msg("2", 2, true)]).unwrap();
        assert!(treffer(&s, "übergabeordner").is_empty());
        s.put_body("a", "INBOX", "1", BRIEF, "", false).unwrap();
        for q in ["übergabeordner", "ÜBERGABE", "jahres aktenzeichen", "ab-47", "\"liegt im\""] {
            assert_eq!(treffer(&s, q), ["1"], "{q}");
        }
        assert!(treffer(&s, "\"im liegt\"").is_empty());
        assert_eq!(treffer(&s, "-übergabeordner"), ["2"]);
        assert!(s.search("a", Some("Archiv"), "übergabeordner", 50).unwrap().is_empty());
        // Sonderzeichen der Suchsprache von SQLite dürfen nichts auslösen.
        for q in ["\"", "*", "a*b\"c", "NEAR(", "^x", "ab OR"] {
            treffer(&s, q);
        }
        // Komprimieren vergibt interne Zeilennummern neu; der Index muss dazu passen.
        s.put_body("a", "INBOX", "2", BRIEF, "", false).unwrap();
        s.delete_message("a", "INBOX", "1").unwrap();
        s.compact().unwrap();
        assert_eq!(treffer(&s, "übergabeordner"), ["2"]);
        s.clear_mail_cache("a").unwrap();
        let left: i64 = s.conn.query_row("SELECT count(*) FROM texts", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn fruehere_mailtexte_kommen_in_den_index() {
        let mut s = Store::in_memory().unwrap();
        s.upsert(&[msg("1", 1, true), msg("2", 2, true)]).unwrap();
        for id in ["1", "2"] {
            s.conn.execute("INSERT INTO bodies VALUES ('a','INBOX',?1,?2)", params![id, BRIEF]).unwrap();
        }
        assert!(treffer(&s, "übergabeordner").is_empty());
        assert_eq!((s.index_missing(1).unwrap(), s.index_missing(5).unwrap(), s.index_missing(5).unwrap()), (1, 1, 0));
        assert_eq!(treffer(&s, "übergabeordner").len(), 2);
    }

    #[test]
    fn sendezeitpunkt_laesst_sich_aendern() {
        let mut s = Store::in_memory().unwrap();
        let id = s.outbox_add("ich@x.de", &["a@b.de".into()], "Hallo", b"raw", 100).unwrap();
        s.outbox_stop(id, "abgelehnt").unwrap();
        assert!(s.outbox_schedule(id, 500).unwrap());
        let o = &s.outbox().unwrap()[0];
        assert_eq!((o.send_at, o.attempts, o.last_error.as_str()), (500, 0, ""));
        assert!(!s.outbox_schedule(id + 1, 500).unwrap());
    }
}
