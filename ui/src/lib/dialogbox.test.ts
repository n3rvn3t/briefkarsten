import { describe, expect, it } from "vitest";
import { clampOffset } from "./dialogbox";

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
