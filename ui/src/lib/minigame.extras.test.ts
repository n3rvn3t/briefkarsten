// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import {
  GROUND, LEVEL_SECS, MAX_LEVEL, OFFICE_POINTS, OFFICE_SECS, POISON_SECS, SHIELD_SECS, UNLOCK, bonusActive, dive, finish, jump, levelItems,
  maxThreats, newState, newTour, newsFor, spacing, spawnTable, step, topSpeed, type Kind, type State, type Thing,
} from "./minigame";
import { AWARDS, TOP, awardsFor, dayKey, loadMeta, nextCap, ownedCaps, rankRound, recordRound, saveMeta, type Round } from "./minigame.meta";
import { snapshot, toneFor } from "./minigame.sound";

const run = (hero: State["hero"] = "karsten") => { const s = newState(0, hero); s.phase = "run"; s.nextSpawn = 1e9; return s; };
const put = (s: State, kind: Kind, extra: Partial<Thing> = {}) =>
  s.things.push({ kind, x: 110, y: GROUND - 30, w: 24, h: 28, done: false, vx: 0, ...extra });

describe("Minispiel: Postamt und Endlosrunde", () => {
  const atOffice = () => {
    const s = run(); s.level = MAX_LEVEL; s.planLevel = MAX_LEVEL; s.t = MAX_LEVEL * LEVEL_SECS - 0.001; s.hearts = 2; s.delivered = 50;
    for (let i = 0; i < 300 && !s.rest; i++) step(s, 1 / 60);
    return s;
  };

  it("nach Stufe 20 kommt das Postamt: Bonus je Herz, kurze Pause, dann Stufe 21", () => {
    const s = atOffice();
    expect(s.rest).toBe(OFFICE_SECS);
    expect(s.delivered).toBe(50 + 2 * OFFICE_POINTS);
    const t = s.t;
    jump(s);
    expect(s.jumping).toBe(false);
    for (let i = 0; i < OFFICE_SECS * 60 + 2; i++) step(s, 1 / 60);
    expect(s.rest).toBe(0);
    expect(s.phase).toBe("run");
    expect(s.level).toBe(MAX_LEVEL + 1);
    expect(s.t - t).toBeLessThan(0.1);
    // Den Bonus gibt es nur einmal.
    for (let i = 0; i < 120; i++) step(s, 1 / 60);
    expect(s.delivered).toBe(70);
  });

  it("in der Endlosrunde gibt es weiter Briefkästen, Pakete und Punkte", () => {
    const s = newState(); s.phase = "run"; s.god = true;
    s.level = MAX_LEVEL; s.planLevel = MAX_LEVEL; s.t = MAX_LEVEL * LEVEL_SECS - 0.001;
    const seen = new Set<Thing>();
    while (s.t < (MAX_LEVEL + 3) * LEVEL_SECS) { step(s, 1 / 60); s.things.forEach((t) => seen.add(t)); }
    const n = (k: Kind) => [...seen].filter((t) => t.kind === k).length;
    expect(n("box")).toBeGreaterThanOrEqual(3 * 12 - 2);
    expect(n("parcel")).toBeGreaterThanOrEqual(5);
  });

  it("alle Gegner und Katastrophen kommen vor, und es wird mit jeder Stufe schwerer", () => {
    const kinds = spawnTable(MAX_LEVEL + 1).map(([k]) => k);
    for (const k of ["dog", "senior", "car", "manhole", "thief", "chaser", "drone", "pigeon", "lava", "comet", "robot",
      "quake", "debris", "tornado", "cloud", "hail", "iceblock", "dust", "ufo", "boulder", "blackhole"] as const) expect(kinds).toContain(k);
    for (let l = MAX_LEVEL; l < 60; l++) {
      expect(topSpeed(l + 1)).toBeGreaterThan(topSpeed(l));
      expect(spacing(l + 1)).toBeLessThan(spacing(l));
      expect(maxThreats(l + 1)).toBeGreaterThanOrEqual(maxThreats(l));
      expect(newsFor(l + 1).length).toBe(1);
      expect(levelItems(l + 1).filter((k) => k === "box")).toHaveLength(12);
    }
  });
});

describe("Minispiel: Tagestour", () => {
  /** Strecke aufzeichnen; `play` greift ins Spiel ein. */
  const track = (day: string, hz: number, play: (s: State, i: number) => void) => {
    const s = newTour(day); s.phase = "run";
    const seen = new Set<Thing>(), out: string[] = [];
    for (let i = 0; i < 100 * hz; i++) {
      play(s, i); step(s, 1 / hz); s.hearts = 3;
      if ((s.phase as string) === "over") s.phase = "run";
      for (const t of s.things) if (!seen.has(t)) {
        seen.add(t);
        if (!["monitor", "bluescreen", "poison", "heart", "rollator", "laser", "lizard"].includes(t.kind)) out.push(`${t.kind} ${t.w.toFixed(2)}`);
      }
    }
    return out;
  };

  it("die Strecke hängt nur vom Tag ab, nicht vom Spielen oder von der Bildrate", () => {
    const a = track("2026-12-24", 60, () => {});
    const b = track("2026-12-24", 144, (s, i) => { if (i % 50 === 0) jump(s); });
    expect(a.length).toBeGreaterThan(40);
    const n = Math.min(a.length, b.length) - 1;
    expect(b.slice(0, n)).toEqual(a.slice(0, n));
    expect(track("2026-12-25", 60, () => {}).slice(0, n)).not.toEqual(a.slice(0, n));
  });
});

