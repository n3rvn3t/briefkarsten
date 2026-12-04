// Zustand der Statusanzeige neben der Suche (reine Logik, getestet in syncstatus.test.ts).

/** Ladestand eines Ordners (Ereignis „mail://progress“). */
export interface LoadProgress { account_id: string; folder: string; done: number; total: number }

/** Stand eines Kontos: läuft gerade ein Abgleich, letzter Fehler, Zeit des letzten Abgleichs. */
export interface AcctSync { running: boolean; error: string | null; at: number | null; runError: string | null }

export type Overall = "ok" | "sync" | "error";

const blank = (): AcctSync => ({ running: false, error: null, at: null, runError: null });

/** Abgleich beginnt oder endet. Fehler während des Laufs bleiben danach stehen, sonst ist der Fehler weg. */
export function onSync(info: Record<string, AcctSync>, account: string, running: boolean, now = Date.now()): Record<string, AcctSync> {
  const s = { ...(info[account] ?? blank()) };
  if (running) { s.running = true; s.runError = null; }
  else { s.running = false; s.at = now; s.error = s.runError; s.runError = null; }
  return { ...info, [account]: s };
}

/** Fehler eines Kontos (Ereignis „mail://error“). */
export function onError(info: Record<string, AcctSync>, account: string, message: string): Record<string, AcctSync> {
  const s = { ...(info[account] ?? blank()) };
  s.error = message;
  if (s.running) s.runError = message;
  return { ...info, [account]: s };
}

/** Gesamtzustand: Fehler vor laufendem Abgleich vor „alles aktuell“. */
export function syncOverall(ids: string[], info: Record<string, AcctSync>, loading: LoadProgress[]): Overall {
  if (ids.some((id) => info[id]?.error)) return "error";
  if (loading.length || ids.some((id) => info[id]?.running)) return "sync";
  return "ok";
}
