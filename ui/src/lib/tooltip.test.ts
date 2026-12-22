import { describe, expect, it } from "vitest";
import { place, redundant } from "./tooltip";

describe("Kurzhinweise", () => {
  const view = { width: 1000, height: 600 };
  const tip = { width: 100, height: 26 };
  it("steht mittig unter dem Element", () => {
    expect(place({ left: 200, top: 100, bottom: 136, width: 40 }, tip, view)).toEqual({ left: 170, top: 143 });
  });
  it("bleibt am Rand im Fenster und weicht unten nach oben aus", () => {
    expect(place({ left: 4, top: 560, bottom: 596, width: 40 }, tip, view)).toEqual({ left: 6, top: 527 });
    expect(place({ left: 960, top: 0, bottom: 30, width: 40 }, tip, view).left).toBe(894);
  });
  it("wiederholt keinen Text, der schon ganz zu lesen ist", () => {
    expect(redundant("Posteingang", " Posteingang\n", false)).toBe(true);
    expect(redundant("Posteingang", "Posteingang", true)).toBe(false);
    expect(redundant("Archivieren", "", false)).toBe(false);
  });
});
