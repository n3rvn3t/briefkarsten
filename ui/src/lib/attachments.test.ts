import { describe, expect, it } from "vitest";
import { isRisky } from "./attachments";

describe("Riskante Anhänge", () => {
  it("erkennt Programme, Verknüpfungen und Makros, auch getarnt", () => {
    for (const n of ["x.exe", "X.EXE", "x.exe.", "x.exe . ", "a.pdf.lnk", "Rechnung.docm", "b.url"]) expect(isRisky(n), n).toBe(true);
  });
  it("lässt gewöhnliche Dateien durch", () => {
    for (const n of ["x.pdf", "bild.jpg", "exe", "Tabelle.xlsx", ""]) expect(isRisky(n), n).toBe(false);
  });
});
