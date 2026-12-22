import { describe, expect, it } from "vitest";
import { contrast, onColor, textColor } from "./accent";
import { ACCENTS } from "./settings.svelte";

describe("Akzentfarbe", () => {
  it("setzt auf helle Farben dunkle Schrift", () => {
    expect(onColor("#ffd400")).toBe("#14131f");
    expect(onColor("#4338a8")).toBe("#ffffff");
  });
  it("bleibt in jeder Vorgabe und auch bei Gelb und Weiß lesbar", () => {
    for (const c of [...ACCENTS.map((a) => a.color), "#ffd400", "#ffffff", "#00ff88"]) {
      expect(contrast(onColor(c), c)).toBeGreaterThanOrEqual(4);
      expect(contrast(textColor(c), "#ffffff")).toBeGreaterThanOrEqual(5.2);
    }
  });
});
