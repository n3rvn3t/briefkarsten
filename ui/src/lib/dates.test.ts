import { describe, expect, it } from "vitest";
import { listDate, mailDate, parseTime, sendTime } from "./dates";

const now = new Date(2026, 11, 2, 15, 0);

describe("listDate", () => {
  it("zeigt heute nur die Uhrzeit", () => {
    expect(listDate(new Date(2026, 11, 2, 9, 5), now)).toBe("09:05");
  });
  it("zeigt im laufenden Jahr Wochentag und Datum ohne Jahr", () => {
    const s = listDate(new Date(2026, 2, 5, 9, 5), now);
    expect(s).toContain("05.03");
    expect(s).not.toContain("2026");
  });
  it("zeigt bei älteren Mails das Jahr", () => {
    expect(listDate(new Date(2024, 2, 5, 9, 5), now)).toBe("05.03.2024");
    expect(listDate(new Date(2025, 11, 31, 23, 0), now)).toBe("31.12.2025");
  });
});

describe("mailDate", () => {
  it("zeigt Wochentag, Datum und Uhrzeit ohne Sekunden", () => {
    expect(mailDate(new Date(2026, 11, 2, 9, 5, 33))).toBe("Mi., 02.12.2026, 09:05");
  });
});

describe("Uhrzeit und Sendezeitpunkt", () => {
  it("versteht getippte Uhrzeiten", () => {
    for (const [a, b] of [["9", "09:00"], ["930", "09:30"], ["9.30", "09:30"], ["18:05", "18:05"], ["9 Uhr", "09:00"]]) expect(parseTime(a)).toBe(b);
    for (const a of ["", "25", "12:75", "abc"]) expect(parseTime(a)).toBeNull();
  });
  it("nennt heute, den Tag und ein anderes Jahr", () => {
    const now = new Date(2026, 11, 22, 10);
    expect(sendTime(new Date(2026, 11, 22, 18), now)).toBe("heute, 18:00 Uhr");
    expect(sendTime(new Date(2026, 11, 24, 8), now)).toContain("24.12.");
    expect(sendTime(new Date(2027, 0, 4, 8), now)).toContain("2027");
  });
});
