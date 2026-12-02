import { describe, expect, it } from "vitest";
import { noticeDuration } from "./notice";

describe("noticeDuration", () => {
  it("bleibt bei kurzen Meldungen mindestens 4 Sekunden", () => {
    expect(noticeDuration("Nachricht gesendet.")).toBe(4_000);
  });
  it("gibt längeren Meldungen mehr Zeit, aber höchstens 10 Sekunden", () => {
    expect(noticeDuration("x".repeat(100))).toBe(7_000);
    expect(noticeDuration("x".repeat(1000))).toBe(10_000);
  });
});
