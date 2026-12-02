//! Schnappschuss der MIME-Auswertung über eine Sammlung von Testmails.
//!
//! Sichert ab, dass ein Update von `mail-parser` nichts an dem ändert, was
//! Briefkarsten aus Mails liest (Absender, Betreff, Text, HTML, Anhänge …).
//! Neu schreiben: `UPDATE_SNAPSHOT=1 cargo test -p mail-core --test parse_snapshot`.

use mail_core::parse;
use std::fmt::Write as _;
use std::path::Path;

fn fingerprint(data: &[u8]) -> String {
    // FNV-1a, reicht zum Erkennen geänderter Bytes.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h = (h ^ *b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{} Bytes, {h:016x}", data.len())
}

fn describe(raw: &[u8]) -> String {
    let mut s = String::new();
    writeln!(s, "message_id: {:?}", parse::message_id(raw)).unwrap();
    writeln!(s, "header: {:#?}", parse::parse_header(raw)).unwrap();
    writeln!(s, "draft: {:#?}", parse::draft_info(raw)).unwrap();
    let body = parse::parse_body(raw);
    writeln!(s, "body: {body:#?}").unwrap();
    for a in body.map(|b| b.attachments).unwrap_or_default() {
        let data = parse::attachment_data(raw, a.part).map(|(n, m, d)| (n, m, fingerprint(&d)));
        writeln!(s, "attachment_data({}): {data:?}", a.part).unwrap();
    }
    for f in parse::attachment_files(raw) {
        writeln!(s, "attachment_file: {} {} {}", f.name, f.mime, fingerprint(f.data.as_bytes())).unwrap();
    }
    for (cid, mime, data) in parse::inline_images(raw) {
        writeln!(s, "inline_image: {cid} {mime} {}", fingerprint(&data)).unwrap();
    }
    s
}

#[test]
fn parse_snapshot() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut files: Vec<_> = std::fs::read_dir(dir.join("mails")).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let mut out = String::new();
    for f in files {
        let raw = std::fs::read(&f).unwrap();
        writeln!(out, "===== {}\n{}", f.file_name().unwrap().to_string_lossy(), describe(&raw)).unwrap();
    }
    let snap = dir.join("parse_snapshot.txt");
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(&snap, &out).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&snap).expect("Schnappschuss fehlt");
    if expected != out {
        std::fs::write(dir.join("parse_snapshot.new.txt"), &out).unwrap();
        panic!("Auswertung weicht vom Schnappschuss ab, siehe fixtures/parse_snapshot.new.txt");
    }
}
