import { describe as suite, expect, it } from "vitest";
import { byDay, eventDays, fromForm, monthGrid, newEvent, newEventRange, snapMinutes, toForm, isoDate, viewDays, shiftAnchor, weekNumber, viewTitle, layoutDay } from "./calendar";
import type { CalEvent } from "./types";

const ev = (p: Partial<CalEvent>): CalEvent => ({
  id: 0, uid: "", title: "T", start: 0, end: 0, all_day: false, location: "", description: "", organizer: "", ...p,
});

suite("Kalender", () => {
  it("Monatsraster beginnt am Montag und hat 6 Wochen", () => {
    const g = monthGrid(new Date(2026, 11, 15));
    expect(g).toHaveLength(42);
    expect(isoDate(g[0])).toBe("2026-11-30");
    expect(g[0].getDay()).toBe(1);
  });

  it("Ganztägige Termine liegen auf ihren Datumstagen, Ende exklusiv", () => {
    const start = Date.parse("2026-08-01T00:00:00Z") / 1000;
    expect(eventDays(ev({ all_day: true, start, end: start + 2 * 86400 }))).toEqual(["2026-08-01", "2026-08-02"]);
  });

  it("Formular hin und zurück", () => {
    const e = newEvent("2026-12-04");
    const back = fromForm(toForm(e));
    expect(back.start).toBe(e.start);
    expect(back.end).toBe(e.end);
    const f = { ...toForm(e), allDay: true, endDate: "2026-12-05" };
    const a = fromForm(f);
    expect(a.end - a.start).toBe(2 * 86400);
    expect(toForm(a).endDate).toBe("2026-12-05");
  });

  it("byDay sortiert Ganztägiges zuerst", () => {
    const day = Date.parse("2026-12-04T00:00:00Z") / 1000;
    const timed = newEvent("2026-12-04");
    const m = byDay([timed, ev({ all_day: true, start: day, end: day + 86400, title: "G" })]);
    expect(m.get("2026-12-04")?.map((e) => e.title)).toEqual(["G", "T"].map((t, i) => (i === 1 ? timed.title : t)));
  });
});

suite("Kalenderansichten", () => {
  it("Woche und Arbeitswoche beginnen am Montag", () => {
    const tue = new Date(2026, 11, 1);
    expect(viewDays("week", tue).map(isoDate)).toEqual(["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
    expect(viewDays("workweek", tue).map(isoDate)).toEqual(["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04"]);
    expect(viewDays("day", tue).map(isoDate)).toEqual(["2026-12-01"]);
    expect(viewDays("week", new Date(2026, 11, 6)).map(isoDate)[0]).toBe("2026-11-30");
  });

  it("blättert je nach Ansicht um Tag, Woche oder Monat", () => {
    const d = new Date(2026, 11, 1);
    expect(isoDate(shiftAnchor("day", d, -1))).toBe("2026-11-30");
    expect(isoDate(shiftAnchor("week", d, 1))).toBe("2026-12-08");
    expect(isoDate(shiftAnchor("month", d, 1))).toBe("2027-01-01");
  });

  it("Kalenderwoche nach ISO", () => {
    expect(weekNumber(new Date(2026, 11, 1))).toBe(49);
    expect(weekNumber(new Date(2027, 0, 1))).toBe(53);
    expect(weekNumber(new Date(2026, 0, 1))).toBe(1);
  });

  it("Titel der Wochenansicht", () => {
    expect(viewTitle("week", new Date(2026, 11, 1))).toBe("30. Nov. – 6. Dez. 2026 (KW 49)");
    expect(viewTitle("workweek", new Date(2026, 11, 9))).toBe("7. – 11. Dez. 2026 (KW 50)");
  });

  it("überschneidende Termine stehen nebeneinander", () => {
    const at = (h: number, m = 0) => new Date(2026, 11, 1, h, m).getTime() / 1000;
    const placed = layoutDay([
      ev({ id: 1, start: at(9), end: at(10) }),
      ev({ id: 2, start: at(9, 30), end: at(11) }),
      ev({ id: 3, start: at(10), end: at(10, 30) }),
      ev({ id: 4, start: at(14), end: at(15) }),
      ev({ id: 5, all_day: true, start: at(0), end: at(0) + 86400 }),
    ], "2026-12-01");
    expect(placed.map((p) => [p.ev.id, p.top, p.height, p.col, p.cols])).toEqual([
      [1, 540, 60, 0, 2], [2, 570, 90, 1, 2], [3, 600, 30, 0, 2], [4, 840, 60, 0, 1],
    ]);
  });

  it("Termine über Mitternacht werden am Tag abgeschnitten", () => {
    const s = new Date(2026, 11, 1, 23).getTime() / 1000;
    const e = ev({ start: s, end: s + 2 * 3600 });
    expect(layoutDay([e], "2026-12-01")[0]).toMatchObject({ top: 1380, height: 60 });
    expect(layoutDay([e], "2026-12-02")[0]).toMatchObject({ top: 0, height: 60 });
  });
});

suite("Termin durch Ziehen", () => {
  it("rundet auf 15 Minuten und begrenzt auf den Tag", () => {
    expect(snapMinutes(0, 48)).toBe(0);
    expect(snapMinutes(48 * 9 + 10, 48)).toBe(9 * 60 + 15);
    expect(snapMinutes(-20, 48)).toBe(0);
    expect(snapMinutes(48 * 30, 48)).toBe(1440);
  });
  it("legt den gezogenen Zeitraum an, auch rückwärts gezogen", () => {
    const ev = newEventRange("2026-12-03", 11 * 60, 9 * 60 + 30);
    const d = (t: number) => new Date(t * 1000);
    expect(d(ev.start).getHours()).toBe(9);
    expect(d(ev.start).getMinutes()).toBe(30);
    expect(d(ev.end).getHours()).toBe(11);
    expect(ev.all_day).toBe(false);
  });
  it("mindestens 15 Minuten, nicht über Mitternacht", () => {
    const short = newEventRange("2026-12-03", 600, 600);
    expect(short.end - short.start).toBe(15 * 60);
    const late = newEventRange("2026-12-03", 1440, 1440);
    expect(late.end - late.start).toBe(15 * 60);
    expect(new Date(late.end * 1000).getHours()).toBe(0);
  });
});
