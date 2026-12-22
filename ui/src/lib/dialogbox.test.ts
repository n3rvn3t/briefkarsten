import { describe, expect, it } from "vitest";
import { clampOffset, resizeBox } from "./dialogbox";

describe("Einstellungsfenster verschieben", () => {
  const box = { w: 800, h: 600 }, view = { w: 1200, h: 800 };
  it("lässt kleine Verschiebungen zu", () => {
    expect(clampOffset({ x: 50, y: -20 }, box, view)).toEqual({ x: 50, y: -20 });
  });
  it("hält die Kopfzeile im Bild", () => {
    // Mittig sitzt das Fenster 100 Pixel unter dem oberen Rand.
    expect(clampOffset({ x: 0, y: -500 }, box, view).y).toBe(-100);
    expect(clampOffset({ x: 0, y: 5000 }, box, view).y).toBe(800 - 80 - 100);
    expect(clampOffset({ x: -5000, y: 0 }, box, view).x).toBe(80 - 800 - 200);
    expect(clampOffset({ x: 5000, y: 0 }, box, view).x).toBe(1200 - 80 - 200);
  });
});

describe("Einstellungsfenster in der Größe ändern", () => {
  const start = { pos: { x: 0, y: 0 }, size: { w: 800, h: 600 } };
  const min = { w: 560, h: 360 }, max = { w: 1800, h: 1000 };
  // Linke und rechte Kante eines mittig sitzenden Fensters (Mitte bei 0).
  const edges = (r: { pos: { x: number; y: number }; size: { w: number; h: number } }) =>
    ({ left: r.pos.x - r.size.w / 2, right: r.pos.x + r.size.w / 2, top: r.pos.y - r.size.h / 2, bottom: r.pos.y + r.size.h / 2 });
  it("unten rechts: links und oben bleiben stehen", () => {
    const r = resizeBox(start, { x: 1, y: 1 }, 100, 40, min, max);
    expect(r.size).toEqual({ w: 900, h: 640 });
    expect(edges(r).left).toBe(edges(start).left);
    expect(edges(r).top).toBe(edges(start).top);
  });
  it("linker Rand: rechts bleibt stehen, Höhe unverändert", () => {
    const r = resizeBox(start, { x: -1, y: 0 }, -60, 30, min, max);
    expect(r.size).toEqual({ w: 860, h: 600 });
    expect(edges(r).right).toBe(edges(start).right);
    expect(r.pos.y).toBe(0);
  });
  it("oberer Rand: unten bleibt stehen", () => {
    const r = resizeBox(start, { x: 0, y: -1 }, 0, 50, min, max);
    expect(r.size.h).toBe(550);
    expect(edges(r).bottom).toBe(edges(start).bottom);
  });
  it("hält Mindestgröße ein, ohne die Gegenseite zu verschieben", () => {
    const r = resizeBox(start, { x: 1, y: 0 }, -1000, 0, min, max);
    expect(r.size.w).toBe(560);
    expect(edges(r).left).toBe(edges(start).left);
  });
});
