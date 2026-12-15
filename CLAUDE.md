# Hinweise für Claude

## Doku immer mitpflegen

Jede Änderung am Code bringt im selben Pull Request die Doku auf den neuen Stand,
ohne dass jemand danach fragen muss:

- `README.md`: Funktionsliste, Download-Knöpfe (Versionsnummer nur bei fertigen Releases anheben, nicht bei Vorabversionen wie `0.3.6-RC1`), Sicherheit.
- `ROADMAP.md`: Erledigtes in die Stand-Tabelle, Neues unter „Als Nächstes“ oder „Später“.
- `ARCHITECTURE.md`: Crates, Datenfluss, Sicherheit, Menüs, Darstellung.
- `docs/ANLEITUNG.md` (Bedienung) und `docs/ENTWICKLUNG.md` (Bauen, Releases, Tests).

Nur beschreiben, was wirklich im Code steht. Geplantes als geplant kennzeichnen.

## Sprache

Doku, Oberfläche, Commit-Nachrichten und Release-Notizen auf Deutsch, in ganzen Sätzen.

## Prüfen vor dem Push

```sh
npm --prefix ui run check
npm --prefix ui test
cargo check --workspace
```

## Releases

Version in `Cargo.toml`, `src-tauri/tauri.conf.json`, `ui/package.json` (plus Lockfiles)
und `packaging/arch/PKGBUILD` anheben, bei fertigen Releases dazu die Download-Knöpfe in der README.
Vorabversionen tragen einen Bindestrich (`0.3.3-RC1`) und werden nicht per Auto-Update verteilt.
Releases nur nach Freigabe durch den Maintainer.
