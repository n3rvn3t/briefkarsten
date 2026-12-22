import { describe, expect, it, test, vi } from "vitest";
import { BANNER_SECS, MANHOLE_W, GROUND, LEVEL_SECS, SHIELD_SECS, UNLOCK, W, jump, levelFor, newState, release, secretWatcher, spawnTable, step, chaserComing, BONUS_AFTER, bonusActive, POISON_SECS, SENIOR_FUME, ROB, dogJumpChance, NEWS, BOX_DOUBLE, BOX_HEIGHTS, SENIOR_WARN, seniorWarning, DOG_COATS, MAX_LEVEL, PIGEON_HEART, DOG_GROWL, ROB_PARCELS, PARCEL_MAX, fenceWidths, CAR_SIZES, LIZARD_SAYINGS, LIZARD_WINDOWS, SHOUT_SECS, levelItems, BOXES_PER_LEVEL, DOG_LUNGE, CAR_DRIVE, CAR_SPEED, ROBOT_H, ROBOT_W, ROBOT_WALK, ROBOT_CHARGE, LASER_SPEED, COMET_CRATER, COMET_WEIGHT, COMET_MIN, COMET_MAX, cometCrater, type Thing, heroAt, heroTitle, nextHero, toHex, tapCounter, GOD_TAPS, W as GW, INTRO_BOOST, enemyShare, GIFT_POINTS, threats, MAX_THREATS, FREEZE_SECS, skyWeather, FEATURED, DUST_W, ZAP_SECS } from "./minigame";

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

  it("Briefkasten berühren stellt zu, verpassen kostet kein Herz, beendet aber die Serie", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "box", x: 104, y: GROUND - 60, w: 30, h: 22, done: false, vx: 0 });
    s.y = GROUND - 80;
    step(s, 1 / 60);
    expect(s.delivered).toBe(1);
    expect(s.streak).toBe(1);
    s.things.push({ kind: "box", x: 60, y: GROUND - 128, w: 30, h: 22, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(3);
    expect(s.streak).toBe(0);
  });

  it("nach zehn Treffern in Folge zählt jede Zustellung doppelt, bis zum nächsten Fehler", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    const box = () => { s.things.push({ kind: "box", x: 104, y: GROUND - 60, w: 30, h: 22, done: false, vx: 0 }); s.y = GROUND - 80; s.vy = 0; step(s, 1 / 60); };
    for (let i = 0; i < BONUS_AFTER; i++) box();
    expect(s.delivered).toBe(BONUS_AFTER);
    expect(bonusActive(s)).toBe(true);
    box();
    expect(s.delivered).toBe(BONUS_AFTER + 2);
    s.carrying = 1;
    s.things.push({ kind: "parcel", x: 104, y: GROUND - 46, w: 38, h: 46, done: false, vx: 0 });
    s.y = GROUND - 42; step(s, 1 / 60);
    expect(s.delivered).toBe(BONUS_AFTER + 6);
    // Treffer durch einen Hund beendet den Bonus.
    s.y = GROUND - 42; s.vy = 0;
    s.things.push({ kind: "dog", x: 110, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(2);
    expect(bonusActive(s)).toBe(false);
    box();
    expect(s.delivered).toBe(BONUS_AFTER + 7);
  });

  it("Doppelsprung: einmal in der Luft nachspringen, nicht öfter", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    jump(s); for (let i = 0; i < 20; i++) step(s, 1 / 60);
    const before = s.vy;
    jump(s);
    expect(s.vy).toBeLessThan(before);
    expect(s.doubled).toBe(true);
    for (let i = 0; i < 10; i++) step(s, 1 / 60);
    const v = s.vy; jump(s);
    expect(s.vy).toBe(v);
    run(s, 2);
    expect(s.doubled).toBe(false);
  });

  it("wer auf Gegner springt, wirft sie um und nimmt keinen Schaden", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.y = GROUND - 42 - 22 - 4; s.vy = 300; s.jumping = true;
    s.things.push({ kind: "dog", x: 100, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0 });
    for (let i = 0; i < 5 && !s.things[0].done; i++) step(s, 1 / 60);
    expect(s.hearts).toBe(3);
    expect(s.things[0].knocked).toBeDefined();
    expect(s.vy).toBeLessThan(0);
  });

  it("mit Postrüstung fallen berührte Gegner um", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.shield = 3;
    s.things.push({ kind: "senior", x: 112, y: GROUND - 40, w: 44, h: 40, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.hearts).toBe(3);
    expect(s.things[0].knocked).toBeDefined();
  });

  it("Godmode: kein Schaden, nichts geklaut, kein Sturz in den Gully", () => {
    const s = newState(0); s.phase = "run"; s.delivered = 20; s.nextSpawn = 1e9; s.god = true;
    for (const kind of ["dog", "thief"] as const) {
      s.hurt = 0;
      s.things.push({ kind, x: 110, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0 });
      step(s, 1 / 60);
    }
    s.things = [{ kind: "manhole", x: 104, y: GROUND, w: 34, h: 44, done: false, vx: 0 }];
    step(s, 1 / 60);
    expect(s.hearts).toBe(3);
    expect(s.delivered).toBe(20);
    expect(s.phase).toBe("run");
  });

  it("Godmode schaltet erst beim zehnten G in Folge um", () => {
    const tap = tapCounter();
    const hits = Array.from({ length: GOD_TAPS }, (_, i) => tap(i * 200));
    expect(hits.slice(0, -1).every((h) => !h)).toBe(true);
    expect(hits.at(-1)).toBe(true);
    // Zu lange Pause: Zählung beginnt von vorn.
    const slow = tapCounter();
    for (let i = 0; i < GOD_TAPS - 1; i++) slow(i * 200);
    expect(slow(10_000)).toBe(false);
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

  it("Stufen steigen nach Zeit und schalten Gegner frei", () => {
    expect(levelFor(0)).toBe(1);
    expect(levelFor(LEVEL_SECS - 0.1)).toBe(1);
    expect(levelFor(LEVEL_SECS)).toBe(2);
    const kinds = (lv: number) => spawnTable(lv).map(([k]) => k);
    expect(kinds(1)).toEqual(["dog", "fence"]);
    expect(kinds(UNLOCK.senior)).toContain("senior");
    expect(kinds(UNLOCK.parcel)).toContain("thief");
    expect(kinds(UNLOCK.chaser)).toContain("chaser");
  });

  it("Paket zählt doppelt, hebt die Stufe aber nicht", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = 7; s.carrying = 1;
    s.things.push({ kind: "parcel", x: 104, y: GROUND - 46, w: 38, h: 46, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.delivered).toBe(9);
    expect(s.level).toBe(1);
  });

  it("jede Stufe dauert gleich lang, unabhängig von den Punkten", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = 500;
    step(s, 1 / 60);
    expect(s.level).toBe(1);
    s.t = LEVEL_SECS * 3 - 0.01; step(s, 1 / 60);
    expect(s.level).toBe(4);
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
  it("Ausrufezeichen kündigt Verfolger an, nicht Diebe", () => {
    const find = (kind: string) => {
      for (let r = 0; r < 1; r += 0.01) {
        const t = newState(); t.phase = "run"; t.level = UNLOCK.chaser; t.nextSpawn = 0;
        step(t, 1 / 60, () => r);
        if (t.things[0]?.kind === kind) return t;
      }
      throw new Error(kind);
    };
    const thief = find("thief");
    expect(chaserComing(thief)).toBe(false);
    expect(thief.things[0].x).toBeLessThanOrEqual(W + 20);
    const s = find("chaser");
    expect(chaserComing(s)).toBe(true);
    s.nextSpawn = 1e9;
    let seen = false;
    for (let i = 0; i < 120 && !seen; i++) { step(s, 1 / 60); seen = s.things.some((t) => t.kind === "chaser" && t.x + t.w >= 0); }
    expect(seen).toBe(true);
    expect(chaserComing(s)).toBe(false);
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
    const s = newState(0, "kerstin"); s.phase = "run"; s.nextSpawn = 1e9;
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
  it("wütender Senior wirft den Rollator, der dem Postboten entgegenfliegt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.level = 2;
    const senior: Thing = { kind: "senior", x: 400, y: GROUND - 40, w: 44, h: 40, done: false, vx: -25, throwAt: 397 };
    s.things.push(senior);
    step(s, 1 / 60);
    expect(senior.angry).toBe(0);
    for (let i = 0; i < SENIOR_FUME * 60 + 2; i++) step(s, 1 / 60);
    expect(senior.thrown).toBe(true);
    const rollator = s.things.find((t) => t.kind === "rollator")!;
    expect(rollator).toBeDefined();
    const x0 = rollator.x;
    step(s, 1 / 60);
    expect(rollator.x).toBeLessThan(x0);
    // Trifft er, kostet es ein Herz.
    rollator.x = 110; rollator.y = s.y + 10; rollator.vy = 0;
    s.vy = 0;
    step(s, 1 / 60);
    expect(s.hearts).toBe(2);
  });

  it("Senioren ohne Wurfziel bleiben friedlich", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    const senior = { kind: "senior" as const, x: 400, y: GROUND - 40, w: 44, h: 40, done: false, vx: -25 };
    s.things.push(senior);
    for (let i = 0; i < 60; i++) step(s, 1 / 60);
    expect(s.things.some((t) => t.kind === "rollator")).toBe(false);
  });

  it("Brieftaube lässt einen Giftbrief fallen, der vergiftet und den Doppelsprung sperrt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "pigeon", x: 300, y: 40, w: 30, h: 18, done: false, vx: -70, dropAt: 299 });
    step(s, 1 / 60);
    const letter = s.things.find((t) => t.kind === "poison")!;
    expect(letter).toBeDefined();
    letter.x = 110; letter.y = s.y + 10; letter.vy = 0;
    step(s, 1 / 60);
    expect(s.poison).toBeGreaterThan(POISON_SECS - 0.1);
    expect(s.hearts).toBe(3);
    jump(s); step(s, 0.05);
    const vy = s.vy;
    jump(s);
    expect(s.vy).toBe(vy);
    // Nach Ablauf geht der Doppelsprung wieder.
    run(s, POISON_SECS + 1);
    expect(s.poison).toBe(0);
    jump(s); step(s, 0.05); jump(s);
    expect(s.doubled).toBe(true);
  });

  it("Brieftauben gibt es erst später", () => {
    expect(spawnTable(UNLOCK.pigeon - 1).some(([k]) => k === "pigeon")).toBe(false);
    expect(spawnTable(UNLOCK.pigeon).some(([k]) => k === "pigeon")).toBe(true);
  });
  it("Vulkan und Kometen kommen in den letzten Stufen", () => {
    expect(spawnTable(UNLOCK.lava - 1).some(([k]) => k === "lava")).toBe(false);
    expect(spawnTable(UNLOCK.lava).some(([k]) => k === "lava")).toBe(true);
    expect(spawnTable(UNLOCK.comet - 1).some(([k]) => k === "comet")).toBe(false);
    expect(spawnTable(UNLOCK.comet).some(([k]) => k === "comet")).toBe(true);
    expect(levelFor(LEVEL_SECS * 20 - 0.1)).toBe(MAX_LEVEL);
    expect(levelFor(LEVEL_SECS * 20)).toBe(MAX_LEVEL + 1);
  });
  it("in die Lavagrube treten kostet ein Herz und schleudert hoch, drüberspringen nicht", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "lava", x: 100, y: GROUND, w: 60, h: 44, done: false, vx: 0 });
    step(s, 0.01);
    expect(s.hearts).toBe(2);
    expect(s.vy).toBeLessThan(0);
    const t = newState(); t.phase = "run"; t.nextSpawn = 1e9;
    t.things.push({ kind: "lava", x: 100, y: GROUND, w: 60, h: 44, done: false, vx: 0 });
    jump(t); step(t, 0.01);
    expect(t.hearts).toBe(3);
  });
  it("Komet trifft im Flug, schlägt sonst ein und bleibt als brennender Krater", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "comet", x: 600, y: 0, w: 22, h: 22, done: false, vx: 0, fall: 400 });
    for (let i = 0; i < 100; i++) step(s, 0.01);
    const c = s.things.find((t) => t.kind === "comet")!;
    expect(c.impact).toBeDefined();
    expect(c.w).toBe(cometCrater(22));
    expect(s.hearts).toBe(3);
    const t = newState(); t.phase = "run"; t.nextSpawn = 1e9;
    t.things.push({ kind: "comet", x: 112, y: GROUND - 60, w: 22, h: 22, done: false, vx: 0, fall: 400 });
    step(t, 0.02);
    expect(t.hearts).toBe(2);
  });
  it("Krater brennt: wer hineinläuft, verliert ein Herz, wer springt, nicht", () => {
    const crater = (): Thing => ({ kind: "comet", x: 160, y: GROUND - 22, w: COMET_CRATER, h: 22, done: false, vx: 0, fall: 300, impact: 0 });
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.speed = 300;
    s.things.push(crater());
    for (let i = 0; i < 60; i++) step(s, 1 / 60);
    expect(s.hearts).toBe(2);
    const j = newState(); j.phase = "run"; j.nextSpawn = 1e9; j.speed = 300;
    j.things.push(crater());
    jump(j);
    for (let i = 0; i < 60; i++) step(j, 1 / 60);
    expect(j.hearts).toBe(3);
    // Über den größten Krater kommt man mit Doppelsprung.
    const big = newState(); big.phase = "run"; big.nextSpawn = 1e9; big.speed = 300;
    big.things.push({ ...crater(), w: cometCrater(COMET_MAX) });
    jump(big);
    for (let i = 0; i < 90; i++) { if (i === 20) jump(big); step(big, 1 / 60); }
    expect(big.hearts).toBe(3);
  });
  it("Kometen sind verschieden groß, der Krater wächst mit", () => {
    const s = newState(); s.phase = "run"; s.level = UNLOCK.comet; s.t = (UNLOCK.comet - 1) * LEVEL_SECS + 10; s.banner = 99; s.shield = 1e9;
    const sizes = new Set<number>();
    const rnd = (() => { let x = 11; return () => ((x = (x * 16807) % 2147483647) / 2147483647); })();
    for (let i = 0; i < 60 * 120; i++) {
      step(s, 1 / 60, rnd); s.hearts = 3; s.phase = "run";
      for (const th of s.things) if (th.kind === "comet" && th.impact === undefined) sizes.add(th.w);
    }
    expect(Math.min(...sizes)).toBeGreaterThanOrEqual(COMET_MIN);
    expect(Math.max(...sizes)).toBeLessThanOrEqual(COMET_MAX);
    expect(Math.max(...sizes) - Math.min(...sizes)).toBeGreaterThan(10);
    expect(cometCrater(COMET_MAX)).toBeGreaterThan(cometCrater(COMET_MIN) + 30);
    // Die größten Krater sind breiter als jede Lavagrube (bis 80 Pixel).
    expect(cometCrater(COMET_MAX)).toBeGreaterThan(100);
  });
  it("Kometen in Stufe 9 kommen wirklich an", () => {
    // Früher startete der Komet rechts außerhalb und wurde sofort aussortiert.
    const s = newState(); s.phase = "run"; s.t = (UNLOCK.comet - 1) * LEVEL_SECS + 10; s.level = UNLOCK.comet; s.banner = 99;
    s.shield = 1e9;
    let seen = 0, landed = 0;
    const rnd = (() => { let x = 7; return () => ((x = (x * 16807) % 2147483647) / 2147483647); })();
    for (let i = 0; i < 60 * 60; i++) {
      step(s, 1 / 60, rnd);
      s.hearts = 3; s.phase = "run";
      for (const th of s.things) if (th.kind === "comet") {
        if (th.x < W && th.y > 0) seen++;
        if (th.impact !== undefined && th.impact < 1 / 60 + 1e-9) landed++;
      }
    }
    expect(seen).toBeGreaterThan(0);
    expect(landed).toBeGreaterThan(2);
    expect(spawnTable(UNLOCK.comet).find(([k]) => k === "comet")![1]).toBe(COMET_WEIGHT * INTRO_BOOST);
  });
  it("Figurenauswahl: Briefkarsten links, Briefkerstin rechts", () => {
    expect(newState().hero).toBe("karsten");
    expect(newState(0, "kerstin").hero).toBe("kerstin");
    expect(heroAt(GW / 2 - 130, 150)).toBe("karsten");
    expect(heroAt(GW / 2, 150)).toBe("kerstin");
    expect(heroAt(GW / 2 + 130, 150)).toBe("bot");
    expect(heroAt(GW / 2 - 65, 150)).toBeNull();
    expect(heroAt(GW / 2 - 130, 20)).toBeNull();
    expect(heroTitle("bot")).toBe("Briefbot, der Postroboter");
    expect(nextHero("karsten")).toBe("kerstin");
    expect(nextHero("bot")).toBe("karsten");
    expect(nextHero("karsten", -1)).toBe("bot");
    expect(heroTitle("kerstin")).toBe("Briefkerstin, die Postbotin");
  });
});

