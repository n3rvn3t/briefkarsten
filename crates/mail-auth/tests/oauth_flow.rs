//! Kompletter Login-Ablauf gegen einen nachgebauten Anbieter:
//! „Browser“ ruft den Loopback-Redirect auf, Token-Endpunkt prüft PKCE.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use mail_auth::oauth::{self, pkce_challenge, OAuthConfig};
use mail_core::OAuthProvider;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Minimaler Token-Endpunkt: merkt sich die Formulardaten und antwortet mit JSON.
async fn token_server(expected_challenge: Arc<Mutex<String>>, seen: Arc<Mutex<Vec<String>>>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            let mut buf = vec![0u8; 16384];
            let n = s.read(&mut buf).await.unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
            seen.lock().unwrap().push(body.clone());
            let form: std::collections::HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes()).into_owned().collect();
            let (status, json) = match form.get("grant_type").map(String::as_str) {
                Some("authorization_code") if pkce_challenge(&form["code_verifier"]) == *expected_challenge.lock().unwrap() && form["code"] == "CODE123" => {
                    let id = URL_SAFE_NO_PAD.encode(br#"{"email":"tobi@gmail.com","name":"Tobi"}"#);
                    ("200 OK", format!(r#"{{"access_token":"AT1","expires_in":3599,"refresh_token":"RT1","id_token":"h.{id}.s"}}"#))
                }
                Some("refresh_token") if form["refresh_token"] == "RT1" => ("200 OK", r#"{"access_token":"AT2","expires_in":3599}"#.to_string()),
                _ => ("400 Bad Request", r#"{"error":"invalid_grant","error_description":"Bad Request"}"#.to_string()),
            };
            let resp = format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json}", json.len());
            s.write_all(resp.as_bytes()).await.unwrap();
        }
    });
    format!("http://{addr}/token")
}

async fn browser_get(url: &str) -> String {
    let u = url::Url::parse(url).unwrap();
    let mut s = tokio::net::TcpStream::connect((u.host_str().unwrap(), u.port().unwrap())).await.unwrap();
    let path = format!("{}?{}", u.path(), u.query().unwrap_or(""));
    s.write_all(format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn full_login_and_refresh() {
    let challenge = Arc::new(Mutex::new(String::new()));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let token_url = token_server(challenge.clone(), seen.clone()).await;
    let cfg = OAuthConfig {
        provider: OAuthProvider::Google,
        client_id: "cid".into(),
        client_secret: Some("csecret".into()),
        authorize_url: "https://auth.example/authorize".into(),
        token_url,
        scopes: vec!["https://mail.google.com/".into()],
        extra_params: vec![],
    };
    let pending = oauth::start_login(&cfg, None).await.unwrap();
    let q: std::collections::HashMap<String, String> = url::Url::parse(&pending.authorize_url).unwrap().query_pairs().into_owned().collect();
    *challenge.lock().unwrap() = q["code_challenge"].clone();
    let redirect = pending.redirect_uri().to_string();
    let state = q["state"].clone();

    // Der „Browser“: erst ein Favicon-Abruf (wird ignoriert), dann ein gefälschter
    // Redirect wäre abgelehnt worden; hier der echte.
    let browser = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let fav = browser_get(&format!("{redirect}favicon.ico")).await;
        assert!(fav.starts_with("HTTP/1.1 404"));
        browser_get(&format!("{redirect}?code=CODE123&state={state}")).await
    });
    let result = pending.finish(&cfg, Duration::from_secs(10)).await.unwrap();
    let page = browser.await.unwrap();
    assert!(page.contains("Anmeldung erfolgreich"));

    assert_eq!(result.tokens.access_token, "AT1");
    assert_eq!(result.tokens.refresh_token.as_deref(), Some("RT1"));
    assert_eq!(result.email.as_deref(), Some("tobi@gmail.com"));
    assert!(seen.lock().unwrap()[0].contains("client_secret=csecret"));

    let r = oauth::refresh(&cfg, "RT1").await.unwrap();
    assert_eq!(r.access_token, "AT2");
    assert_eq!(r.refresh_token.as_deref(), Some("RT1"), "altes Refresh-Token bleibt gültig");
    assert!(matches!(oauth::refresh(&cfg, "falsch").await, Err(mail_auth::AuthError::Revoked(_))));
}

#[tokio::test]
async fn wrong_state_is_rejected() {
    let cfg = OAuthConfig {
        provider: OAuthProvider::Microsoft,
        client_id: "cid".into(),
        client_secret: None,
        authorize_url: "https://auth.example/authorize".into(),
        token_url: "http://127.0.0.1:9/token".into(),
        scopes: vec![],
        extra_params: vec![],
    };
    let pending = oauth::start_login(&cfg, None).await.unwrap();
    let redirect = pending.redirect_uri().to_string();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        browser_get(&format!("{redirect}?code=X&state=gefaelscht")).await
    });
    let err = pending.finish(&cfg, Duration::from_secs(5)).await.unwrap_err();
    assert!(err.to_string().contains("state"), "{err}");
}
