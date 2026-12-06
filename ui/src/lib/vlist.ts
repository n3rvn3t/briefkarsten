// Virtuelle Mailliste: Nur die Zeilen im sichtbaren Bereich (plus Puffer) stehen im DOM.
// Die Liste wird in Blöcke zu je BLOCK Einträgen geteilt. Gerenderte Blöcke werden
// gemessen; für die übrigen steht ein Platzhalter mit gemessener oder geschätzter Höhe.
// So bleibt der Speicherbedarf gleich, egal ob ein Ordner 200 oder 50.000 Mails hat,
// und unterschiedlich hohe Zeilen (Gruppenköpfe, Vorschau, Wiedervorlage) stören nicht.

export const BLOCK = 25;
/** Geschätzte Höhe eines Eintrags, bis die ersten Blöcke gemessen sind. */
export const FALLBACK_ITEM_HEIGHT = 64;

export function chunk<T>(items: T[], size = BLOCK): T[][] {
  const out: T[][] = [];
  for (let i = 0; i < items.length; i += size) out.push(items.slice(i, i + size));
  return out;
}

/** Durchschnittliche Höhe je Eintrag aus den gemessenen Blöcken. */
export function averageItemHeight(counts: number[], heights: Record<number, number>): number {
  let h = 0;
  let n = 0;
  for (const [i, v] of Object.entries(heights)) {
    const c = counts[+i];
    if (c && v > 0) {
      h += v;
      n += c;
    }
  }
  return n ? h / n : FALLBACK_ITEM_HEIGHT;
}

export interface VWindow {
  /** Erster und letzter gerenderter Block (einschließlich); bei leerer Liste first > last. */
  first: number;
  last: number;
  /** Höhe der Platzhalter oberhalb und unterhalb der gerenderten Blöcke. */
  top: number;
  bottom: number;
}

/**
 * Welche Blöcke sind sichtbar? `scroll` ist die Position relativ zum Anfang der Zeilen,
 * `view` die sichtbare Höhe, `overscan` der Puffer in Pixeln über und unter dem Sichtbaren.
 */
export function visibleWindow(counts: number[], heights: Record<number, number>, scroll: number, view: number, overscan = 600): VWindow {
  const avg = averageItemHeight(counts, heights);
  const size = (i: number) => heights[i] ?? counts[i] * avg;
  const from = Math.max(0, scroll - overscan);
  const to = Math.max(0, scroll) + view + overscan;
  let y = 0;
  let first = -1;
  let last = -1;
  let top = 0;
  for (let i = 0; i < counts.length; i++) {
    const h = size(i);
    if (first < 0 && y + h > from) {
      first = i;
      top = y;
    }
    if (first >= 0 && y < to) last = i;
    y += h;
  }
  if (first < 0) {
    // Hinter dem Ende (z. B. nachdem die Liste kürzer wurde): die letzten Blöcke zeigen.
    if (!counts.length) return { first: 0, last: -1, top: 0, bottom: 0 };
    first = Math.max(0, counts.length - 2);
    last = counts.length - 1;
    top = 0;
    for (let i = 0; i < first; i++) top += size(i);
  }
  let bottom = 0;
  for (let i = last + 1; i < counts.length; i++) bottom += size(i);
  return { first, last, top, bottom };
}

/** Abstand des Blocks `b` vom Anfang der Zeilen. */
export function blockOffset(counts: number[], heights: Record<number, number>, b: number): number {
  const avg = averageItemHeight(counts, heights);
  let y = 0;
  for (let i = 0; i < b && i < counts.length; i++) y += heights[i] ?? counts[i] * avg;
  return y;
}