test("toHex wandelt berechnete Farben um", () => {
  expect(toHex("rgb(34, 35, 38)")).toBe("#222326");
  expect(toHex("color(srgb 0.133333 0.137255 0.14902)")).toBe("#222326");
  expect(toHex("#FFFFFF")).toBe("#ffffff");
  expect(toHex("color-mix(in srgb, red 50%, blue)")).toBeNull();
});

describe("Minispiel: Runde 2", () => {
  it("Dieb und Verfolger nehmen fünf Briefe und ein Herz", () => {
    for (const kind of ["thief", "chaser"] as const) {
      const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = 12;
      s.things.push({ kind, x: 110, y: GROUND - 38, w: 24, h: 38, done: false, vx: 0 });
      step(s, 1 / 60);
      expect(s.delivered).toBe(12 - ROB);
      expect(s.hearts).toBe(2);
    }
  });

  it("Dieb nimmt nicht mehr Briefe, als da sind", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.delivered = 2;
    s.things.push({ kind: "thief", x: 110, y: GROUND - 38, w: 24, h: 38, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.delivered).toBe(0);
    expect(s.hearts).toBe(2);
  });

  it("Hunde springen je Stufe häufiger, höchstens zu 75 %", () => {
    const dogs = (level: number) => {
      let seed = 7;
      const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
      let n = 0, leap = 0;
      for (let i = 0; i < 3000; i++) {
        const t = newState(); t.phase = "run"; t.level = level; t.nextSpawn = 0; t.planLevel = level;
        step(t, 1 / 60, rnd);
        const d = t.things.find((x) => x.kind === "dog");
        if (d) { n++; if (d.leapAt !== undefined) leap++; }
      }
      return { n, leap };
    };
    expect([1, 2, 3, 7, 8, 10].map(dogJumpChance)).toEqual([0.1, 0.2, 0.30000000000000004, 0.7000000000000001, 0.75, 0.75]);
    for (const level of [1, 3, 10]) {
      const r = dogs(level);
      expect(r.n).toBeGreaterThan(0);
      expect(Math.abs(r.leap / r.n - dogJumpChance(level))).toBeLessThan(0.1);
    }
  });

  it("Springender Hund hebt ab und landet wieder", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "dog", x: 400, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0, leapAt: 390 });
    let top = GROUND;
    for (let i = 0; i < 90; i++) { step(s, 1 / 60); const d = s.things.find((x) => x.kind === "dog"); if (d) top = Math.min(top, d.y); }
    expect(top).toBeLessThan(GROUND - 22 - 40);
  });

  it("Springender Hund hechtet im Bogen auf den Postboten zu", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.speed = 0;
    s.things.push({ kind: "dog", x: 500, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0, leapAt: 495, leapV: -400 });
    const d = s.things.find((x) => x.kind === "dog")!;
    while (d.vy === undefined) step(s, 1 / 60);
    const x0 = d.x;
    for (let i = 0; i < 20; i++) step(s, 1 / 60);
    expect(d.y).toBeLessThan(GROUND - 22);
    expect(x0 - d.x).toBeGreaterThan(DOG_LUNGE * 20 / 60 - 2);
  });

  it("Autos fahren erst ab ihrer Stufe entgegen, unterschiedlich schnell", () => {
    const cars = (level: number) => {
      let seed = 11;
      const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
      const out: number[] = [];
      for (let i = 0; i < 3000; i++) {
        const t = newState(); t.phase = "run"; t.level = level; t.nextSpawn = 0; t.planLevel = level;
        step(t, 1 / 60, rnd);
        const c = t.things.find((x) => x.kind === "car");
        if (c) out.push(c.vx);
      }
      return out;
    };
    const early = cars(UNLOCK.carDrive - 1);
    expect(early.length).toBeGreaterThan(0);
    expect(early.every((v) => v === 0)).toBe(true);
    const late = cars(UNLOCK.carDrive);
    const driving = late.filter((v) => v > 0);
    expect(driving.length / late.length).toBeGreaterThan(CAR_DRIVE - 0.15);
    expect(driving.length / late.length).toBeLessThan(CAR_DRIVE + 0.15);
    expect(Math.min(...driving)).toBeGreaterThanOrEqual(CAR_SPEED[0]);
    expect(Math.max(...driving)).toBeLessThanOrEqual(CAR_SPEED[1]);
    expect(Math.max(...driving) - Math.min(...driving)).toBeGreaterThan(60);
  });

  it("Jede Stufe ab 2 hat eine Ansage", () => {
    for (let l = 2; l <= MAX_LEVEL; l++) expect(NEWS[l], `Stufe ${l}`).toBeTruthy();
    for (const items of Object.values(NEWS)) for (const n of items) expect(n.hint.length, n.label).toBeGreaterThan(5);
  });
});

