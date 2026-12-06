import { describe, expect, it } from "vitest";
import { averageItemHeight, blockOffset, chunk, visibleWindow, FALLBACK_ITEM_HEIGHT } from "./vlist";

describe("virtuelle Liste", () => {
  it("teilt in Blöcke", () => {
    expect(chunk([1, 2, 3, 4, 5], 2)).toEqual([[1, 2], [3, 4], [5]]);
    expect(chunk([], 2)).toEqual([]);
  });

  it("schätzt die Zeilenhöhe aus gemessenen Blöcken", () => {
    expect(averageItemHeight([10, 10], {})).toBe(FALLBACK_ITEM_HEIGHT);
    expect(averageItemHeight([10, 10], { 0: 500 })).toBe(50);
  });

  it("rendert am Anfang nur die ersten Blöcke", () => {
    const counts = Array(200).fill(25);
    const w = visibleWindow(counts, {}, 0, 800, 600);
    expect(w.first).toBe(0);
    // 25 × 64 px = 1600 px je Block: 1400 px Sicht + Puffer passen in einen Block.
    expect(w.last).toBe(0);
    expect(w.top).toBe(0);
    expect(w.bottom).toBe(199 * 1600);
  });

  it("findet die Blöcke in der Mitte und hält die Gesamthöhe", () => {
    const counts = Array(100).fill(25);
    const heights = { 0: 1500, 1: 1500 };
    const avg = 60;
    const total = 100 * 25 * avg;
    const w = visibleWindow(counts, heights, 50 * 1500, 900, 600);
    expect(w.first).toBe(49);
    expect(w.last).toBe(50);
    expect(w.top + w.bottom + (w.last - w.first + 1) * 1500).toBe(total);
    expect(blockOffset(counts, heights, 49)).toBe(w.top);
  });

  it("zeigt nach dem Kürzen der Liste das Ende", () => {
    const w = visibleWindow([25, 25, 10], {}, 99999, 800);
    expect(w.first).toBe(1);
    expect(w.last).toBe(2);
    expect(w.bottom).toBe(0);
  });

  it("leere Liste", () => {
    const w = visibleWindow([], {}, 0, 800);
    expect(w.last).toBeLessThan(w.first);
  });
});
