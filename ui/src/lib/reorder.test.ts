import { describe, expect, it } from "vitest";
import { arrowTarget, moveBefore } from "./reorder";

const same = (x: string) => x;

describe("Umsortieren", () => {
  it("ordnet vor einem Eintrag oder am Ende ein", () => {
    expect(moveBefore(["a", "b", "c"], "c", "a", same)).toEqual(["c", "a", "b"]);
    expect(moveBefore(["a", "b", "c"], "a", null, same)).toEqual(["b", "c", "a"]);
  });
  it("lässt die Liste bei sich selbst und Unbekanntem unverändert", () => {
    expect(moveBefore(["a", "b"], "a", "a", same)).toEqual(["a", "b"]);
    expect(moveBefore(["a", "b"], "x", "a", same)).toEqual(["a", "b"]);
    expect(moveBefore(["a", "b"], "a", "x", same)).toEqual(["a", "b"]);
  });
  it("bewegt mit den Pfeiltasten um einen Platz", () => {
    const ids = ["a", "b", "c"];
    const step = (key: string, i: number) => { const t = arrowTarget(key, ids, i); return t === undefined ? null : moveBefore(ids, ids[i], t, same); };
    expect(step("ArrowDown", 0)).toEqual(["b", "a", "c"]);
    expect(step("ArrowDown", 1)).toEqual(["a", "c", "b"]);
    expect(step("ArrowUp", 2)).toEqual(["a", "c", "b"]);
    expect(step("ArrowUp", 0)).toBeNull();
    expect(step("ArrowDown", 2)).toBeNull();
  });
});
