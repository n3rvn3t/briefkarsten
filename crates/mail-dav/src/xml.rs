//! Auswertung von WebDAV-Antworten (207 Multi-Status, RFC 4918).
//! Nur Eigenschaften mit Status 200 zählen; Namensräume werden über den
//! lokalen Namen erkannt, weil Server sie sehr unterschiedlich präfixen.

use roxmltree::{Document, Node};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Resp {
    pub href: String,
    pub etag: Option<String>,
    pub ctag: Option<String>,
    pub sync_token: Option<String>,
    pub name: Option<String>,
    pub color: Option<String>,
    /// Lokale Namen unter `resourcetype` (collection, calendar, addressbook …).
    pub types: Vec<String>,
    /// Unterstützte Komponenten (VEVENT, VTODO …).
    pub comps: Vec<String>,
    pub principal: Option<String>,
    pub calendar_home: Option<String>,
    pub addressbook_home: Option<String>,
    /// calendar-data oder address-data.
    pub data: Option<String>,
    /// Status der ganzen Antwort (bei gelöschten Einträgen im Sync-Report 404).
    pub status: Option<u16>,
    pub can_write: bool,
    /// Server hat current-user-privilege-set geliefert.
    pub privileges_known: bool,
}

fn child<'a>(n: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    n.children().find(|c| c.is_element() && c.tag_name().name() == name)
}

fn text(n: Node) -> String {
    n.descendants().filter(|d| d.is_text()).map(|d| d.text().unwrap_or("")).collect::<String>().trim().to_string()
}

fn href_in(n: Node) -> Option<String> {
    child(n, "href").map(text).filter(|s| !s.is_empty())
}

fn status_code(s: &str) -> Option<u16> {
    s.split_whitespace().nth(1)?.parse().ok()
}

pub fn multistatus(body: &str) -> Result<(Vec<Resp>, Option<String>), String> {
    let doc = Document::parse(body).map_err(|e| format!("Ungültige Serverantwort: {e}"))?;
    let root = doc.root_element();
    let mut out = Vec::new();
    for r in root.children().filter(|c| c.is_element() && c.tag_name().name() == "response") {
        let mut resp = Resp { href: href_in(r).unwrap_or_default(), ..Default::default() };
        resp.status = child(r, "status").and_then(|s| status_code(&text(s)));
        for ps in r.children().filter(|c| c.is_element() && c.tag_name().name() == "propstat") {
            let ok = child(ps, "status").and_then(|s| status_code(&text(s))).is_some_and(|c| (200..300).contains(&c));
            let Some(prop) = child(ps, "prop") else { continue };
            if !ok {
                continue;
            }
            for p in prop.children().filter(|c| c.is_element()) {
                let v = || Some(text(p)).filter(|s| !s.is_empty());
                match p.tag_name().name() {
                    "getetag" => resp.etag = v(),
                    "getctag" => resp.ctag = v(),
                    "sync-token" => resp.sync_token = v(),
                    "displayname" => resp.name = v(),
                    "calendar-color" => resp.color = v(),
                    "resourcetype" => resp.types = p.children().filter(|c| c.is_element()).map(|c| c.tag_name().name().to_string()).collect(),
                    "supported-calendar-component-set" => {
                        resp.comps = p.children().filter(|c| c.is_element()).filter_map(|c| c.attribute("name")).map(str::to_string).collect()
                    }
                    "current-user-principal" => resp.principal = href_in(p),
                    "calendar-home-set" => resp.calendar_home = href_in(p),
                    "addressbook-home-set" => resp.addressbook_home = href_in(p),
                    "calendar-data" | "address-data" => resp.data = Some(p.text().unwrap_or("").to_string()),
                    "current-user-privilege-set" => {
                        resp.privileges_known = true;
                        resp.can_write = p.descendants().any(|d| d.is_element() && matches!(d.tag_name().name(), "write" | "write-content" | "all"))
                    }
                    _ => {}
                }
            }
        }
        out.push(resp);
    }
    let token = child(root, "sync-token").map(text).filter(|s| !s.is_empty());
    Ok((out, token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_collections_and_skips_404_props() {
        let body = r#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:cs="http://calendarserver.org/ns/" xmlns:x="http://apple.com/ns/ical/">
 <d:response><d:href>/cal/tobi/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/cal/tobi/privat/</d:href>
  <d:propstat><d:prop><d:displayname>Privat &amp; Familie</d:displayname><d:resourcetype><d:collection/><c:calendar/></d:resourcetype>
   <cs:getctag>"42"</cs:getctag><x:calendar-color>#FF0000</x:calendar-color>
   <c:supported-calendar-component-set><c:comp name="VEVENT"/><c:comp name="VTODO"/></c:supported-calendar-component-set>
   <d:current-user-privilege-set><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege></d:current-user-privilege-set>
  </d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
  <d:propstat><d:prop><d:sync-token/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
</d:multistatus>"#;
        let (r, _) = multistatus(body).unwrap();
        assert_eq!(r.len(), 2);
        let c = &r[1];
        assert_eq!(c.name.as_deref(), Some("Privat & Familie"));
        assert_eq!(c.types, ["collection", "calendar"]);
        assert_eq!(c.comps, ["VEVENT", "VTODO"]);
        assert_eq!(c.ctag.as_deref(), Some("\"42\""));
        assert!(c.can_write);
        assert_eq!(c.sync_token, None);
    }

    #[test]
    fn parses_principal_homes_and_data() {
        let body = r#"<multistatus xmlns="DAV:"><response><href>/p/</href><propstat><prop>
<current-user-principal><href>/principals/tobi/</href></current-user-principal>
<calendar-home-set xmlns="urn:ietf:params:xml:ns:caldav"><href xmlns="DAV:">/cal/tobi/</href></calendar-home-set>
<getetag>"e1"</getetag><calendar-data xmlns="urn:ietf:params:xml:ns:caldav">BEGIN:VCALENDAR
END:VCALENDAR
</calendar-data></prop><status>HTTP/1.1 200 OK</status></propstat></response>
<response><href>/cal/x.ics</href><status>HTTP/1.1 404 Not Found</status></response>
<sync-token>http://x/sync/7</sync-token></multistatus>"#;
        let (r, token) = multistatus(body).unwrap();
        assert_eq!(r[0].principal.as_deref(), Some("/principals/tobi/"));
        assert_eq!(r[0].calendar_home.as_deref(), Some("/cal/tobi/"));
        assert!(r[0].data.as_deref().unwrap().starts_with("BEGIN:VCALENDAR\n"));
        assert_eq!(r[1].status, Some(404));
        assert_eq!(token.as_deref(), Some("http://x/sync/7"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(multistatus("<nope").is_err());
    }
}
