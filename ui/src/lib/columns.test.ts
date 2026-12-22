import { describe, expect, it } from "vitest";
import { cleanColumns, COLUMNS, defaultColumns, gridTemplate, moveColumn, resizeColumns, showsTable, stepColumn, toggleColumn, visibleColumns } from "./columns";

const ids = (l: { id: string }[]) => l.map((c) => c.id);
const all = { unified: true, results: true, accounts: 2 };

describe("Spalten", () => {
  it("Tags, Markierung, Anhang und Textauszug sind eigene Spalten neben dem Betreff", () => {
    for (const id of ["subject", "preview", "tags", "flag", "attachment"]) expect(ids(visibleColumns(defaultColumns(), all))).toContain(id);
  });
  it("bereinigt Gespeichertes: Unbekanntes und Doppeltes weg, Fehlendes an den Standardplatz", () => {
    const c = cleanColumns([{ id: "date", on: true, w: 90 }, { id: "x" }, { id: "date" }, { id: "from", on: false, w: "breit" }, { id: "subject", w: 1 }]);
    expect(ids(c).sort()).toEqual(ids([...COLUMNS]).sort());
    expect(c[0].id === "unread" && c[1]).toMatchObject({ id: "date", w: 90 });
    expect(c.find((x) => x.id === "from")).toEqual({ id: "from", on: false, w: 170 });
    expect(c.find((x) => x.id === "subject")!.w).toBe(120);
    expect(cleanColumns("kaputt")).toEqual(defaultColumns());
    expect(cleanColumns(COLUMNS.map((x) => ({ id: x.id, on: false })))).toEqual(defaultColumns());
  });
  it("schaltet Spalten aus und wieder ein, ohne ihren Platz zu verlieren", () => {
    const off = toggleColumn(defaultColumns(), "tags");
    expect(ids(visibleColumns(off, all))).not.toContain("tags");
    expect(toggleColumn(off, "tags")).toEqual(defaultColumns());
  });
  it("lässt die letzte sichtbare Spalte stehen", () => {
    const one = defaultColumns().map((c) => ({ ...c, on: c.id === "subject" }));
    expect(toggleColumn(one, "subject")).toBe(one);
  });
  it("verschiebt Spalten nach vorn, nach hinten und ans Ende", () => {
    expect(ids(moveColumn(defaultColumns(), "date", "from")).slice(0, 3)).toEqual(["unread", "date", "from"]);
    expect(ids(moveColumn(defaultColumns(), "unread", null)).at(-1)).toBe("unread");
    expect(moveColumn(defaultColumns(), "date", "date")).toEqual(defaultColumns());
  });
  it("schrittweises Schieben überspringt ausgeblendete Spalten", () => {
    const l = toggleColumn(defaultColumns(), "subject");
    const vis = (x: typeof l) => visibleColumns(x, all);
    expect(ids(vis(stepColumn(l, vis(l), "from", 1))).slice(0, 3)).toEqual(["unread", "preview", "from"]);
    expect(ids(vis(stepColumn(l, vis(l), "preview", -1))).slice(0, 3)).toEqual(["unread", "preview", "from"]);
    expect(stepColumn(l, vis(l), "unread", -1)).toBe(l);
  });
  it("Konto und Ordner erscheinen nur, wo sie etwas aussagen", () => {
    const v = (c: Partial<typeof all>) => ids(visibleColumns(defaultColumns(), { unified: false, results: false, accounts: 2, ...c }));
    expect(v({})).not.toContain("account");
    expect(v({ unified: true })).toContain("account");
    expect(v({ unified: true, accounts: 1 })).not.toContain("account");
    expect(v({ unified: true })).not.toContain("folder");
    expect(v({ results: true })).toContain("folder");
  });
  it("Ziehen an der Grenze ändert nur die beiden Nachbarn und achtet auf die Mindestbreite", () => {
    const px = { from: 200, subject: 400, preview: 500 };
    const w = (l: ReturnType<typeof defaultColumns>, id: string) => l.find((c) => c.id === id)!.w;
    const a = resizeColumns(defaultColumns(), px, "from", "subject", 30);
    expect([w(a, "from"), w(a, "subject"), w(a, "preview")]).toEqual([230, 370, 500]);
    const b = resizeColumns(defaultColumns(), px, "from", "subject", -999);
    expect([w(b, "from"), w(b, "subject")]).toEqual([90, 510]);
    const c = resizeColumns(defaultColumns(), px, "from", "subject", 999);
    expect([w(c, "from"), w(c, "subject")]).toEqual([480, 120]);
  });
  it("füllt den Rest auch ohne dehnbare Spalte", () => {
    expect(gridTemplate([{ id: "from", on: true, w: 190 }])).toBe("190px minmax(0, 1fr)");
    expect(gridTemplate([{ id: "subject", on: true, w: 300 }])).toBe("minmax(120px, 300fr)");
  });
  it("wählt automatisch nach dem Platz", () => {
    expect(showsTable("auto", 380)).toBe(false);
    expect(showsTable("auto", 1000)).toBe(true);
    expect(showsTable("cards", 1000)).toBe(false);
    expect(showsTable("table", 380)).toBe(true);
  });
});
