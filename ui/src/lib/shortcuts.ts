// Tastenkürzel, die an mehreren Stellen gebraucht werden.

type Keys = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "metaKey" | "altKey">;

/** Strg+F oder Strg+K (Cmd+F, Cmd+K): Suchfeld mit Befehlen. Auch bei Tastaturbelegungen,
 *  deren Tasten kein „f“ oder „k“ liefern. */
export function isSearchKey(e: Keys): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return false;
  const k = e.key.toLowerCase();
  return k === "k" || k === "f" || e.code === "KeyK" || e.code === "KeyF";
}

/** Tasten, die aus dem Mailrahmen an das App-Fenster weitergereicht werden: Kürzel mit Strg/Cmd und Esc. */
export function forwardKey(e: Keys): boolean {
  if (e.key === "Escape") return true;
  if (!(e.ctrlKey || e.metaKey)) return false;
  // Kopieren und Alles markieren bleiben im Mailtext.
  return !["c", "a", "Control", "Meta", "Shift", "Alt"].includes(e.key.length === 1 ? e.key.toLowerCase() : e.key);
}