describe("Minispiel: Runde 3", () => {
  it("erst Diebe, eine Stufe später Verfolger", () => {
    expect(UNLOCK.chaser).toBe(UNLOCK.thief + 1);
    expect(spawnTable(UNLOCK.thief).some(([k]) => k === "chaser")).toBe(false);
    expect(spawnTable(UNLOCK.chaser).some(([k]) => k === "chaser")).toBe(true);
    expect(LEVEL_SECS).toBe(30);
  });

  it("Briefkästen: einfacher Sprung reicht für alle außer den ganz hohen", () => {
    const reach = (double: boolean) => {
      const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
      jump(s);
      let top = s.y, used = false;
      for (let i = 0; i < 120; i++) {
        step(s, 1 / 120);
        if (double && !used && s.vy >= 0) { jump(s); used = true; }
        top = Math.min(top, s.y);
      }
      return top;
    };
    const single = reach(false), dbl = reach(true);
    for (const h of BOX_HEIGHTS) expect(single).toBeLessThan(GROUND - h + 22);
    expect(single).toBeGreaterThan(GROUND - BOX_DOUBLE + 22);
    expect(dbl).toBeLessThan(GROUND - BOX_DOUBLE + 22);
  });

  it("Ausrufezeichen über dem Senior kurz vor dem Wurf", () => {
    const th: Thing = { kind: "senior", x: 600, y: GROUND - 40, w: 44, h: 40, done: false, vx: -25, throwAt: 400 };
    expect(seniorWarning(th)).toBe(false);
    th.x = 400 + SENIOR_WARN;
    expect(seniorWarning(th)).toBe(true);
    th.thrown = true;
    expect(seniorWarning(th)).toBe(false);
    expect(seniorWarning({ ...th, thrown: false, throwAt: undefined })).toBe(false);
  });

  it("Hunde haben verschiedene Fellfarben", () => {
    const coats = new Set<number>();
    for (let r = 0; r < 1; r += 0.01) {
      const t = newState(); t.phase = "run"; t.nextSpawn = 0;
      step(t, 1 / 60, () => r);
      const d = t.things.find((x) => x.kind === "dog");
      if (d) coats.add(d.coat!);
    }
    expect(DOG_COATS.length).toBe(5);
    expect(coats.size).toBeGreaterThan(1);
  });
});

