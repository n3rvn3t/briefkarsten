import { describe, expect, it, vi } from "vitest";
import { ACCENTS, DEFAULTS, accentColor, accountTint, addNewItems, folderColor, migrateAnimations, moveFolderSettings, setFolderColor, settings } from "./settings.svelte";

describe("addNewItems", () => {
  it("fügt Archivieren einmal nach Löschen ein", () => {
    const r = addNewItems(["new", "reply", "delete", "sync"], ["new", "reply", "replyAll", "forward", "delete", "flag", "unread", "category", "snooze", "print", "sync"]);
    expect(r).toEqual(["new", "reply", "delete", "archive", "sync"]);
  });
  it("fügt neue Knöpfe in Standardreihenfolge hinter ihren Vorgänger ein", () => {
    const seen = ["new", "reply", "replyAll", "forward", "delete", "archive", "flag", "unread", "sync"];
    expect(addNewItems(["sync", "new", "delete", "unread"], seen)).toEqual(["sync", "new", "delete", "unread", "category", "snooze", "print"]);
    expect(addNewItems(["new", "sync"], seen)).toEqual(["new", "category", "snooze", "print", "sync"]);
  });
  it("lässt entfernte, schon bekannte Knöpfe weg", () => {
    const seen = ["new", "reply", "replyAll", "forward", "delete", "archive", "flag", "unread", "category", "snooze", "print", "sync"];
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

describe("Ordnerfarben", () => {
  const mem = new Map<string, string>();
  vi.stubGlobal("localStorage", { getItem: (k: string) => mem.get(k) ?? null, setItem: (k: string, v: string) => mem.set(k, v), removeItem: (k: string) => mem.delete(k) });
  it("Farbe und Ausblenden wandern beim Umbenennen mit, auch für Unterordner", () => {
    settings.folderColors = { a: { "INBOX/Alt": "red", "INBOX/Alt/Kind": "green", "Andere": "blue" } };
    settings.hiddenFolders = { a: ["INBOX/Alt/Kind"] };
    settings.closedFolders = { a: ["INBOX/Alt"] };
    moveFolderSettings("a", "INBOX/Alt", "INBOX/Neu", "/");
    expect(settings.folderColors.a).toEqual({ "INBOX/Neu": "red", "INBOX/Neu/Kind": "green", "Andere": "blue" });
    expect(settings.hiddenFolders.a).toEqual(["INBOX/Neu/Kind"]);
    expect(settings.closedFolders.a).toEqual(["INBOX/Neu"]);
    expect(folderColor("a", "INBOX/Neu")).toBe(ACCENTS.find((x) => x.id === "red")!.color);
    setFolderColor("a", "INBOX/Neu", null);
    expect(folderColor("a", "INBOX/Neu")).toBeNull();
  });

  it("Konten ohne eigene Farbe bekommen unterschiedliche, von der Akzentfarbe abweichende Töne", () => {
    settings.accountColors = {};
    settings.accent = "blue";
    const a = accountTint("x", 0), b = accountTint("y", 1);
    expect(a).not.toBe(b);
    expect(a).not.toBe(ACCENTS.find((x) => x.id === "blue")!.color);
    settings.accountColors = { x: "pink" };
    expect(accountTint("x", 0)).toBe(ACCENTS.find((c) => c.id === "pink")!.color);
  });
});

describe("Eigene Farben", () => {
  it("Freie Akzentfarbe wird direkt verwendet", async () => {
    const { accentColor, colorOf } = await import("./settings.svelte");
    expect(colorOf("#123abc")).toBe("#123abc");
    expect(colorOf("green")).toBe(ACCENTS.find((a) => a.id === "green")!.color);
    expect(colorOf("#xyz")).toBeNull();
    expect(accentColor({ ...settings, accent: "#123abc", accountAccent: false }, null)).toBe("#123abc");
  });
});

describe("Ordnerzähler", () => {
  it("Entwürfe zeigen standardmäßig alle Elemente, andere Ordner die ungelesenen", async () => {
    const { folderCountMode, setFolderCountMode } = await import("./settings.svelte");
    settings.folderCounts = {};
    expect(folderCountMode("a", "Drafts", "drafts")).toBe("total");
    expect(folderCountMode("a", "INBOX", "inbox")).toBe("unread");
    setFolderCountMode("a", "INBOX", "inbox", "total");
    setFolderCountMode("a", "Drafts", "drafts", "unread");
    expect(folderCountMode("a", "INBOX", "inbox")).toBe("total");
    expect(folderCountMode("a", "Drafts", "drafts")).toBe("unread");
    // Zurück auf den Standard: Eintrag verschwindet wieder.
    setFolderCountMode("a", "INBOX", "inbox", "unread");
    expect(settings.folderCounts.a).toEqual({ Drafts: "unread" });
  });
  it("wandert beim Umbenennen mit", () => {
    settings.folderCounts = { a: { "Alt": "total", "Alt/Kind": "total" } };
    moveFolderSettings("a", "Alt", "Neu", "/");
    expect(settings.folderCounts.a).toEqual({ "Neu": "total", "Neu/Kind": "total" });
  });
});
