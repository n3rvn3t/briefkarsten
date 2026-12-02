import { describe, expect, it } from "vitest";
import { arrange, autoRoot, collapseEnd, collapseTree, rootCandidates } from "./folders";
import type { Folder, FolderRole } from "./types";

const f = (path: string, role: FolderRole = "other"): Folder => ({
  account_id: "a", path, name: path.split("/").at(-1)!.replace("&AMQ-", "Ä"), role, unread: 0, total: 0, delimiter: "/",
});

const gmail = [
  f("INBOX", "inbox"), f("[Gmail]"), f("[Gmail]/Alle Nachrichten", "archive"), f("[Gmail]/Wichtig"),
  f("[Gmail]/Papierkorb", "trash"), f("[Gmail]/Gesendet", "sent"), f("Kunden"), f("Kunden/&AMQ--Firma"), f("aaa"),
];

describe("Ordneransicht", () => {
  it("erkennt den Gmail-Stammordner", () => {
    expect(autoRoot(gmail)).toBe("[Gmail]");
    expect(autoRoot([f("INBOX", "inbox")])).toBe("");
    expect(rootCandidates(gmail)).toEqual(["[Gmail]", "Kunden"]);
  });

  it("blendet den Stammordner aus und zieht Unterordner nach oben", () => {
    const v = arrange(gmail, "[Gmail]");
    expect(v.map((x) => [x.label, x.depth])).toEqual([
      ["Posteingang", 0], ["Gesendete Elemente", 0], ["Archiv", 0], ["Gelöschte Elemente", 0],
      ["aaa", 0], ["Kunden", 0], ["Ä-Firma", 1], ["Wichtig", 0],
    ]);
  });

  it("fehlende Elternordner erscheinen im Namen", () => {
    const v = arrange([f("INBOX", "inbox"), f("Projekte/Kunde &AMQ-"), f("Projekte/Kunde &AMQ-/2026")], "");
    expect(v.map((x) => [x.label, x.depth])).toEqual([
      ["Posteingang", 0], ["Projekte / Kunde Ä", 0], ["2026", 1],
    ]);
  });

  it("ohne Stammordner bleibt die Hierarchie", () => {
    const v = arrange(gmail, "");
    expect(v.find((x) => x.folder.path === "[Gmail]/Wichtig")?.depth).toBe(1);
    expect(v.some((x) => x.folder.path === "[Gmail]")).toBe(true);
  });

  it("Outlook: Unterordner von „Inbox“ hängen unter dem Posteingang", () => {
    const v = arrange([f("INBOX", "inbox"), f("Inbox/Rechnungen"), f("Inbox/Rechnungen/2026"), f("Archive", "archive"),
      f("Sent", "sent"), f("Aaa")], "");
    expect(v.map((x) => [x.label, x.depth])).toEqual([
      ["Posteingang", 0], ["Rechnungen", 1], ["2026", 2], ["Gesendete Elemente", 0], ["Archiv", 0], ["Aaa", 0],
    ]);
  });
});

describe("Ordner einklappen", () => {
  const f = (path: string, unread = 0) => ({ account_id: "a", path, name: path.split("/").pop()!, role: "other", unread, total: 0, delimiter: "/" }) as Folder;
  const views = [
    { folder: f("A", 1), label: "A", depth: 0 },
    { folder: f("A/B", 2), label: "B", depth: 1 },
    { folder: f("A/B/C", 4), label: "C", depth: 2 },
    { folder: f("A/D"), label: "D", depth: 1 },
    { folder: f("E"), label: "E", depth: 0 },
  ];
  it("erkennt Ordner mit Unterordnern", () => {
    const rows = collapseTree(views, () => false);
    expect(rows.map((r) => r.parent)).toEqual([true, true, false, false, false]);
  });
  it("blendet Unterordner eingeklappter Ordner aus und zählt ihre Ungelesenen mit", () => {
    const rows = collapseTree(views, (p) => p === "A/B");
    expect(rows.map((r) => r.label)).toEqual(["A", "B", "D", "E"]);
    expect(rows[1].childUnread).toBe(4);
    const top = collapseTree(views, (p) => p === "A");
    expect(top.map((r) => r.label)).toEqual(["A", "E"]);
    expect(top[0].childUnread).toBe(6);
  });
  it("Ordner ohne Unterordner gelten nie als eingeklappt", () => {
    expect(collapseTree(views, () => true).find((r) => r.label === "E")!.closed).toBe(false);
  });
  it("findet das Ende eines Teilbaums (Postausgang hinter Gesendet und dessen Unterordnern)", () => {
    const rows = [{ depth: 0 }, { depth: 0 }, { depth: 1 }, { depth: 2 }, { depth: 0 }];
    expect(collapseEnd(rows, 0)).toBe(0);
    expect(collapseEnd(rows, 1)).toBe(3);
    expect(collapseEnd(rows, 4)).toBe(4);
  });
});