describe("Minispiel: Herzen von Brieftauben", () => {
  const drop = (hearts: number, r: number) => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.hearts = hearts;
    s.things.push({ kind: "pigeon", x: 300, y: 40, w: 30, h: 18, done: false, vx: -70, dropAt: 299 });
    step(s, 1 / 60, () => r);
    return s;
  };

  it("wirft nur ein Herz ab, wenn schon Herzen fehlen", () => {
    expect(drop(3, 0).things.some((t) => t.kind === "heart")).toBe(false);
    expect(drop(3, 0).things.some((t) => t.kind === "poison")).toBe(true);
    expect(drop(2, 0).things.some((t) => t.kind === "heart")).toBe(true);
  });

  it("Herz kommt mit 20 % Chance", () => {
    expect(PIGEON_HEART).toBe(0.2);
    expect(drop(1, 0.19).things.some((t) => t.kind === "heart")).toBe(true);
    expect(drop(1, 0.21).things.some((t) => t.kind === "heart")).toBe(false);
  });

  it("Einsammeln füllt ein Herz auf, höchstens bis zum Maximum", () => {
    const s = drop(2, 0);
    const heart = s.things.find((t) => t.kind === "heart")!;
    heart.x = 110; heart.y = s.y + 10; heart.vy = 0;
    step(s, 1 / 60, () => 0.99);
    expect(s.hearts).toBe(3);
    expect(s.poison).toBe(0);
    heart.done = false;
    step(s, 1 / 60, () => 0.99);
    expect(s.hearts).toBe(3);
  });
});

describe("Minispiel: knurrende Hunde", () => {
  it("knurrt im Laufen, ohne stehen zu bleiben, und springt langsam und flach", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "dog", x: 600, y: GROUND - 22, w: 34, h: 22, done: false, vx: 80, leapAt: 595, leapV: -410 });
    step(s, 1 / 60);
    const d = s.things.find((x) => x.kind === "dog")!;
    expect(d.growl).toBeDefined();
    expect(d.vx).toBe(80);
    const x0 = d.x;
    expect(s.pops.some((p) => p.text === "Grrr!")).toBe(true);
    // Während des Knurrens noch am Boden.
    for (let i = 0; i < Math.floor(DOG_GROWL * 60) - 3; i++) step(s, 1 / 60);
    expect(d.y).toBe(GROUND - 22);
    // Er rennt währenddessen weiter auf den Postboten zu.
    expect(x0 - d.x).toBeGreaterThan((s.speed + 80) * (DOG_GROWL - 4 / 60) - 2);
    let top = GROUND, air = 0;
    for (let i = 0; i < 120; i++) { step(s, 1 / 60); top = Math.min(top, d.y); if (d.y < GROUND - 22) air++; }
    expect(GROUND - 22 - top).toBeLessThan(80);
    expect(GROUND - 22 - top).toBeGreaterThan(30);
    // Langsamer als der Postbote: deutlich mehr als eine halbe Sekunde in der Luft.
    expect(air / 60).toBeGreaterThan(0.55);
  });

  it("springt in der rechten Bildhälfte ab", () => {
    let seed = 3;
    const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
    for (const speed of [260, 450, 720]) {
      for (let i = 0; i < 200; i++) {
        const t = newState(); t.phase = "run"; t.level = MAX_LEVEL; t.nextSpawn = 0; t.speed = speed; t.t = (speed - 250) / 4;
        step(t, 1 / 60, rnd);
        const d = t.things.find((x) => x.kind === "dog" && x.leapAt !== undefined);
        if (!d) continue;
        // Absprungstelle = Beginn des Knurrens minus die Strecke, die der Hund währenddessen läuft.
        if (d.leapAt! < W - 20) expect(d.leapAt! - (t.speed + d.vx) * DOG_GROWL).toBeGreaterThanOrEqual(W / 2 - 1);
        expect(d.leapAt!).toBeLessThanOrEqual(W);
      }
    }
  });
});

describe("Minispiel: Pakete einsammeln", () => {
  const run = () => { const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; return s; };
  const pickup = (s: ReturnType<typeof newState>) => {
    s.things.push({ kind: "pickup", x: 108, y: GROUND - 18, w: 22, h: 18, done: false, vx: 0 });
    s.y = GROUND - 42; s.vy = 0; step(s, 1 / 60);
  };
  const box = (s: ReturnType<typeof newState>) => {
    s.things.push({ kind: "parcel", x: 104, y: GROUND - 46, w: 38, h: 46, done: false, vx: 0 });
    s.y = GROUND - 42; s.vy = 0; step(s, 1 / 60);
  };

  it("Pakete werden eingesammelt und am Paketkasten abgegeben (je 2 Punkte)", () => {
    const s = run();
    pickup(s); pickup(s);
    expect(s.carrying).toBe(2);
    expect(s.delivered).toBe(0);
    box(s);
    expect(s.carrying).toBe(0);
    expect(s.delivered).toBe(4);
  });

  it("ohne Paket bringt der Kasten nichts und beendet keine Serie", () => {
    const s = run(); s.streak = 3;
    box(s);
    expect(s.delivered).toBe(0);
    expect(s.streak).toBe(3);
  });

  it("höchstens PARCEL_MAX Pakete auf einmal", () => {
    const s = run();
    for (let i = 0; i < PARCEL_MAX + 2; i++) pickup(s);
    expect(s.carrying).toBe(PARCEL_MAX);
  });

  it("Dieb und Verfolger klauen getragene Pakete: 10 Punkte Abzug", () => {
    for (const kind of ["thief", "chaser"] as const) {
      const s = run(); s.delivered = 25; s.carrying = 2;
      s.things.push({ kind, x: 110, y: GROUND - 38, w: 24, h: 38, done: false, vx: 0 });
      s.y = GROUND - 42; step(s, 1 / 60);
      expect(s.carrying).toBe(0);
      expect(s.delivered).toBe(25 - ROB_PARCELS);
    }
  });

  it("feste Mengen je Stufe: Briefkästen, Pakete, Paketkästen und Geschenke", () => {
    const count = (l: number, k: string) => levelItems(l).filter((x) => x === k).length;
    for (let l = 1; l <= MAX_LEVEL; l++) expect(count(l, "box")).toBe(BOXES_PER_LEVEL);
    expect(count(UNLOCK.parcel - 1, "pickup")).toBe(0);
    expect(count(UNLOCK.parcel, "pickup")).toBe(4);
    expect(count(UNLOCK.parcel, "parcel")).toBe(2);
    expect(count(15, "gift")).toBe(4);
    expect(count(15, "santa")).toBe(2);
    expect(count(17, "gift")).toBe(0);
    // Ein Paketkasten kommt immer erst nach zwei Paketen.
    const order = levelItems(UNLOCK.parcel).filter((k) => k === "pickup" || k === "parcel");
    expect(order).toEqual(["pickup", "pickup", "parcel", "pickup", "pickup", "parcel"]);
  });

  it("jede Runde bekommt auf jeder Stufe genau diese Dinge zu sehen", () => {
    for (const seed of [3, 17, 99]) {
      let a = seed;
      const rnd = () => ((a = (a * 1103515245 + 12345) % 2147483648) / 2147483648);
      const s = newState(); s.phase = "run"; s.god = true;
      const seen = new Map<number, string[]>();
      const known = new Set<object>();
      while (s.t < 6 * LEVEL_SECS + 4) {
        const lv = s.level;
        step(s, 1 / 60, rnd);
        for (const t of s.things) if (!known.has(t)) {
          known.add(t);
          if (["box", "pickup", "parcel", "gift", "santa"].includes(t.kind)) (seen.get(lv) ?? seen.set(lv, []).get(lv)!).push(t.kind);
        }
      }
      for (let l = 1; l <= 6; l++) expect([...(seen.get(l) ?? [])].sort(), `Seed ${seed} Stufe ${l}`).toEqual([...levelItems(l)].sort());
    }
  });
});

