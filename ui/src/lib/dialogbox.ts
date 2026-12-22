// Lage und Größe des Einstellungsfensters: verschiebbar und in der Größe änderbar,
// gemerkt bis zum Neustart der App.

export interface Offset { x: number; y: number }
export interface Size { w: number; h: number }

export const settingsBox: { pos: Offset; size: Size | null } = { pos: { x: 0, y: 0 }, size: null };

/** So viel vom Fenster bleibt mindestens im Bild, damit man es wieder greifen kann. */
const KEEP = 80;

/**
 * Verschiebung eines mittig sitzenden Fensters begrenzen: Die Kopfzeile bleibt oben im
 * Bild, links, rechts und unten mindestens KEEP Pixel.
 */
export function clampOffset(p: Offset, box: Size, view: Size): Offset {
  const left = (view.w - box.w) / 2, top = (view.h - box.h) / 2;
  const x = Math.min(Math.max(p.x, KEEP - box.w - left), view.w - KEEP - left);
  const y = Math.min(Math.max(p.y, -top), view.h - KEEP - top);
  return { x: Math.round(x), y: Math.round(y) };
}

/** Rand oder Ecke, an der gezogen wird: −1 links/oben, 1 rechts/unten, 0 unverändert. */
export interface Edge { x: -1 | 0 | 1; y: -1 | 0 | 1 }

/**
 * Größe ändern wie bei einem normalen Fenster: Nur der gezogene Rand (oder die Ecke) bewegt
 * sich, die Gegenseite bleibt stehen. Das Fenster sitzt mittig und wird mit `pos` verschoben;
 * wächst es um d, wandert seine Mitte um d/2, deshalb verschiebt sich `pos` um die Hälfte.
 */
export function resizeBox(start: { pos: Offset; size: Size }, edge: Edge, dx: number, dy: number, min: Size, max: Size): { pos: Offset; size: Size } {
  const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), Math.max(lo, hi));
  const w = clamp(start.size.w + edge.x * dx, min.w, max.w);
  const h = clamp(start.size.h + edge.y * dy, min.h, max.h);
  return {
    size: { w: Math.round(w), h: Math.round(h) },
    pos: { x: Math.round(start.pos.x + (edge.x * (w - start.size.w)) / 2), y: Math.round(start.pos.y + (edge.y * (h - start.size.h)) / 2) },
  };
}
