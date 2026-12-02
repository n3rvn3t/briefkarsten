// Updates: Prüfung beim Start und alle 12 Stunden, je nach Einstellung
// nur Hinweis oder automatische Installation. Die Signatur prüft das Backend.

import * as api from "./api";
import type { UpdateInfo } from "./types";

export type UpdateMode = "off" | "notify" | "auto";
export const UPDATE_MODES: { id: UpdateMode; label: string }[] = [
  { id: "off", label: "Aus" },
  { id: "notify", label: "Benachrichtigen" },
  { id: "auto", label: "Automatisch" },
];

export const CHECK_EVERY = 12 * 60 * 60 * 1000;

export const update = $state({
  info: null as UpdateInfo | null,
  checking: false,
  installing: false,
  /** Heruntergeladen in Prozent, `null` = Größe unbekannt. */
  percent: null as number | null,
  error: null as string | null,
  /** Mit „Später“ ausgeblendete Version (bis zum nächsten Start). */
  dismissed: null as string | null,
  /** Ergebnis der letzten Prüfung von Hand, für die Einstellungen. */
  lastResult: null as string | null,
});

export function isUpdateMode(x: unknown): x is UpdateMode {
  return x === "off" || x === "notify" || x === "auto";
}

/** Soll jetzt ohne Nachfrage installiert werden? Nicht während eine Mail geschrieben wird. */
export function shouldAutoInstall(mode: UpdateMode, info: UpdateInfo | null, busy: boolean): boolean {
  return mode === "auto" && !!info?.canInstall && !busy;
}

/** Hinweisleiste zeigen? Bei „Automatisch“ nur, wenn sich diese Installation nicht selbst aktualisieren kann. */
export function showBanner(mode: UpdateMode, info: UpdateInfo | null, dismissed: string | null): boolean {
  if (!info || mode === "off" || dismissed === info.version) return false;
  return mode === "notify" || !info.canInstall;
}

export async function checkForUpdate(manual = false) {
  if (update.checking || update.installing) return;
  update.checking = true;
  update.error = null;
  try {
    update.info = await api.checkUpdate();
    if (manual) {
      update.dismissed = null;
      update.lastResult = update.info ? `Version ${update.info.version} ist verfügbar.` : "Briefkarsten ist auf dem neuesten Stand.";
    }
  } catch (e) {
    if (manual) update.lastResult = String(e);
  } finally {
    update.checking = false;
  }
}

export async function installUpdate() {
  if (update.installing) return;
  update.installing = true;
  update.error = null;
  update.percent = null;
  const stop = await api.on<{ done: number; total: number | null }>("update://progress", (p) => {
    update.percent = p.total ? Math.min(100, Math.round((p.done / p.total) * 100)) : null;
  });
  try {
    // Bei Erfolg startet die App neu, dieser Aufruf kehrt dann nicht zurück.
    await api.installUpdate();
  } catch (e) {
    update.error = String(e);
  } finally {
    stop();
    update.installing = false;
  }
}