describe("Minispiel: Gullis, Autos, lange Zäune", () => {
  const run = () => { const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; return s; };

  it("Zäune werden ab Stufe 2 breiter, ab Stufe 4 bis zur fünffachen Breite", () => {
    expect(fenceWidths(1)).toEqual([1]);
    expect(fenceWidths(UNLOCK.wideFence)).toEqual([1, 2, 3]);
    expect(fenceWidths(UNLOCK.longFence)).toEqual([1, 2, 3, 5]);
  });

  it("Autos und Gullis kommen erst ab ihrer Stufe", () => {
    const kinds = (lv: number) => spawnTable(lv).map(([k]) => k);
    expect(kinds(1)).not.toContain("car");
    expect(kinds(UNLOCK.car)).toContain("car");
    expect(kinds(UNLOCK.manhole - 1)).not.toContain("manhole");
    expect(kinds(UNLOCK.manhole)).toContain("manhole");
  });

  it("in den offenen Gully fallen ist sofort Game Over, auch mit Postrüstung", () => {
    const s = run(); s.shield = 5;
    s.things.push({ kind: "manhole", x: 104, y: GROUND, w: 34, h: 44, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.phase).toBe("over");
    expect(s.hearts).toBe(0);
  });

  it("über den Gully springen ist sicher", () => {
    const s = run();
    s.things.push({ kind: "manhole", x: 104, y: GROUND, w: 34, h: 44, done: false, vx: 0 });
    s.jumping = true; s.y = GROUND - 120; s.vy = -100;
    step(s, 1 / 60);
    expect(s.phase).toBe("run");
    expect(s.hearts).toBe(3);
  });

  it("gegen ein Auto laufen kostet ein Herz, aufs Dach springen nicht", () => {
    const { w, h } = CAR_SIZES[1];
    const a = run();
    a.things.push({ kind: "car", x: 100, y: GROUND - h, w, h, done: false, vx: 0, coat: 0 });
    step(a, 1 / 60);
    expect(a.hearts).toBe(2);
    const b = run();
    b.things.push({ kind: "car", x: 100, y: GROUND - h, w, h, done: false, vx: 0, coat: 0 });
    b.jumping = true; b.y = GROUND - h - 42 - 2; b.vy = 300;
    step(b, 1 / 60);
    expect(b.hearts).toBe(3);
    expect(b.vy).toBeLessThan(0);
  });
});

describe("Minispiel: Kristall-Echse", () => {
  it("erscheint je Punktebereich genau einmal, an zufälliger Stelle", () => {
    for (let k = 0; k < 20; k++) {
      const s = newState();
      expect(s.lizards).toHaveLength(LIZARD_WINDOWS.length);
      s.lizards.forEach((v, i) => { expect(v).toBeGreaterThanOrEqual(LIZARD_WINDOWS[i][0]); expect(v).toBeLessThanOrEqual(LIZARD_WINDOWS[i][1]); });
    }
    expect(spawnTable(10).some(([k]) => k === "lizard")).toBe(false);
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.lizards = [55, 105];
    const count = () => s.things.filter((t) => t.kind === "lizard").length;
    s.delivered = 54; step(s, 1 / 60); expect(count()).toBe(0);
    s.delivered = 56; step(s, 1 / 60); expect(count()).toBe(1);
    expect(s.pops.some((p) => p.text === "Crystal Lizard!")).toBe(true);
    expect(s.shout).toBeNull();
    step(s, 1 / 60); expect(count()).toBe(1);
    s.delivered = 104; step(s, 1 / 60); expect(count()).toBe(1);
    s.delivered = 106; step(s, 1 / 60); expect(count()).toBe(2);
  });

  it("Erwischen ist harmlos und zeigt einen der Sprüche", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "lizard", x: 112, y: GROUND - 20, w: 42, h: 20, done: false, vx: 0 });
    s.y = GROUND - 42; step(s, 1 / 60, () => 0.4);
    expect(s.hearts).toBe(3);
    expect(LIZARD_SAYINGS).toContain(s.shout?.text);
  });

  it("große Einblendung verschwindet nach SHOUT_SECS", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.lizards = [];
    s.shout = { text: "git gud", t: 0 };
    step(s, SHOUT_SECS / 2); expect(s.shout).not.toBeNull();
    step(s, 0.05); for (let i = 0; i < 80; i++) step(s, 1 / 60);
    expect(s.shout).toBeNull();
  });
});

describe("Minispiel: Stufen-Einblendung", () => {
  it("Jede Ansage ist kurz genug für eine Zeile", () => {
    for (let l = 2; l <= MAX_LEVEL; l++) {
      expect(NEWS[l].length, `Stufe ${l}`).toBeLessThanOrEqual(4);
      for (const n of NEWS[l]) expect(n.label.length, n.label).toBeLessThanOrEqual(22);
    }
  });

  it("Während der Einblendung kommt nichts Neues, danach wieder", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 0;
    s.t = LEVEL_SECS - 0.001;
    step(s, 0.01, () => 0.5);
    expect(s.level).toBe(2);
    const n = s.things.length;
    for (let i = 0; i < Math.floor((BANNER_SECS - 0.05) / 0.01); i++) { s.hearts = 3; step(s, 0.01, () => 0.5); }
    expect(s.things.length).toBe(n);
    for (let i = 0; i < 20; i++) { s.hearts = 3; step(s, 0.01, () => 0.5); }
    expect(s.things.length).toBeGreaterThan(n);
  });
});

