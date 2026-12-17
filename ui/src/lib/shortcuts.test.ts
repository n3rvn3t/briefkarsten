import { describe, expect, it } from "vitest";
import { forwardKey, isSearchKey } from "./shortcuts";

const k = (key: string, o: Partial<{ code: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean }> = {}) =>
  ({ key, code: o.code ?? "", ctrlKey: !!o.ctrlKey, metaKey: !!o.metaKey, altKey: !!o.altKey });

describe("Tastenkürzel", () => {
  it("erkennt Strg+F, Strg+K und Cmd+K, auch groß und bei anderer Belegung", () => {
    expect(isSearchKey(k("f", { ctrlKey: true }))).toBe(true);
    expect(isSearchKey(k("а", { ctrlKey: true, code: "KeyF" }))).toBe(true);
    expect(isSearchKey(k("g", { ctrlKey: true }))).toBe(false);
    expect(isSearchKey(k("k", { ctrlKey: true }))).toBe(true);
    expect(isSearchKey(k("K", { ctrlKey: true }))).toBe(true);
    expect(isSearchKey(k("k", { metaKey: true }))).toBe(true);
    expect(isSearchKey(k("л", { ctrlKey: true, code: "KeyK" }))).toBe(true);
    expect(isSearchKey(k("k"))).toBe(false);
    expect(isSearchKey(k("k", { ctrlKey: true, altKey: true }))).toBe(false);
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
