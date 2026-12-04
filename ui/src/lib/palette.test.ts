import { describe, expect, it } from "vitest";
import { filterCommands, fold, type Command } from "./palette";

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
