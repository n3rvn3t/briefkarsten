//! Bettet OAuth-Client-IDs zur Build-Zeit ein, ohne sie ins Repository zu legen.
//!
//! Quellen, in dieser Reihenfolge:
//! 1. Umgebungsvariablen `BRIEFKARSTEN_GOOGLE_CLIENT_ID`, `BRIEFKARSTEN_GOOGLE_CLIENT_SECRET`,
//!    `BRIEFKARSTEN_MICROSOFT_CLIENT_ID` (z. B. als CI-Secrets),
//! 2. Dateien im Ordner `oauth/` der Workspace-Wurzel (per .gitignore ausgeschlossen):
//!    `google.json` so, wie die Google Cloud Console sie herunterlädt,
//!    `microsoft.json` mit `{ "client_id": "…" }` (optional `"tenant": "consumers"`).

use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../oauth");
    for v in ["BRIEFKARSTEN_GOOGLE_CLIENT_ID", "BRIEFKARSTEN_GOOGLE_CLIENT_SECRET", "BRIEFKARSTEN_MICROSOFT_CLIENT_ID", "BRIEFKARSTEN_MICROSOFT_TENANT"] {
        println!("cargo:rerun-if-env-changed={v}");
    }
    println!("cargo:rerun-if-changed={}", root.join("google.json").display());
    println!("cargo:rerun-if-changed={}", root.join("microsoft.json").display());

    let read = |name: &str| -> Option<serde_json::Value> {
        let text = std::fs::read_to_string(root.join(name)).ok()?;
        serde_json::from_str(&text).ok()
    };
    let set = |var: &str, value: Option<&str>| {
        if std::env::var(var).is_err() {
            if let Some(v) = value.filter(|v| !v.is_empty()) {
                println!("cargo:rustc-env={var}={v}");
            }
        }
    };

    if let Some(g) = read("google.json") {
        // Google-Format: { "installed": { "client_id": …, "client_secret": … } }
        let c = g.get("installed").or_else(|| g.get("web")).unwrap_or(&g);
        set("BRIEFKARSTEN_GOOGLE_CLIENT_ID", c.get("client_id").and_then(|v| v.as_str()));
        set("BRIEFKARSTEN_GOOGLE_CLIENT_SECRET", c.get("client_secret").and_then(|v| v.as_str()));
    }
    if let Some(m) = read("microsoft.json") {
        set("BRIEFKARSTEN_MICROSOFT_CLIENT_ID", m.get("client_id").and_then(|v| v.as_str()));
        // Optional: "tenant": "consumers", wenn die App nur private Konten zulässt.
        set("BRIEFKARSTEN_MICROSOFT_TENANT", m.get("tenant").and_then(|v| v.as_str()));
    }
}
