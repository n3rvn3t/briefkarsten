import { describe, expect, it } from "vitest";
import { DEFAULTS, accentColor, addNewItems, migrateAnimations } from "./settings.svelte";

describe("addNewItems", () => {
  it("fügt Archivieren einmal nach Löschen ein", () => {
    const r = addNewItems(["new", "reply", "delete", "sync"], ["new", "reply", "replyAll", "forward", "delete", "flag", "unread", "sync"]);
    expect(r).toEqual(["new", "reply", "delete", "archive", "sync"]);
  });
  it("lässt entfernte, schon bekannte Knöpfe weg", () => {
    const seen = ["new", "reply", "replyAll", "forward", "delete", "archive", "flag", "unread", "sync"];
    expect(addNewItems(["new", "delete"], seen)).toEqual(["new", "delete"]);
  });
});

describe("migrateAnimations", () => {
  it("übernimmt einen ausgeschalteten alten Schalter für beide Bereiche", () => {
    expect(migrateAnimations({ animations: false })).toEqual({ animMail: false, animFolders: false });
  });
  it("lässt eingeschaltete und neue Werte in Ruhe", () => {
    expect(migrateAnimations({ animations: true })).toEqual({});
    expect(migrateAnimations({ animations: false, animMail: true })).toEqual({ animMail: true, animFolders: false });
  });
});

describe("accentColor", () => {
  it("nimmt die Kontofarbe nur, wenn die Option an ist", () => {
    const s = { ...DEFAULTS, accent: "blue" as const, accountColors: { a: "green" as const }, accountAccent: false };
    expect(accentColor(s, "a")).toBe("#0f6cbd");
    expect(accentColor({ ...s, accountAccent: true }, "a")).toBe("#107c41");
    expect(accentColor({ ...s, accountAccent: true }, "b")).toBe("#0f6cbd");
    expect(accentColor({ ...s, accountAccent: true }, null)).toBe("#0f6cbd");
  });
});
