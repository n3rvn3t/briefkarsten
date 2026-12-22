// Zustand der Statuszeile in der Ordnerleiste (reine Logik, getestet in syncstatus.test.ts).
//
// Der Stand eines Kontos richtet sich nach dem letzten Ergebnis: Jede Antwort des Servers
// („mail://online“) löscht einen Fehler, jeder Fehler setzt ihn. Offline ist kein roter Fehler,
// sondern ein ruhiger grauer Zustand. Fehler einzelner Ordner färben das Konto nicht rot.

/** Ladestand eines Ordners (Ereignis „mail://progress“). */
export interface LoadProgress { account_id: string; folder: string; done: number; total: number }

/** Fehlerart aus dem Rust-Teil (siehe `engine/status.rs`). */
export type ErrorKind = "offline" | "timeout" | "auth" | "certificate" | "server" | "maybe_sent" | "other";

/** Ereignis „mail://error“. `folder` ist gesetzt, wenn nur ein Ordner betroffen ist. */
export interface SyncError { account_id: string; message: string; kind?: ErrorKind; folder?: string | null }

/** Stand eines Kontos. */
export interface AcctSync {
  running: boolean;
  /** Letzter Fehler des Kontos (nicht offline, nicht nur ein Ordner). */
  error: string | null;
  kind: ErrorKind | null;
  /** Server nicht erreichbar: Die Liste zeigt den lokalen Stand. */
  offline: boolean;
  /** Fehler einzelner Ordner (Pfad → Meldung), bis zum nächsten vollen Abgleich. */
  folders: Record<string, string>;
  /** Zeit des letzten Abgleichs. */
  at: number | null;
}

export type Overall = "ok" | "sync" | "offline" | "error";

const blank = (): AcctSync => ({ running: false, error: null, kind: null, offline: false, folders: {}, at: null });

/** Abgleich beginnt oder endet. Ein neuer voller Abgleich verwirft alte Ordnerfehler. */
export function onSync(info: Record<string, AcctSync>, account: string, running: boolean, now = Date.now()): Record<string, AcctSync> {
  const s = { ...(info[account] ?? blank()) };
  if (running) { s.running = true; s.folders = {}; }
  else { s.running = false; s.at = now; }
  return { ...info, [account]: s };
}

/** Fehler eines Kontos oder Ordners (Ereignis „mail://error“). */
export function onError(info: Record<string, AcctSync>, e: SyncError): Record<string, AcctSync> {
  const s = { ...(info[e.account_id] ?? blank()) };
  const kind = e.kind ?? "other";
  if (e.folder) s.folders = { ...s.folders, [e.folder]: e.message };
  else if (kind === "offline") { s.offline = true; s.error = null; s.kind = null; }
  else { s.error = e.message; s.kind = kind; }
  return { ...info, [e.account_id]: s };
}

/** Der Server hat geantwortet (Ereignis „mail://online“): Fehler und „offline“ sind erledigt. */
export function onOnline(info: Record<string, AcctSync>, account: string, now = Date.now()): Record<string, AcctSync> {
  const s = { ...(info[account] ?? blank()) };
  s.error = null; s.kind = null; s.offline = false; s.at = now;
  return { ...info, [account]: s };
}

/** Gesamtzustand: Fehler vor laufendem Abgleich vor „offline“ vor „alles aktuell“. */
export function syncOverall(ids: string[], info: Record<string, AcctSync>, loading: LoadProgress[]): Overall {
  if (ids.some((id) => info[id]?.error)) return "error";
  if (loading.length || ids.some((id) => info[id]?.running)) return "sync";
  if (ids.some((id) => info[id]?.offline)) return "offline";
  return "ok";
}

export const OFFLINE_NOTICE = "Keine Verbindung zum Server. Briefkarsten zeigt den lokalen Stand und gleicht ab, sobald das Netz zurück ist.";

/**
 * Welche Meldung soll für einen Fehler erscheinen? `null` heißt: nur die Statusanzeige ändern.
 * So kommt jede Meldung nur einmal, auch wenn der Abgleich alle paar Minuten erneut scheitert.
 * Muss vor `onError` mit dem alten Stand aufgerufen werden.
 */
export function noticeFor(info: Record<string, AcctSync>, ids: string[], e: SyncError): string | null {
  const kind = e.kind ?? "other";
  if (e.folder) return null;
  if (kind === "offline") return ids.some((id) => info[id]?.offline) ? null : OFFLINE_NOTICE;
  if (kind === "maybe_sent") return e.message;
  return info[e.account_id]?.error === e.message ? null : e.message;
}

/** Kurzer Text je Fehlerart für die Kontozeile im Statusfenster. */
export function kindLabel(kind: ErrorKind | null): string {
  switch (kind) {
    case "auth": return "Anmeldung abgelehnt";
    case "certificate": return "Zertifikat ungültig";
    case "timeout": return "Server antwortet nicht";
    case "server": return "Server meldet Fehler";
    case "maybe_sent": return "Möglicherweise gesendet";
    default: return "Fehler";
  }
}
