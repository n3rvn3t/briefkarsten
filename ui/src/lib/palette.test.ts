import { describe, expect, it } from "vitest";
import { filterCommands, fold, isMailQuery, searchEntries, type Command } from "./palette";

const cmd = (label: string, group = "Befehle", extra: Partial<Command> = {}): Command =>
  ({ id: label, label, group, run: () => {}, ...extra });

describe("Befehlspalette", () => {
  it("vereinfacht Umlaute", () => {
    expect(fold("Gelöschte Elemente")).toBe("geloschte elemente");
    expect(fold("Geloeschte")).toBe("geloschte");
  });

  it("findet mit mehreren Wörtern in Name und Gruppe", () => {
    const all = [cmd("Posteingang · Arbeit", "Gehe zu"), cmd("Posteingang · Privat", "Gehe zu"), cmd("Antworten")];
    expect(filterCommands(all, "post priv").map((c) => c.label)).toEqual(["Posteingang · Privat"]);
    expect(filterCommands(all, "gehe arbeit").map((c) => c.label)).toEqual(["Posteingang · Arbeit"]);
  });

  it("bevorzugt Treffer am Wortanfang und blendet Deaktiviertes aus", () => {
    const all = [cmd("Allen antworten"), cmd("Antworten"), cmd("Archivieren", "Befehle", { disabled: true })];
    expect(filterCommands(all, "antw").map((c) => c.label)).toEqual(["Antworten", "Allen antworten"]);
    expect(filterCommands(all, "arch")).toEqual([]);
    expect(filterCommands(all, "").length).toBe(2);
  });

  it("sucht auch in Schlüsselwörtern", () => {
    const all = [cmd("Dunkel", "Darstellung", { keywords: "nachtmodus dark" })];
    expect(filterCommands(all, "nacht").length).toBe(1);
  });

  it("zeigt doppelte Kennungen nur einmal", () => {
    const a = cmd("Drucken", "Befehle"), b = cmd("Drucken / als PDF", "Befehle");
    const all = [{ ...a, id: "do:print" }, { ...b, id: "do:print" }];
    expect(filterCommands(all, "").map((c) => c.label)).toEqual(["Drucken"]);
    expect(filterCommands(all, "druck").length).toBe(1);
  });
});

describe("Suchfeld mit Befehlen", () => {
  const all = [cmd("Antworten"), cmd("Kalender", "Gehe zu")];

  it("zeigt ohne Text nur Befehle", () => {
    expect(searchEntries("", all, "Posteingang").map((e) => e.kind)).toEqual(["cmd", "cmd"]);
  });

  it("stellt die Mailsuche vor passende Befehle", () => {
    const e = searchEntries("kal", all, "Posteingang");
    expect(e.map((x) => (x.kind === "cmd" ? x.cmd.label : x.server))).toEqual([true, false, "Kalender"]);
  });

  it("bietet ohne Ordner nur die Suche in allen Ordnern an", () => {
    const e = searchEntries("antw", all, null);
    expect(e[0]).toMatchObject({ kind: "search", server: false, hint: "Eingabe" });
  });

  it("zeigt bei Suchoperatoren keine Befehle", () => {
    expect(isMailQuery("from:anna")).toBe(true);
    expect(isMailQuery("rechnung -mahnung")).toBe(true);
    expect(isMailQuery('"guten tag"')).toBe(true);
    expect(isMailQuery("antworten")).toBe(false);
    expect(searchEntries("is:unread", all, "Posteingang").every((x) => x.kind === "search")).toBe(true);
  });
});
