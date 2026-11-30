import { describe, expect, it, vi } from "vitest";
import { GROUND, jump, newState, release, secretWatcher, step } from "./minigame";

const run = (s: ReturnType<typeof newState>, secs: number) => { for (let i = 0; i < secs * 60; i++) step(s, 1 / 60, () => 0.99); };

describe("Minispiel", () => {
  it("springt und landet wieder auf dem Boden", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    jump(s);
    step(s, 0.1);
    expect(s.y).toBeLessThan(GROUND - 42);
    run(s, 2);
    expect(s.y).toBe(GROUND - 42);
    expect(s.jumping).toBe(false);
  });

  it("kurzes Antippen springt niedriger als gedrückt halten", () => {
    const peak = (hold: boolean) => {
      const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
      jump(s); step(s, 1 / 60); if (!hold) release(s);
      let top = s.y; for (let i = 0; i < 60; i++) { step(s, 1 / 60); top = Math.min(top, s.y); }
      return top;
    };
    expect(peak(false)).toBeGreaterThan(peak(true) + 60);
  });

  it("Briefkasten berühren stellt zu, verpassen kostet ein Herz", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "box", x: 104, y: GROUND - 60, w: 30, h: 22, done: false, vx: 0 });
    s.y = GROUND - 80;
    step(s, 1 / 60);
    expect(s.delivered).toBe(1);
    s.things.push({ kind: "box", x: 60, y: GROUND - 128, w: 30, h: 22, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(2);
  });

  it("drei Treffer beenden das Spiel und merken den Rekord", () => {
    const s = newState(0); s.phase = "run"; s.delivered = 4; s.nextSpawn = 1e9;
    for (let i = 0; i < 3; i++) {
      s.hurt = 0;
      s.things.push({ kind: "dog", x: 110, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0 });
      step(s, 1 / 60);
    }
    expect(s.phase).toBe("over");
    expect(s.best).toBe(4);
  });

  it("erkennt das geheime Wort", () => {
    const found = vi.fn();
    const watch = secretWatcher(found);
    for (const key of "briefkarsten") watch({ key } as KeyboardEvent);
    expect(found).toHaveBeenCalledOnce();
  });
});