describe("Minispiel: Steuerung und Figuren", () => {
  it("schnell fallen bringt früher auf den Boden, am Boden passiert nichts", () => {
    const land = (fast: boolean) => {
      const s = run(); jump(s);
      for (let i = 0; i < 200; i++) { step(s, 1 / 60); if (fast && i === 15) dive(s); if (!s.jumping) return i; }
      return 999;
    };
    expect(land(true)).toBeLessThan(land(false) - 10);
    const s = run(); dive(s);
    expect(s.vy).toBe(0);
  });

  it("Sprunghöhe ist bei jeder Bildrate gleich", () => {
    const peak = (hz: number) => { const s = run(); jump(s); let top = s.y; for (let i = 0; i < hz; i++) { step(s, 1 / hz); top = Math.min(top, s.y); } return top; };
    for (const hz of [30, 144, 240]) expect(Math.abs(peak(hz) - peak(60))).toBeLessThan(1);
  });

  it("jede Figur hat ihre Stärke", () => {
    const k = run("karsten"); put(k, "tux"); step(k, 1 / 60);
    const e = run("kerstin"); put(e, "tux"); step(e, 1 / 60);
    expect(k.shield).toBeGreaterThan(SHIELD_SECS);
    expect(e.shield).toBeLessThanOrEqual(SHIELD_SECS);
    k.streak = e.streak = 7;
    expect(bonusActive(k)).toBe(false);
    expect(bonusActive(e)).toBe(true);
    const b = run("bot"); put(b, "poison"); step(b, 1 / 60);
    expect(b.poison).toBe(0);
    put(k, "poison"); step(k, 1 / 60);
    expect(k.poison).toBeGreaterThan(POISON_SECS - 0.1);
  });
});

describe("Minispiel: Rekorde, Erfolge, Mützen, Klang", () => {
  beforeEach(() => localStorage.clear());

  it("eingestellter Rekord ist kein neuer, Godmode zählt auch nach dem Ausschalten nicht", () => {
    const s = run(); s.best = 10; s.delivered = 10; finish(s);
    expect(s.record).toBe(false);
    const n = run(); n.best = 10; n.delivered = 11; finish(n);
    expect(n.record).toBe(true);
    const g = run(); g.best = 10; g.god = true; step(g, 1 / 60); g.god = false; g.delivered = 500; finish(g);
    expect(g.record).toBe(false);
    expect(g.best).toBe(10);
    const m = loadMeta(); recordRound(m, g);
    expect(m.top).toEqual([]);
    g.stats.lizards = 1;
    expect(awardsFor(g, [])).toEqual([]);
  });

  it("Bestenliste behält die fünf besten Runden", () => {
    let list: Round[] = [];
    for (const points of [5, 30, 10, 0, 20, 40, 7]) list = rankRound(list, { points, level: 1, hero: "karsten", day: "2026-12-22" });
    expect(list.map((r) => r.points)).toEqual([40, 30, 20, 10, 7]);
    expect(list).toHaveLength(TOP);
  });

  it("Tagestour zählt nur für den Tagesrekord, und der gilt je Tag", () => {
    const m = loadMeta();
    const s = newTour("2026-12-22"); s.delivered = 40; recordRound(m, s);
    expect(m.tour).toEqual({ day: "2026-12-22", best: 40 });
    expect(m.best).toBe(0);
    const t = newTour("2026-12-23"); t.delivered = 5; recordRound(m, t);
    expect(m.tour).toEqual({ day: "2026-12-23", best: 5 });
    expect(dayKey(new Date(2026, 0, 5))).toBe("2026-01-05");
  });

  it("Erfolge schalten Mützen frei, und alles übersteht einen Neustart", () => {
    const s = run(); s.stats.lizards = 1; s.stats.knocked = 15;
    const got = awardsFor(s, []);
    expect(got).toEqual(["lizard", "knock15"]);
    expect(awardsFor(s, got)).toEqual([]);
    expect(ownedCaps(got)).toEqual(["post", "crystal", "helmet"]);
    expect(nextCap("helmet", got)).toBe("post");
    expect(new Set(AWARDS.map((a) => a.cap)).size).toBe(AWARDS.length);
    const m = loadMeta(); m.awards = got; m.cap = "crystal"; m.sound = true; saveMeta(m);
    expect(loadMeta()).toEqual(m);
    localStorage.setItem("briefkarsten.minigame.cap", "top");
    localStorage.setItem("briefkarsten.minigame.top", "kaputt");
    expect(loadMeta().cap).toBe("post");
    expect(loadMeta().top).toEqual([]);
  });

  it("Ergebnis nennt, woran es lag, und der passende Klang kommt", () => {
    const s = run(); s.hearts = 1; put(s, "dog");
    const before = snapshot(s); step(s, 1 / 60);
    expect(s.phase).toBe("over");
    expect(s.stats.cause).toBe("dog");
    expect(toneFor(before, snapshot(s))).toBe("over");
    const p = run(); const b = snapshot(p); p.delivered = 1;
    expect(toneFor(b, snapshot(p))).toBe("point");
    expect(toneFor(b, b)).toBeNull();
    expect(UNLOCK.senior).toBe(2);
  });
});
