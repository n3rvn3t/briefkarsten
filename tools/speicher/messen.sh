#!/bin/bash
# Speicher von Briefkarsten messen (Linux, WebKitGTK). Aufbau siehe README.md.
# Aufruf: messen.sh <Programm> <setup|run|empty> <ergebnis.json> <HOME-Ordner>
# Braucht: Xvfb, dbus-run-session, gnome-keyring, tauri-driver (cargo install tauri-driver), WebKitWebDriver, node.
DIR=$(cd "$(dirname "$0")" && pwd)
export HOME=$4; mkdir -p "$HOME"
export DISPLAY=:99
pkill -9 -x "$(basename "$1" | cut -c1-15)"; pkill -9 -f WebKitWebProcess; pkill -9 -f WebKitNetworkProcess
pgrep Xvfb >/dev/null || (Xvfb :99 -screen 0 1600x1000x24 >/dev/null 2>&1 &); sleep 1
exec dbus-run-session -- bash -c '
  echo -n pw | gnome-keyring-daemon --unlock --components=secrets >/dev/null 2>&1
  tauri-driver --port 4444 >/tmp/tauri-driver.log 2>&1 & TD=$!
  sleep 2
  node "$3/messen.mjs" "$0" "$1" "$2"
  kill $TD; sleep 2; pkill -f WebKitWebDriver; pkill -9 -x "$(basename "$0" | cut -c1-15)"; true' "$1" "$2" "$3" "$DIR"
