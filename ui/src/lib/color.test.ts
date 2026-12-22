import { describe, expect, it } from "vitest";
import { hexToHsv, hsvToHex } from "./color";

describe("Farbauswahl", () => {
  it("rechnet Farbcodes hin und zurück", () => {
    for (const c of ["#000000", "#ffffff", "#c50f1f", "#2f9e44", "#808080", "#ff0000", "#00ffff"]) expect(Math.abs(parseInt(hsvToHex(hexToHsv(c)!).slice(1, 3), 16) - parseInt(c.slice(1, 3), 16))).toBeLessThan(3);
    expect(hsvToHex(hexToHsv("#0f0")!)).toBe("#00ff00");
  });
  it("lehnt Unsinn ab", () => {
    expect(hexToHsv("rot")).toBeNull();
    expect(hexToHsv("#12345")).toBeNull();
  });
});
