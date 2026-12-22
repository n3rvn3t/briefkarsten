// Listen per Maus, Finger oder Tastatur umsortieren (Spalten der Tabelle, Einträge der Menüs).

/** `id` vor `before` einordnen (`null` = ganz nach hinten). Unbekanntes lässt die Liste, wie sie ist. */
export function moveBefore<T>(list: readonly T[], id: string, before: string | null, idOf: (x: T) => string): T[] {
  const item = list.find((x) => idOf(x) === id);
  if (item === undefined || id === before) return [...list];
  const rest = list.filter((x) => idOf(x) !== id);
  const at = before === null ? rest.length : rest.findIndex((x) => idOf(x) === before);
  if (at < 0) return [...list];
  rest.splice(at, 0, item);
  return rest;
}

/** Ziel für Pfeil hoch oder runter: vor welchem Eintrag steht `ids[i]` danach? `undefined` = bleibt. */
export function arrowTarget(key: string, ids: readonly string[], i: number): string | null | undefined {
  if (key === "ArrowUp" && i > 0) return ids[i - 1];
  if (key === "ArrowDown" && i < ids.length - 1) return ids[i + 2] ?? null;
  return undefined;
}

/** Ziehen am Griff: `over` meldet laufend, vor welchem Eintrag losgelassen würde, `done` das Ergebnis
 *  (`undefined` bei Abbruch). Die Zeilen der Liste tragen `data-id`. */
export function dragRow(e: PointerEvent, list: HTMLElement | undefined, over: (before: string | null) => void, done: (before: string | null | undefined) => void) {
  e.preventDefault();
  (e.currentTarget as HTMLElement).focus();
  const at = (y: number) => {
    const row = [...(list?.querySelectorAll<HTMLElement>("li[data-id]") ?? [])].find((r) => { const b = r.getBoundingClientRect(); return y < b.top + b.height / 2; });
    return row?.dataset.id ?? null;
  };
  const move = (m: PointerEvent) => over(at(m.clientY));
  const end = (m: PointerEvent) => {
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", end);
    removeEventListener("pointercancel", end);
    done(m.type === "pointerup" ? at(m.clientY) : undefined);
  };
  addEventListener("pointermove", move);
  addEventListener("pointerup", end);
  addEventListener("pointercancel", end);
}
