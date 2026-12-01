import { describe, expect, it } from "vitest";
import { categoriesOf, cleanCategories, DEFAULT_CATEGORIES, hasCategory, keywordFor } from "./categories";

describe("keywordFor", () => {
  it("makes valid IMAP atoms", () => {
    expect(keywordFor("Projekt Müller")).toBe("projekt_mueller");
    expect(keywordFor("Straße (alt)*")).toBe("strasse_alt");
    expect(keywordFor("Café")).toBe("cafe");
    expect(keywordFor("🙂")).toBe("kategorie");
  });
  it("avoids taken keywords", () => {
    expect(keywordFor("Arbeit", ["arbeit", "Arbeit_2"])).toBe("arbeit_3");
  });
});

describe("categoriesOf", () => {
  it("matches case-insensitively in settings order", () => {
    const got = categoriesOf(["$Label4", "projekt", "$label1"], DEFAULT_CATEGORIES);
    expect(got.map((c) => c.name)).toEqual(["Wichtig", "Zu erledigen"]);
    expect(categoriesOf(undefined, DEFAULT_CATEGORIES)).toEqual([]);
    expect(hasCategory(["$LABEL2"], DEFAULT_CATEGORIES[1])).toBe(true);
  });
});

describe("cleanCategories", () => {
  it("falls back to defaults and drops invalid entries", () => {
    expect(cleanCategories(undefined)).toHaveLength(5);
    const got = cleanCategories([
      { keyword: "ok", name: "OK", color: "#123456" },
      { keyword: "OK", name: "doppelt", color: "#123456" },
      { keyword: "mit leer", name: "x", color: "#123456" },
      { keyword: "\\Seen", name: "x", color: "#123456" },
      { keyword: "farbe", name: "F", color: "red" },
    ]);
    expect(got.map((c) => c.keyword)).toEqual(["ok", "farbe"]);
    expect(got[1].color).toBe("#69797e");
  });
});
