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
