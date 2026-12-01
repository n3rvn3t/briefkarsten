//! Abgleich gegen einen kleinen Testserver auf 127.0.0.1.

use mail_dav::{Client, Error, Kind};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Debug, Clone)]
struct Req {
    method: String,
    path: String,
    headers: String,
    body: String,
}

type Log = Arc<Mutex<Vec<Req>>>;

fn ms(inner: &str) -> (u16, String, String) {
    (207, String::new(), format!(r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav" xmlns:cs="http://calendarserver.org/ns/">{inner}</d:multistatus>"#))
}

fn ok_prop(href: &str, props: &str) -> String {
    format!("<d:response><d:href>{href}</d:href><d:propstat><d:prop>{props}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>")
}

fn route(r: &Req) -> (u16, String, String) {
    if !r.headers.to_ascii_lowercase().contains("authorization: basic dg9iatpnzwhlaw0=") {
        return (401, String::new(), String::new());
    }
    match (r.method.as_str(), r.path.as_str()) {
        ("PROPFIND", "/") => (404, String::new(), String::new()),
        ("PROPFIND", "/.well-known/caldav") => (301, "Location: /dav/\r\n".into(), String::new()),
        ("PROPFIND", "/dav/") => ms(&ok_prop("/dav/", "<d:current-user-principal><d:href>/dav/p/tobi/</d:href></d:current-user-principal>")),
        ("PROPFIND", "/dav/p/tobi/") => ms(&ok_prop("/dav/p/tobi/", "<c:calendar-home-set><d:href>/dav/cal/</d:href></c:calendar-home-set>")),
        ("PROPFIND", "/dav/cal/") => ms(&[
            ok_prop("/dav/cal/", "<d:resourcetype><d:collection/></d:resourcetype>"),
            ok_prop("/dav/cal/privat/", r#"<d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Privat</d:displayname><cs:getctag>c1</cs:getctag>"#),
            ok_prop("/dav/cal/aufgaben/", r#"<d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:supported-calendar-component-set><c:comp name="VTODO"/></c:supported-calendar-component-set>"#),
        ].concat()),
        ("REPORT", "/dav/cal/privat/") => ms(&ok_prop("/dav/cal/privat/a.ics", "<d:getetag>\"e1\"</d:getetag><c:calendar-data>BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:a\nSUMMARY:Test\nDTSTART:20261201T100000Z\nEND:VEVENT\nEND:VCALENDAR\n</c:calendar-data>")),
        ("PUT", "/dav/cal/privat/a.ics") if r.headers.contains("if-match: \"e1\"") => (204, "ETag: \"e2\"\r\n".into(), String::new()),
        ("PUT", "/dav/cal/privat/a.ics") => (412, String::new(), String::new()),
        ("PUT", "/dav/cal/privat/neu.ics") if r.headers.contains("if-none-match: *") => (201, String::new(), String::new()),
        ("DELETE", "/dav/cal/privat/weg.ics") => (404, String::new(), String::new()),
        _ => (500, String::new(), String::new()),
    }
}

async fn serve() -> (String, Log) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let log: Log = Arc::default();
    let log2 = log.clone();
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            let log = log2.clone();
            tokio::spawn(async move {
                loop {
                    let mut buf = Vec::new();
                    let mut b = [0u8; 4096];
                    let head_end = loop {
                        let n = s.read(&mut b).await.unwrap_or(0);
                        if n == 0 {
                            return;
                        }
                        buf.extend_from_slice(&b[..n]);
                        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            break i + 4;
                        }
                    };
                    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
                    let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
                    while buf.len() < head_end + len {
                        let n = s.read(&mut b).await.unwrap();
                        buf.extend_from_slice(&b[..n]);
                    }
                    let mut first = head.lines().next().unwrap().split(' ');
                    let req = Req {
                        method: first.next().unwrap().into(),
                        path: first.next().unwrap().into(),
                        headers: head.to_ascii_lowercase(),
                        body: String::from_utf8_lossy(&buf[head_end..head_end + len]).into(),
                    };
                    let (code, extra, body) = route(&req);
                    log.lock().unwrap().push(req);
                    let resp = format!("HTTP/1.1 {code} X\r\n{extra}Content-Length: {}\r\nContent-Type: application/xml\r\n\r\n{body}", body.len());
                    if s.write_all(resp.as_bytes()).await.is_err() {
                        return;
                    }
                }
            });
        }
    });
    (base, log)
}

#[tokio::test]
async fn discovery_items_and_writes() {
    let (base, log) = serve().await;
    let c = Client::new("tobi", "geheim").unwrap();
    let cols = c.discover(&base, Kind::Calendar).await.unwrap();
    assert_eq!(cols.len(), 1, "Aufgabenlisten ohne VEVENT fallen weg");
    assert_eq!(cols[0].name, "Privat");
    assert_eq!(cols[0].url, format!("{base}/dav/cal/privat/"));
    assert_eq!(cols[0].ctag.as_deref(), Some("c1"));
    // Weiterleitung mit derselben Methode gefolgt.
    assert!(log.lock().unwrap().iter().any(|r| r.method == "PROPFIND" && r.path == "/dav/"));

    let items = c.items(&cols[0].url, Kind::Calendar).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].etag, "\"e1\"");
    assert!(items[0].data.contains("SUMMARY:Test"));
    assert!(log.lock().unwrap().iter().any(|r| r.method == "REPORT" && r.body.contains("comp-filter name=\"VEVENT\"")));

    assert_eq!(c.put(&items[0].url, "BEGIN:VCALENDAR", Some("\"e1\"")).await.unwrap().as_deref(), Some("\"e2\""));
    assert!(matches!(c.put(&items[0].url, "BEGIN:VCALENDAR", Some("\"alt\"")).await, Err(Error::Conflict)));
    assert_eq!(c.put(&format!("{base}/dav/cal/privat/neu.ics"), "BEGIN:VCALENDAR", None).await.unwrap(), None);
    assert!(log.lock().unwrap().iter().any(|r| r.method == "PUT" && r.headers.contains("content-type: text/calendar")));
    c.delete(&format!("{base}/dav/cal/privat/weg.ics"), "\"x\"").await.unwrap();
}

#[tokio::test]
async fn wrong_password_and_plain_http() {
    let (base, _) = serve().await;
    let c = Client::new("tobi", "falsch").unwrap();
    assert!(matches!(c.discover(&base, Kind::Calendar).await, Err(Error::Auth)));
    assert!(matches!(c.discover("http://dav.example.org", Kind::Contacts).await, Err(Error::Insecure)));
    assert!(mail_dav::server_url("dav.example.org").unwrap().as_str().starts_with("https://"));
}
