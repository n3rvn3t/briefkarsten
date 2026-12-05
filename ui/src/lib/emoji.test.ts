import { describe, expect, it } from "vitest";
import { EMOJI_GROUPS, pushRecent, RECENT_MAX } from "./emoji";
import { TEXT_COLORS } from "./compose";

describe("Emoji-Auswahl", () => {
  it("hat Gruppen ohne doppelte Einträge, jedes Emoji ein Zeichen", () => {
    const seg = new Intl.Segmenter("de", { granularity: "grapheme" });
    for (const g of EMOJI_GROUPS) {
      expect(g.items.length).toBeGreaterThan(30);
      expect(new Set(g.items).size).toBe(g.items.length);
      for (const e of g.items) expect(Array.from(seg.segment(e)).length).toBe(1);
    }
  });

  it("merkt die zuletzt benutzten vorne, ohne Doppelte und begrenzt", () => {
    expect(pushRecent(["😀", "👍"], "👍")).toEqual(["👍", "😀"]);
    const many = Array.from({ length: 40 }, (_, i) => String(i));
    expect(pushRecent(many, "🎉")).toHaveLength(RECENT_MAX);
  });
});

describe("Schriftfarben", () => {
  it("bietet 16 verschiedene Standardfarben", () => {
    expect(TEXT_COLORS).toHaveLength(16);
    expect(new Set(TEXT_COLORS).size).toBe(16);
    expect(TEXT_COLORS.every((c) => /^#[0-9a-f]{6}$/.test(c))).toBe(true);
  });
});
