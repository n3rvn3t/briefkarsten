import { describe, expect, it } from "vitest";
import { menuConf, MENUS } from "./menus";

describe("menuConf", () => {
  it("liefert ohne Einstellung den Standard", () => {
    const c = menuConf(undefined, "reader");
    expect(c.items).toEqual(MENUS[0].defaultItems);
    expect(c.text).toEqual(["reply", "replyAll", "forward"]);
  });
  it("wirft Unbekanntes und Doppeltes weg und behält die Reihenfolge", () => {
    const c = menuConf({ hover: { items: ["delete", "x", "flag", "delete"], text: ["flag", "y"], seen: ["unread", "flag", "category", "snooze", "archive", "delete"] } }, "hover");
    expect(c.items).toEqual(["delete", "flag"]);
    expect(c.text).toEqual(["flag"]);
  });
  it("Rechtsklickmenü hat keine Textoption", () => {
    expect(menuConf(undefined, "context").text).toEqual([]);
  });
  it("neue Einträge erscheinen auch in schon angepassten Menüs, aber nur einmal", () => {
    // Alte Einstellung ohne `seen`: Tag, Quellcode und „Absender blockieren“ sind neu und werden eingefügt.
    expect(menuConf({ hover: { items: ["delete", "flag"], text: [] } }, "hover").items).toEqual(["delete", "flag", "category"]);
    const ctx = menuConf({ context: { items: ["reply", "print", "delete"], text: [] } }, "context").items;
    expect(ctx).toEqual(["reply", "print", "source", "block", "delete"]);
    // Danach bewusst ausgeblendet: bleibt weg.
    const ids = MENUS.find((m) => m.id === "context")!.items.map((i) => i.id);
    expect(menuConf({ context: { items: ["reply", "print", "delete"], text: [], seen: ids } }, "context").items).toEqual(["reply", "print", "delete"]);
  });
});
