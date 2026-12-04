import { describe, expect, it } from "vitest";
import { forwardKey, isPaletteKey } from "./shortcuts";

const k = (key: string, o: Partial<{ code: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean }> = {}) =>
  ({ key, code: o.code ?? "", ctrlKey: !!o.ctrlKey, metaKey: !!o.metaKey, altKey: !!o.altKey });

describe("Tastenkürzel", () => {
  it("erkennt Strg+K und Cmd+K, auch groß und bei anderer Belegung", () => {
    expect(isPaletteKey(k("k", { ctrlKey: true }))).toBe(true);
    expect(isPaletteKey(k("K", { ctrlKey: true }))).toBe(true);
    expect(isPaletteKey(k("k", { metaKey: true }))).toBe(true);
    expect(isPaletteKey(k("л", { ctrlKey: true, code: "KeyK" }))).toBe(true);
    expect(isPaletteKey(k("k"))).toBe(false);
    expect(isPaletteKey(k("k", { ctrlKey: true, altKey: true }))).toBe(false);
  });

  it("reicht aus dem Mailrahmen Kürzel und Esc weiter, Kopieren nicht", () => {
    expect(forwardKey(k("k", { ctrlKey: true }))).toBe(true);
    expect(forwardKey(k("p", { ctrlKey: true }))).toBe(true);
    expect(forwardKey(k("Escape"))).toBe(true);
    expect(forwardKey(k("c", { ctrlKey: true }))).toBe(false);
    expect(forwardKey(k("a", { ctrlKey: true }))).toBe(false);
    expect(forwardKey(k("Control", { ctrlKey: true }))).toBe(false);
    expect(forwardKey(k("x"))).toBe(false);
  });
});
