// Beenden mit Rückfrage, wie in Outlook: Offene Mail-Editoren werden vorher als Entwurf
// gespeichert, und liegen Mails im Postausgang oder sind Editoren offen, fragt die App
// „Trotzdem beenden“ oder „Nicht beenden“. Mit Mails im Postausgang beendet sie sich nach
// QUIT_COUNTDOWN Sekunden von selbst, falls niemand antwortet.
import { inTauri } from "./api";

/** Sekunden bis zum selbständigen Beenden, wenn noch Mails im Postausgang liegen. */
export const QUIT_COUNTDOWN = 20;

/** So lange wartet das Hauptfenster höchstens auf losgelöste Editor-Fenster beim Speichern. */
const DETACHED_TIMEOUT = 5000;

type Saver = () => Promise<void>;
const savers = new Set<Saver>();

/** Ein Editor meldet sich an (beim Öffnen) und gibt eine Abmeldung zurück (beim Schließen). */
export function registerComposer(save: Saver): () => void {
  savers.add(save);
  return () => savers.delete(save);
}

/** Offene Editoren in diesem Fenster. */
export const openComposerCount = () => savers.size;

/** Alle Editoren dieses Fensters als Entwurf speichern; Fehler einzelner halten nichts auf. */
export async function saveOpenComposers(): Promise<void> {
  await Promise.allSettled([...savers].map((s) => s()));
}

/** Text der Rückfrage; `null`, wenn ohne Frage beendet werden kann. */
export function quitQuestion(editors: number, outbox: number): { lines: string[]; countdown: boolean } | null {
  if (editors <= 0 && outbox <= 0) return null;
  const lines: string[] = [];
  if (outbox > 0) {
    lines.push(outbox === 1
      ? "Im Postausgang liegt noch 1 Nachricht, die nicht gesendet wurde."
      : `Im Postausgang liegen noch ${outbox} Nachrichten, die nicht gesendet wurden.`);
  }
  if (editors > 0) {
    lines.push(editors === 1
      ? "Eine Nachricht ist noch zum Schreiben geöffnet. Sie wurde als Entwurf gespeichert."
      : `${editors} Nachrichten sind noch zum Schreiben geöffnet. Sie wurden als Entwurf gespeichert.`);
  }
  return { lines, countdown: outbox > 0 };
}

// ---------------------------------------------------------------------------------------------
// Losgelöste Editor-Fenster (eigene WebViews): über Ereignisse ansprechen.

const SAVE_REQUEST = "bk://save-drafts";
const SAVED = "bk://drafts-saved";

/** Kennungen der offenen Editor-Fenster. */
export async function detachedComposers(): Promise<string[]> {
  if (!inTauri) return [];
  const { getAllWebviewWindows } = await import("@tauri-apps/api/webviewWindow");
  return (await getAllWebviewWindows()).map((w) => w.label).filter((l) => l.startsWith("compose-"));
}

/** Die Editor-Fenster bitten, ihren Entwurf zu speichern, und auf die Antworten warten. */
export async function saveDetached(labels: string[]): Promise<void> {
  if (!inTauri || !labels.length) return;
  const { emit, listen } = await import("@tauri-apps/api/event");
  const open = new Set(labels);
  let stop: (() => void) | undefined;
  await new Promise<void>((resolve) => {
    const timer = setTimeout(resolve, DETACHED_TIMEOUT);
    void listen<string>(SAVED, (e) => {
      open.delete(e.payload);
      if (!open.size) { clearTimeout(timer); resolve(); }
    }).then((un) => { stop = un; return emit(SAVE_REQUEST); });
  });
  stop?.();
}

/** Im Editor-Fenster: auf die Bitte zum Speichern hören. */
export async function answerSaveRequests(label: string, save: Saver): Promise<() => void> {
  if (!inTauri) return () => {};
  const { emit, listen } = await import("@tauri-apps/api/event");
  return listen(SAVE_REQUEST, async () => {
    await save().catch(() => {});
    await emit(SAVED, label);
  });
}
