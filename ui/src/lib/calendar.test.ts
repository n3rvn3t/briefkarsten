import { describe as suite, expect, it } from "vitest";
import { byDay, eventDays, fromForm, monthGrid, newEvent, toForm, isoDate } from "./calendar";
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
