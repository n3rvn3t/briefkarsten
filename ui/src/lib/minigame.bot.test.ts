// Testspieler: spielt das Minispiel mit perfekter Vorausschau (sieht, was gleich kommt) und
// prüft so, dass sich jede Runde ohne Schaden schaffen lässt. Er weicht auch Eisblöcken und
// Giftbriefen aus, weil die einen sonst wehrlos machen.
import { describe, expect, it } from "vitest";
import { newState, step, jump, release, LEVEL_SECS, MAX_LEVEL, type State } from "./minigame";

const DT = 1 / 60, SEG = 6, DEPTH = 16, NODE_LIMIT = 6000;
type Rng = { a: number };
const mk = (r: Rng) => () => { r.a |= 0; r.a = (r.a + 0x6d2b79f5) | 0; let t = Math.imul(r.a ^ (r.a >>> 15), 1 | r.a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
type Node = { s: State; r: Rng };
const clone = (n: Node): Node => ({ s: structuredClone(n.s), r: { a: n.r.a } });
const hurt = (s: State) => s.hurt > 0 || s.phase === "over" || (s.frozen ?? 0) > 0 || s.poison > 0;

type Act = "W" | "J" | "R" | "T";
function seg(n: Node, act: Act): boolean {
  if (act === "J" || act === "T") jump(n.s); else if (act === "R") release(n.s);
  const rnd = mk(n.r);
  for (let i = 0; i < SEG; i++) { if (act === "T" && i === 2) release(n.s); step(n.s, DT, rnd); if (hurt(n.s)) return false; }
  return true;
}
function options(s: State): Act[] {
  if (!s.jumping) return s.frozen ? ["W"] : ["W", "J", "T"];
  const o: Act[] = ["W"];
  if (s.holding) o.push("R");
  if (!s.doubled && s.poison <= 0 && !s.frozen) o.push("J");
  return o;
}
let nodes = 0;
function search(n: Node, depth: number): { ok: boolean; depth: number; first?: Act } {
  if (depth === 0) return { ok: true, depth: 0 };
  let best = { ok: false, depth: depth };
  for (const a of options(n.s)) {
    if (++nodes > NODE_LIMIT) break;
    const c = clone(n);
    if (!seg(c, a)) { continue; }
    const r = search(c, depth - 1);
    if (r.ok) return { ok: true, depth: 0, first: a };
    if (r.depth < best.depth) best = { ok: false, depth: r.depth, first: a } as any;
  }
  return best as any;
}

function play(seed: number, fromLevel = 1, toLevel = MAX_LEVEL, log = false) {
  const s = newState(); s.phase = "run";
  if (fromLevel > 1) { s.t = (fromLevel - 1) * LEVEL_SECS + 0.001; s.level = fromLevel - 1; }
  const n: Node = { s, r: { a: seed } };
  const hits: string[] = [];
  const end = toLevel * LEVEL_SECS;
  while (n.s.t < end) {
    nodes = 0;
    const probe = clone(n); probe.s.hurt = 0; probe.s.frozen = 0; probe.s.poison = 0;
    const r = search(probe, DEPTH);
    const act = r.first ?? "W";
    const hearts = n.s.hearts;
    const before = n.s.pops.length;
    if (act === "J" || act === "T") jump(n.s); else if (act === "R") release(n.s);
    const rnd = mk(n.r);
    for (let i = 0; i < SEG; i++) {
      if (act === "T" && i === 2) release(n.s);
      step(n.s, DT, rnd);
      if (n.s.hearts < hearts || n.s.phase === "over") {
        const txt = n.s.pops.slice(-3).map((p) => p.text).join(" | ");
        const near = n.s.things.filter((t) => !t.done && t.x < 400 && t.x + t.w > 0).map((t) => `${t.kind}@${t.x.toFixed(0)},${t.y.toFixed(0)}`).join(" ");
        hits.push(`Stufe ${n.s.level} t=${n.s.t.toFixed(1)} ok=${r.ok} ${txt} :: ${near}`);
        n.s.hearts = 3; n.s.hurt = 0;
        if (n.s.phase === "over") { n.s.phase = "run"; n.s.fell = undefined; }
        break;
      }
    }
    void before;
  }
  return { hits, points: n.s.delivered, level: n.s.level };
}

describe("Minispiel: ohne Schaden schaffbar", () => {
  it.each([1, 2, 3])("Runde mit Zufallswert %i über alle 20 Stufen ohne Treffer", (seed) => {
    const r = play(seed * 7919);
    expect(r.hits).toEqual([]);
    expect(r.level).toBe(MAX_LEVEL + 1);
  }, 60000);

  it.each([1, 2])("Endlosrunde mit Zufallswert %i: Stufe 21 bis 25 ohne Treffer", (seed) => {
    const r = play(seed * 7919, MAX_LEVEL + 1, MAX_LEVEL + 5);
    expect(r.hits).toEqual([]);
  }, 60000);
});
