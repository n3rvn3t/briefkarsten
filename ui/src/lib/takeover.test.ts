import { describe, expect, it } from "vitest";
import type { TakeOverReport } from "./api";
import { DEFAULTS } from "./settings.svelte";
import { adoptTestSettings, fromOldDesign, mergeOldSettings } from "./oldsettings";
import { takeOverText } from "./takeover";

const now = () => JSON.parse(JSON.stringify(DEFAULTS)) as typeof DEFAULTS;
const merge = (n: typeof DEFAULTS, old: object, ids = { alt: "neu", b: "b" }) => mergeOldSettings(DEFAULTS, n, JSON.stringify(old), ids);

describe("Einstellungen aus 0.3.6 und der Testausgabe", () => {
  it("übernimmt Geändertes, aber nicht den alten Standard", () => {
    const s = merge(now(), { accent: "blue", theme: "dark", undoSend: 20, font: "inter", folderWidth: 400 });
    expect([s.accent, s.theme, s.undoSend, s.font, s.folderWidth]).toEqual([DEFAULTS.accent, "dark", 20, DEFAULTS.font, DEFAULTS.folderWidth]);
  });
  it("lässt hier schon Eingestelltes stehen", () => {
    const s = merge({ ...now(), theme: "light", signatures: { neu: "Hier" } }, { theme: "dark", signatures: { alt: "Dort", b: "B", weg: "?" } });
    expect(s.theme).toBe("light");
    expect(s.signatures).toEqual({ neu: "Hier", b: "B" });
  });
  it("ordnet Konten zu und führt Listen und Tags zusammen", () => {
    const s = merge({ ...now(), trustedImages: ["a@x.de"] }, {
      collapsed: ["alt", "weg"], trustedImages: ["a@x.de", "@y.de"], categories: [{ keyword: "Projekt", name: "Projekt", color: "#123456" }],
    });
    expect(s.collapsed).toEqual(["neu"]);
    expect(s.trustedImages).toEqual(["a@x.de", "@y.de"]);
    expect(s.categories.length).toBe(DEFAULTS.categories.length + 1);
  });
  it("behält nach dem Update auf 0.4 die Konten und die gewählte Update-Art", () => {
    const old = { theme: "dark", ribbon: ["x"], updates: "auto", signatures: { a1: "Gruß" }, listWidth: 500 };
    expect(fromOldDesign(old)).toBe(true);
    const s = mergeOldSettings(DEFAULTS, now(), JSON.stringify(old), null);
    expect([s.theme, s.updates, s.signatures, s.listWidth]).toEqual(["dark", "auto", { a1: "Gruß" }, DEFAULTS.listWidth]);
    expect(s).not.toHaveProperty("ribbon");
    expect(fromOldDesign(s as never)).toBe(false);
    expect(fromOldDesign({})).toBe(false);
  });
  it("nimmt beim ersten Start die Einstellungen der Testausgabe", () => {
    const here = { ...now(), theme: "light" as const, updates: "auto" as const, signatures: { b: "Hier", nur: "Nur hier" }, collapsed: ["b", "nur"], trustedImages: ["a@x.de"] };
    const test = { ...now(), theme: "dark", accent: "teal", signatures: { b: "Test", alt: "Alt", weg: "?" }, collapsed: ["alt"], trustedImages: ["b@x.de"] };
    const s = adoptTestSettings(here, JSON.stringify(test), { alt: "neu", b: "b" });
    expect([s.theme, s.accent, s.updates]).toEqual(["dark", "teal", "auto"]);
    expect(s.signatures).toEqual({ b: "Test", nur: "Nur hier", neu: "Alt" });
    expect(s.collapsed).toEqual(["nur", "neu"]);
    expect(s.trustedImages).toEqual(["a@x.de", "b@x.de"]);
  });
  it("ändert beim zweiten Mal nichts mehr und verträgt Unsinn", () => {
    const old = { theme: "dark", signatures: { alt: "x" }, collapsed: ["alt"], trustedImages: ["q@q.de"], undoSend: "20", categories: [null, 3] };
    const once = merge(now(), old);
    expect(merge(once, old)).toEqual(once);
    expect(once.undoSend).toBe(10);
    expect(merge(now(), [])).toEqual(now());
  });
});

it("fasst das Ergebnis zusammen", () => {
  const r = { path: "", locked: false, test: false, accounts: [], signed_out: [], contacts: 0, events: 0, outbox: 0, ids: {}, settings: null } as TakeOverReport;
  expect(takeOverText(r)).toBeNull();
  expect(takeOverText({ ...r, accounts: [{} as never], contacts: 1, events: 3, ids: { a: "a" }, settings: "{}", signed_out: ["a@x.de"], outbox: 2 })).toBe(
    "Aus dem anderen Briefkarsten übernommen: ein Konto, einen Kontakt, 3 Termine und deine Einstellungen. Dort hat sich nichts geändert. Bitte neu anmelden: a@x.de. 2 wartende Mails bleiben dort im Postausgang.");
});