describe("Minispiel: breite Gullis", () => {
  it("Gullis sind 68 bis 102 px breit", () => {
    for (const r of [0, 0.5, 0.999]) {
      const s = newState(); s.phase = "run"; s.level = UNLOCK.manhole; s.t = LEVEL_SECS * 2 + 5; s.nextSpawn = 0; s.planLevel = s.level;
      // Zufall so wählen, dass ein Gulli kommt: Gewichte durchsuchen.
      const table = spawnTable(s.level); const total = table.reduce((n, [, w]) => n + w, 0);
      let acc = 0; let pickR = 0;
      for (const [k, w] of table) { if (k === "manhole") { pickR = (acc + w / 2) / total; break; } acc += w; }
      let first = true;
      step(s, 0.001, () => (first ? ((first = false), pickR) : r));
      const m = s.things.find((th) => th.kind === "manhole")!;
      expect(m).toBeTruthy();
      expect(m.w).toBeGreaterThanOrEqual(MANHOLE_W[0]);
      expect(m.w).toBeLessThanOrEqual(MANHOLE_W[1]);
    }
  });
});

describe("Minispiel: Kampfroboter (Stufe 10)", () => {
  const robot = (x: number): Thing => ({ kind: "robot", x, y: GROUND - ROBOT_H, w: ROBOT_W, h: ROBOT_H, done: false, vx: -ROBOT_WALK });

  it("kommt erst in Stufe 10", () => {
    expect(spawnTable(UNLOCK.robot - 1).some(([k]) => k === "robot")).toBe(false);
    expect(spawnTable(UNLOCK.robot).some(([k]) => k === "robot")).toBe(true);
    expect(NEWS[UNLOCK.robot].map((n) => n.icon)).toEqual(["robot", "laser"]);
  });

  it("ist zu hoch für den einfachen Sprung", () => {
    // Höchster Punkt des einfachen Sprungs messen.
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    const ground = s.y;
    jump(s);
    let top = s.y;
    for (let i = 0; i < 120; i++) { step(s, 1 / 120); top = Math.min(top, s.y); }
    expect(ground + 42 - (top + 42)).toBeLessThan(ROBOT_H);
  });

  it("glüht erst auf und schießt dann den Laser auf den Postboten", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.speed = 300; s.t = 0;
    s.things.push(robot(W - 10 - ROBOT_W));
    const r = s.things[0];
    step(s, 1 / 60);
    expect(r.charge).toBeDefined();
    for (let i = 0; i < Math.floor(ROBOT_CHARGE * 60) - 2; i++) step(s, 1 / 60);
    expect(s.things.some((t) => t.kind === "laser")).toBe(false);
    for (let i = 0; i < 4; i++) step(s, 1 / 60);
    const l = s.things.find((t) => t.kind === "laser")!;
    expect(l).toBeDefined();
    // Nach links unten, Richtung Postbote.
    expect(l.bx!).toBeLessThan(0);
    expect(l.by!).toBeGreaterThan(0);
    expect(Math.hypot(l.bx!, l.by!)).toBeCloseTo(LASER_SPEED, 0);
  });

  it("Laserschweif bleibt am Auge, solange er herauskommt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9; s.speed = 600; s.t = 0;
    s.things.push(robot(W - 10 - ROBOT_W));
    const r = s.things[0];
    let l: Thing | undefined;
    for (let i = 0; i < 120 && !l; i++) { step(s, 1 / 60); l = s.things.find((t) => t.kind === "laser"); }
    expect(l).toBeDefined();
    // Schweifanfang wie beim Zeichnen: auf der Linie relativ zum Roboter.
    for (let i = 0; i < 6; i++) {
      step(s, 1 / 60);
      const rx = l!.bx! - l!.rx!, ry = l!.by!, len = Math.hypot(rx, ry);
      const tail = Math.min(150, l!.flown!);
      if (tail >= 150) break;
      expect(l!.x - (rx / len) * tail).toBeCloseTo(r.x + 23, 0);
      expect(l!.y - (ry / len) * tail).toBeCloseTo(r.y + 25, 0);
    }
  });

  it("Laser trifft, wer stehen bleibt", () => {
    const s = newState(); s.phase = "run"; s.nextSpawn = 1e9;
    s.things.push({ kind: "laser", x: 400, y: 60, w: 6, h: 6, done: false, vx: 0, bx: -0, by: 0 });
    const l = s.things[0];
    // Genau auf den Postboten zielen.
    const tx = 110 + 12, ty = GROUND, len = Math.hypot(tx - l.x, ty - l.y);
    l.bx = ((tx - l.x) / len) * LASER_SPEED; l.by = ((ty - l.y) / len) * LASER_SPEED;
    const hearts = s.hearts;
    for (let i = 0; i < 60 && l.impact === undefined; i++) step(s, 1 / 120);
    expect(s.hearts).toBe(hearts - 1);
  });
});

