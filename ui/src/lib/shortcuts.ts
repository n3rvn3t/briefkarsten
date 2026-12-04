// Tastenkürzel, die an mehreren Stellen gebraucht werden.

type Keys = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "metaKey" | "altKey">;

/** Strg+K (Cmd+K): Befehlspalette. Auch bei Tastaturbelegungen, deren K-Taste kein „k“ liefert. */
export function isPaletteKey(e: Keys): boolean {
  return (e.ctrlKey || e.metaKey) && !e.altKey && (e.key.toLowerCase() === "k" || e.code === "KeyK");
}

/** Tasten, die aus dem Mailrahmen an das App-Fenster weitergereicht werden: Kürzel mit Strg/Cmd und Esc. */
export function forwardKey(e: Keys): boolean {
  if (e.key === "Escape") return true;
  if (!(e.ctrlKey || e.metaKey)) return false;
  // Kopieren und Alles markieren bleiben im Mailtext.
  return !["c", "a", "Control", "Meta", "Shift", "Alt"].includes(e.key.length === 1 ? e.key.toLowerCase() : e.key);
}
