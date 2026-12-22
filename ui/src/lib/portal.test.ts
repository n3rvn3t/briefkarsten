import { describe, expect, it } from "vitest";
import { placeAbove, placeNear } from "./portal";

const at = (left: number, top: number) => ({ left, top, right: left + 100, bottom: top + 30, width: 100, height: 30 }) as DOMRect;

describe("placeNear", () => {
  it("liegt unter dem Knopf", () => expect(placeNear(at(50, 100), 200, 300, 1000, 800)).toEqual({ left: 50, top: 136 }));
  it("weicht unten nach oben aus", () => expect(placeNear(at(50, 700), 200, 300, 1000, 800).top).toBe(394));
  it("bleibt rechts im Fenster", () => expect(placeNear(at(950, 100), 200, 300, 1000, 800).left).toBe(792));
});

describe("placeAbove", () => {
  const sel = (left: number, top: number) => ({ left, top, right: left + 100, bottom: top + 20 });
  it("liegt mittig über der Markierung", () => expect(placeAbove(sel(400, 300), 200, 40, 1000, 800)).toEqual({ left: 350, top: 252 }));
  it("weicht oben nach unten aus", () => expect(placeAbove(sel(400, 20), 200, 40, 1000, 800).top).toBe(48));
  it("bleibt im Fenster", () => expect(placeAbove(sel(0, 300), 200, 40, 1000, 800).left).toBe(8));
});
