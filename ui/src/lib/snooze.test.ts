import { describe, expect, it } from "vitest";
import { sendLaterOptions, snoozeOptions } from "./snooze";

describe("Wiedervorlage", () => {
  it("bietet am Dienstagvormittag alle Vorschläge", () => {
    const now = new Date(2026, 11, 1, 9, 30); // Di
    const o = snoozeOptions(now);
    expect(o.map((x) => x.label)).toEqual(["Später heute", "Morgen", "Am Wochenende", "Nächste Woche", "In einem Monat"]);
    expect(o[0].at.getHours()).toBe(12);
    expect(o[1].at).toEqual(new Date(2026, 11, 2, 8));
    expect(o[2].at).toEqual(new Date(2026, 11, 5, 9)); // Sa
    expect(o[3].at).toEqual(new Date(2026, 11, 7, 8)); // Mo
    expect(o[0].hint).toBe("12:00");
    expect(o[4].hint).toBe("31.12., 08:00");
  });

  it("lässt abends „später heute“ und am Wochenende „Am Wochenende“ weg", () => {
    const sat = new Date(2026, 11, 5, 21, 0);
    const o = snoozeOptions(sat);
    expect(o.map((x) => x.label)).toEqual(["Morgen", "Nächste Woche", "In einem Monat"]);
    expect(o[1].at).toEqual(new Date(2026, 11, 7, 8));
    const sun = snoozeOptions(new Date(2026, 11, 6, 10));
    expect(sun.find((x) => x.label === "Nächste Woche")!.at).toEqual(new Date(2026, 11, 7, 8));
  });
});

describe("Später senden", () => {
  it("heute Abend nur vor 17 Uhr, Montag früh nur, wenn nicht morgen", () => {
    const mi = new Date(2026, 11, 16, 10, 0); // Mittwoch, 10 Uhr
    expect(sendLaterOptions(mi).map((o) => o.label)).toEqual(["Heute Abend", "Morgen früh", "Montag früh"]);
    const so = new Date(2026, 11, 20, 19, 0); // Sonntag, 19 Uhr
    expect(sendLaterOptions(so).map((o) => o.label)).toEqual(["Morgen früh"]);
    expect(sendLaterOptions(mi)[1].at.getHours()).toBe(8);
  });
});