describe("Minispiel: Katastrophen ab Stufe 11", () => {
  const disasters = [
    ["quake", UNLOCK.quake], ["debris", UNLOCK.storm], ["iceblock", UNLOCK.iceblock], ["cloud", UNLOCK.thunder], ["hail", UNLOCK.hail],
    ["boulder", UNLOCK.boulder], ["dust", UNLOCK.sand], ["ufo", UNLOCK.ufo], ["tornado", UNLOCK.tornado], ["blackhole", UNLOCK.blackhole],
  ] as const;
  const ready = (level: number) => {
    const s = newState(); s.phase = "run"; s.level = level; s.t = (level - 1) * LEVEL_SECS + 5; s.banner = 99; s.nextSpawn = 1e9;
    // Ohne festen Plan, damit hier nur die zufälligen Gefahren kommen.
    s.planLevel = level;
    return s;
  };
  /** Erzwingt ein bestimmtes Ding beim nächsten Spawn: Zufallswert so wählen, dass pick() es trifft. */
  const spawnKind = (s: ReturnType<typeof newState>, kind: string) => {
    const t = spawnTable(s.level);
    const total = t.reduce((n, [, w]) => n + w, 0);
    let acc = 0;
    for (const [k, w] of t) { if (k === kind) break; acc += w; }
    const r = (acc + 0.5) / total;
    let first = true;
    s.featured = s.level;
    s.nextSpawn = 0;
    step(s, 1 / 60, () => (first ? ((first = false), r) : 0.5));
  };

  it("geht bis Stufe 20, je Stufe eine neue Katastrophe mit Ankündigung", () => {
    expect(MAX_LEVEL).toBe(20);
    expect(levelFor(LEVEL_SECS * 19 + 1)).toBe(20);
    for (const [kind, level] of disasters) {
      expect(spawnTable(level - 1).some(([k]) => k === kind), kind).toBe(false);
      expect(spawnTable(level).some(([k]) => k === kind), kind).toBe(true);
      expect(NEWS[level].map((n) => n.icon), kind).toContain(kind);
    }
  });

  it("jede Katastrophe erscheint wirklich", () => {
    for (const [kind, level] of disasters) {
      const s = ready(level);
      spawnKind(s, kind);
      expect(s.things.some((t) => t.kind === kind), kind).toBe(true);
    }
  });

  it("Abstände bleiben auch auf Stufe 20 positiv, und schneller als auf Stufe 12 wird es nicht", () => {
    const s = ready(20);
    for (let i = 0; i < 200; i++) { s.nextSpawn = 0; step(s, 1 / 60, Math.random); expect(s.nextSpawn).toBeGreaterThan(50); s.things = []; }
    const a = ready(12); a.t = 2000; step(a, 1 / 60);
    const b = ready(20); b.t = 2000; step(b, 1 / 60);
    expect(b.speed).toBe(a.speed);
  });

  it("Erdbeben: Boden wackelt, wer in die Spalte tritt, verliert ein Herz", () => {
    const s = ready(UNLOCK.quake);
    spawnKind(s, "quake");
    expect(s.shake).toBeGreaterThan(0);
    const q = s.things.find((t) => t.kind === "quake")!;
    q.x = 110 + 12 - q.w / 2;
    step(s, 1 / 120);
    expect(s.hearts).toBe(2);
  });

  it("Sturm: hohe Trümmer fliegen über den stehenden Postboten, tiefe treffen", () => {
    for (const [y, hurt] of [[GROUND - 92, false], [GROUND - 24, true]] as const) {
      const s = ready(UNLOCK.storm);
      s.things.push({ kind: "debris", x: 140, y, w: 26, h: 18, done: false, vx: 240 });
      for (let i = 0; i < 20; i++) step(s, 1 / 120);
      expect(s.hearts < 3, `y ${y}`).toBe(hurt);
    }
  });

  it("Gewitter: Blitz schlägt unter der Wolke ein und hinterlässt eine Strompfütze", () => {
    const s = ready(UNLOCK.thunder);
    s.things.push({ kind: "cloud", x: 400, y: 18, w: 90, h: 36, done: false, vx: 0, strikeAt: 300 });
    for (let i = 0; i < 120 && !s.things.some((t) => t.kind === "scorch"); i++) step(s, 1 / 60);
    const p = s.things.find((t) => t.kind === "scorch")!;
    expect(p).toBeDefined();
    expect(Math.abs(p.x + p.w / 2 - 300)).toBeLessThan(15);
    // Wer hineinläuft, bekommt einen Stromschlag.
    for (let i = 0; i < 120 && s.hearts === 3; i++) step(s, 1 / 60);
    expect(s.hearts).toBe(2);
  });

  it("Hagel: mehrere Körner, die vor dem Postboten im Bild einschlagen", () => {
    const s = ready(UNLOCK.hail);
    spawnKind(s, "hail");
    const stones = s.things.filter((t) => t.kind === "hail");
    expect(stones.length).toBeGreaterThanOrEqual(2);
    s.hearts = 99; s.god = true;
    const landed = new Map<Thing, number>();
    for (let i = 0; i < 300; i++) {
      step(s, 1 / 120);
      for (const h of stones) if (h.impact !== undefined && !landed.has(h)) landed.set(h, h.x);
    }
    expect(landed.size).toBe(stones.length);
    for (const x of landed.values()) { expect(x).toBeGreaterThan(110); expect(x).toBeLessThan(W); }
  });

  it("Tornado macht keinen Schaden, sondern wirbelt den Postboten weit hoch", () => {
    const s = ready(UNLOCK.tornado);
    s.things.push({ kind: "tornado", x: 120, y: GROUND - 150, w: 60, h: 150, done: false, vx: 90 });
    step(s, 1 / 120);
    expect(s.hearts).toBe(3);
    expect(s.swirl).toBeGreaterThan(0);
    let top = s.y;
    for (let i = 0; i < 120; i++) { step(s, 1 / 120); top = Math.min(top, s.y); }
    expect(s.hearts).toBe(3);
    // Deutlich höher als ein normaler Sprung (der endet etwa 130 Pixel über dem Boden).
    expect(GROUND - 42 - top).toBeGreaterThan(200);
  });

  it("Ufo leuchtet und schießt einen grünen Strahl", () => {
    const s = ready(UNLOCK.ufo);
    s.things.push({ kind: "ufo", x: W - 80, y: 40, w: 60, h: 22, done: false, vx: -(s.speed - 160) });
    let l: Thing | undefined;
    for (let i = 0; i < 120 && !l; i++) { step(s, 1 / 60); l = s.things.find((t) => t.kind === "laser"); }
    expect(l?.green).toBe(true);
  });

  it("Sandsturm nimmt nur die Sicht", () => {
    const s = ready(UNLOCK.sand);
    s.things.push({ kind: "dust", x: 0, y: 0, w: 420, h: GROUND, done: false, vx: 180 });
    for (let i = 0; i < 60; i++) step(s, 1 / 60);
    expect(s.hearts).toBe(3);
  });

  it("Schwarzes Loch: schwächere Schwerkraft, höher springen, nur eins zur Zeit", () => {
    const top = (hole: boolean) => {
      const s = ready(UNLOCK.blackhole);
      if (hole) s.things.push({ kind: "blackhole", x: 500, y: 30, w: 46, h: 46, done: false, vx: -(s.speed - 70) });
      jump(s);
      let y = s.y;
      for (let i = 0; i < 60; i++) { step(s, 1 / 120); y = Math.min(y, s.y); }
      return y;
    };
    expect(top(true)).toBeLessThan(top(false) - 20);
    const s = ready(UNLOCK.blackhole);
    spawnKind(s, "blackhole");
    spawnKind(s, "blackhole");
    expect(s.things.filter((t) => t.kind === "blackhole")).toHaveLength(1);
  });
});

describe("Minispiel: Schwarzes Loch", () => {
  it("schwebt man hoch, bleibt aber im Bild", () => {
    const s = newState(); s.phase = "run"; s.level = 20; s.t = 19 * LEVEL_SECS + 5; s.banner = 99; s.nextSpawn = 1e9; s.god = true;
    s.things.push({ kind: "blackhole", x: 600, y: 30, w: 46, h: 46, done: false, vx: -(s.speed - 70) });
    jump(s);
    let top = s.y;
    for (let i = 0; i < 240; i++) { step(s, 1 / 120); top = Math.min(top, s.y); if (i === 30) jump(s); }
    expect(top).toBeGreaterThanOrEqual(0);
    expect(top).toBeLessThan(10);
  });
});

