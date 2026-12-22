import { describe, expect, it } from "vitest";
import { placeNear } from "./portal";

const at = (left: number, top: number) => ({ left, top, right: left + 100, bottom: top + 30, width: 100, height: 30 }) as DOMRect;

describe("placeNear", () => {
  it("liegt unter dem Knopf", () => expect(placeNear(at(50, 100), 200, 300, 1000, 800)).toEqual({ left: 50, top: 136 }));
  it("weicht unten nach oben aus", () => expect(placeNear(at(50, 700), 200, 300, 1000, 800).top).toBe(394));
  it("bleibt rechts im Fenster", () => expect(placeNear(at(950, 100), 200, 300, 1000, 800).left).toBe(792));
});
