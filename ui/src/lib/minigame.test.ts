import { describe, expect, it, vi } from "vitest";
import { GROUND, PER_LEVEL, SHIELD_SECS, UNLOCK, W, jump, levelFor, newState, release, secretWatcher, spawnTable, step, thiefComing } from "./minigame";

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

  it("Stufen steigen mit den Zustellungen und schalten Gegner frei", () => {
    expect(levelFor(0)).toBe(1);
    expect(levelFor(PER_LEVEL)).toBe(2);
    const kinds = (lv: number) => spawnTable(lv).map(([k]) => k);
    expect(kinds(1)).toEqual(["box", "dog", "fence"]);
    expect(kinds(UNLOCK.senior)).toContain("senior");
    expect(kinds(UNLOCK.parcel)).toEqual(expect.arrayContaining(["parcel", "chaser"]));
    expect(kinds(UNLOCK.thief)).toContain("thief");
  });

  it("Paket zählt doppelt und hebt die Stufe", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = PER_LEVEL - 1;
    s.things.push({ kind: "parcel", x: 104, y: GROUND - 46, w: 38, h: 46, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.delivered).toBe(PER_LEVEL + 1);
    expect(s.level).toBe(2);
  });

  it("Dieb klaut Post, kostet aber kein Herz", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = 5;
    s.things.push({ kind: "thief", x: 110, y: GROUND - 38, w: 24, h: 38, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.delivered).toBe(2);
    expect(s.hearts).toBe(3);
  });

  it("Verfolger kommt von hinten; wer hochspringt, wird überholt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "chaser", x: -60, y: GROUND - 40, w: 26, h: 40, done: false, vx: -(s.speed + 200) });
    let jumped = false;
    for (let i = 0; i < 420; i++) {
      const c = s.things[0];
      if (!jumped && c && c.x > 30) { jump(s); jumped = true; }
      step(s, 1 / 60);
    }
    expect(s.hearts).toBe(3);
    expect(s.things.length).toBe(0);
  });

  it("Senior mit Rollator kostet ein Herz", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "senior", x: 112, y: GROUND - 40, w: 44, h: 40, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(2);
  });
});

describe("Minispiel: Warnung, Drohnen, Pinguin", () => {
  it("Dieb startet außerhalb und wird vorher angekündigt", () => {
    const s = newState(); s.phase = "run"; s.level = UNLOCK.thief; s.nextSpawn = 0;
    // Zufall so wählen, dass der Dieb gezogen wird (letzter Eintrag vor Drohne/Pinguin ist egal: wir suchen ihn).
    let r = 0;
    for (; r < 1; r += 0.01) {
      const t = newState(); t.phase = "run"; t.level = UNLOCK.thief; t.nextSpawn = 0;
      step(t, 1 / 60, () => r);
      if (t.things[0]?.kind === "thief") break;
    }
    step(s, 1 / 60, () => r);
    expect(s.things[0].kind).toBe("thief");
    expect(thiefComing(s)).toBe(true);
    s.nextSpawn = 1e9;
    let seen = false;
    for (let i = 0; i < 120 && !seen; i++) { step(s, 1 / 60); seen = s.things.some((t) => t.kind === "thief" && t.x <= W); }
    expect(seen).toBe(true);
    expect(thiefComing(s)).toBe(false);
  });

  it("Drohne wirft Elektroschrott ab, der auf dem Boden liegen bleibt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "drone", x: 500, y: 26, w: 40, h: 16, done: false, vx: 0, dropAt: 480 });
    for (let i = 0; i < 60; i++) step(s, 1 / 60, () => 0.9);
    const junk = s.things.find((t) => t.kind === "monitor" || t.kind === "bluescreen");
    expect(junk).toBeDefined();
    expect(junk!.y).toBe(GROUND - junk!.h);
  });

  it("Pinguin gibt Postrüstung: kein Schaden, bis sie abläuft", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "tux", x: 110, y: GROUND - 30, w: 24, h: 28, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.shield).toBeGreaterThan(SHIELD_SECS - 0.1);
    s.things.push({ kind: "bluescreen", x: 110, y: GROUND - 24, w: 30, h: 24, done: false, vx: 0, vy: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(3);
    s.delivered = 5;
    s.things.push({ kind: "thief", x: 110, y: GROUND - 38, w: 24, h: 38, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.delivered).toBe(5);
    run(s, SHIELD_SECS);
    expect(s.shield).toBe(0);
    s.things.push({ kind: "monitor", x: 110, y: GROUND - 24, w: 30, h: 24, done: false, vx: 0, vy: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(2);
  });

  it("Drohnen ab ihrer Stufe, Pinguine ab Stufe 2", () => {
    const kinds = (lv: number) => spawnTable(lv).map(([k]) => k);
    expect(kinds(UNLOCK.drone - 1)).not.toContain("drone");
    expect(kinds(UNLOCK.drone)).toContain("drone");
    expect(kinds(UNLOCK.tux)).toContain("tux");
  });
});