describe("Minispiel: neue Katastrophe und Strompinguin", () => {
  const ready = (level: number) => {
    const s = newState(); s.phase = "run"; s.level = level; s.t = (level - 1) * LEVEL_SECS + 5; s.banner = 99; s.nextSpawn = 1e9;
    // Ohne festen Plan, damit hier nur die zufälligen Gefahren kommen.
    s.planLevel = level;
    return s;
  };

  it("Tornado auf Stufe 13, Eisblöcke auf 16, Geröll auf 19", () => {
    expect(UNLOCK.tornado).toBe(13);
    expect(UNLOCK.iceblock).toBe(16);
    expect(UNLOCK.boulder).toBe(19);
    expect(NEWS[13][0].icon).toBe("tornado");
    expect(NEWS[16][0].icon).toBe("iceblock");
    expect(NEWS[19][0].icon).toBe("boulder");
  });

  it("Eisblock friert ein: 2 Sekunden kein Sprung, aber kein Herz weg", () => {
    const s = ready(UNLOCK.iceblock);
    s.things.push({ kind: "iceblock", x: 130, y: GROUND - 36, w: 36, h: 36, done: false, vx: 120 });
    step(s, 1 / 120);
    expect(s.frozen).toBeCloseTo(FREEZE_SECS, 1);
    expect(s.hearts).toBe(3);
    const y = s.y;
    jump(s);
    step(s, 1 / 60);
    expect(s.y).toBe(y);
    for (let i = 0; i < 60 * 2; i++) step(s, 1 / 60);
    expect(s.frozen).toBe(0);
    jump(s);
    step(s, 1 / 60);
    expect(s.y).toBeLessThan(y);
  });

  it("Winter auf Stufe 15 und 16", () => {
    expect(skyWeather(14)).toBe("storm");
    expect(skyWeather(15)).toBe("snow");
    expect(skyWeather(16)).toBe("snow");
    expect(skyWeather(17)).toBe("sand");
  });

  it("Geschenke gibt es nur im Schnee, abgegeben beim Weihnachtsmann für je 3 Punkte", () => {
    const has = (l: number, k: string) => levelItems(l).includes(k as never);
    expect(has(14, "gift")).toBe(false);
    expect(has(15, "gift")).toBe(true);
    expect(has(16, "santa")).toBe(true);
    expect(has(17, "santa")).toBe(false);
    const s = ready(UNLOCK.hail);
    s.things.push({ kind: "gift", x: 112, y: GROUND - 20, w: 20, h: 20, done: false, vx: 0 });
    step(s, 1 / 120);
    s.things.push({ kind: "gift", x: 112, y: GROUND - 20, w: 20, h: 20, done: false, vx: 0 });
    step(s, 1 / 120);
    expect(s.gifts).toBe(2);
    const points = s.delivered;
    s.things.push({ kind: "santa", x: 115, y: GROUND - 48, w: 96, h: 48, done: false, vx: 0 });
    step(s, 1 / 120);
    expect(s.gifts).toBe(0);
    expect(s.delivered - points).toBe(2 * GIFT_POINTS);
    expect(s.hearts).toBe(3);
  });

  it("Weihnachtsmann kommt nur nach Plan, nicht zufällig", () => {
    for (let r = 0; r < 30; r++) {
      const s = ready(UNLOCK.hail); s.featured = UNLOCK.hail; s.nextSpawn = 0;
      step(s, 1 / 60);
      expect(s.things.some((t) => t.kind === "santa")).toBe(false);
    }
  });

  it("die neue Katastrophe kommt nach der Einblendung sofort und danach oft", () => {
    for (let lv = 11; lv <= MAX_LEVEL; lv++) {
      const s = ready(lv); s.nextSpawn = 0;
      step(s, 1 / 60, () => 0.01);
      expect(s.things.some((t) => t.kind === FEATURED[lv]), `Stufe ${lv}`).toBe(true);
    }
    // Über eine Stufe hinweg mehrmals.
    // Fester Zufall, damit der Test nicht zufällig über die Grenzen rutscht.
    let seed = 13;
    const rand = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
    const spy = vi.spyOn(Math, "random").mockImplementation(rand);
    let n = 0;
    for (let r = 0; r < 10; r++) {
      const s = ready(13); s.t = 12 * LEVEL_SECS + 0.01; s.god = true; s.nextSpawn = 0;
      const seen = new Set<Thing>();
      for (let i = 0; i < 60 * 29; i++) { step(s, 1 / 60); for (const t of s.things) if (t.kind === "tornado" && !seen.has(t)) { seen.add(t); n++; } }
    }
    spy.mockRestore();
    // Tornados kommen bewusst seltener als die anderen Katastrophen, aber spürbar.
    expect(n / 10).toBeGreaterThanOrEqual(1.5);
    expect(n / 10).toBeLessThanOrEqual(4);
  });

  it("Sandsturm ist breit und zieht langsamer vorbei als der Boden", () => {
    const s = ready(UNLOCK.sand); s.featured = UNLOCK.sand; s.nextSpawn = 0;
    s.featured = undefined;
    step(s, 1 / 60, () => 0.5);
    const d = s.things.find((t) => t.kind === "dust")!;
    expect(d.w).toBeGreaterThanOrEqual(DUST_W[0]);
    expect(d.vx).toBeLessThan(0);
  });

  it("Strompinguin gibt 10 Sekunden Blitze, die Gegner ausschalten", () => {
    const s = ready(UNLOCK.thunder);
    expect(spawnTable(UNLOCK.thunder - 1).some(([k]) => k === "stormtux")).toBe(false);
    expect(spawnTable(UNLOCK.thunder).some(([k]) => k === "stormtux")).toBe(true);
    s.things.push({ kind: "stormtux", x: 110, y: GROUND - 30, w: 24, h: 28, done: false, vx: 0 });
    step(s, 1 / 60);
    expect(s.zap).toBeCloseTo(ZAP_SECS, 0);
    s.things.push({ kind: "dog", x: 300, y: GROUND - 22, w: 34, h: 22, done: false, vx: 0 });
    s.things.push({ kind: "robot", x: 480, y: GROUND - ROBOT_H, w: ROBOT_W, h: ROBOT_H, done: false, vx: 0 });
    const dog = s.things.find((t) => t.kind === "dog")!, robot = s.things.find((t) => t.kind === "robot")!;
    for (let i = 0; i < 25; i++) step(s, 1 / 60);
    expect(dog.knocked).toBeDefined();
    expect(robot.zapped).toBeDefined();
    expect(s.things.some((t) => t.kind === "laser")).toBe(false);
    expect(s.hearts).toBe(3);
    for (let i = 0; i < 60 * 10; i++) step(s, 1 / 60);
    expect(s.zap).toBe(0);
  });
});

describe("Minispiel: Verteilung ab Stufe 11", () => {
  it("Katastrophen bleiben nur zwei Stufen über ihre eigene hinaus", () => {
    const kinds = (l: number) => spawnTable(l).map(([k]) => k);
    expect(kinds(13)).toContain("quake");
    expect(kinds(14)).not.toContain("quake");
    expect(kinds(20)).toEqual(expect.arrayContaining(["blackhole", "boulder", "ufo"]));
    expect(kinds(20)).not.toContain("tornado");
    // Stufen 1 bis 10 unverändert.
    expect(kinds(10)).toContain("robot");
  });

  it("nie mehr als MAX_THREATS Gefahren gleichzeitig, wenn neue kommen", () => {
    for (let lv = 11; lv <= MAX_LEVEL; lv++) {
      const s = newState(); s.phase = "run"; s.level = lv; s.t = (lv - 1) * LEVEL_SECS + 0.01; s.god = true;
      // Abgeworfenes und fest Eingeplantes (Briefkästen usw.) zählt nicht.
      const DROPS = new Set(["laser", "scorch", "monitor", "bluescreen", "poison", "heart", "rollator", "lizard", "box", "pickup", "parcel", "gift", "santa"]);
      for (let i = 0; i < 60 * 28; i++) {
        const before = threats(s), old = new Set(s.things);
        step(s, 1 / 60);
        const spawned = s.things.filter((t) => !old.has(t) && !DROPS.has(t.kind));
        // Neue Dinge kommen nur, wenn vorher weniger als MAX_THREATS Gefahren unterwegs waren.
        if (spawned.length) expect(before, `Stufe ${lv}`).toBeLessThan(MAX_THREATS);
      }
    }
  });
});

describe("Minispiel: Gegner am häufigsten auf ihrer ersten Stufe", () => {
  const share = (level: number, kind: string) => {
    const t = spawnTable(level), total = t.reduce((n, [, w]) => n + w, 0);
    return (t.find(([k]) => k === kind)?.[1] ?? 0) / total;
  };
  it("Senioren, Drohnen und Roboter werden nach ihrer Stufe seltener", () => {
    for (const [kind, from] of [["senior", UNLOCK.senior], ["drone", UNLOCK.drone], ["robot", UNLOCK.robot], ["comet", UNLOCK.comet]] as const) {
      const first = share(from, kind);
      for (let l = from + 1; l <= MAX_LEVEL; l++) expect(share(l, kind), `${kind} Stufe ${l}`).toBeLessThan(first);
      expect(share(MAX_LEVEL, kind), kind).toBeLessThan(first / 2);
    }
    expect(enemyShare(1, 1)).toBe(1);
    expect(enemyShare(30, 2)).toBeGreaterThan(0);
  });
});
