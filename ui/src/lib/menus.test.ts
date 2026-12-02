import { describe, expect, it } from "vitest";
import { menuConf, MENUS } from "./menus";

describe("menuConf", () => {
  it("liefert ohne Einstellung den Standard", () => {
    const c = menuConf(undefined, "reader");
    expect(c.items).toEqual(MENUS[0].defaultItems);
    expect(c.text).toEqual(["reply", "replyAll", "forward"]);
  });
  it("wirft Unbekanntes und Doppeltes weg und behält die Reihenfolge", () => {
    const c = menuConf({ hover: { items: ["delete", "x", "flag", "delete"], text: ["flag", "y"] } }, "hover");
    expect(c.items).toEqual(["delete", "flag"]);
    expect(c.text).toEqual(["flag"]);
  });
  it("Rechtsklickmenü hat keine Textoption", () => {
    expect(menuConf(undefined, "context").text).toEqual([]);
  });
});
