# Mailwerk

Schlanker Open-Source-Mailclient für Linux und Windows mit Outlook-artiger
Oberfläche und automatischen Absender-Avataren (Favicons). Geplant: IMAP,
POP3, SMTP und Microsoft OAuth2. Aufbau und Fahrplan: [ARCHITECTURE.md](ARCHITECTURE.md).

> Stand: Grundgerüst. Die Oberfläche läuft mit Demo-Daten, die Protokolle folgen.

## Voraussetzungen

- Rust (stable) und Node.js 20+
- Linux: `libwebkit2gtk-4.1-dev build-essential libssl-dev librsvg2-dev libayatana-appindicator3-dev`
- Windows: WebView2 (bei Windows 10/11 vorinstalliert) und die MSVC-Build-Tools

## Starten

```sh
cd ui
npm install
npm run tauri dev        # App mit Hot-Reload
npm run tauri build      # Installer (deb/AppImage bzw. msi/exe)
npm run dev              # nur Oberfläche im Browser, mit Mock-Daten
```

Tests: `cargo test --workspace`

## Lizenz

MIT OR Apache-2.0
