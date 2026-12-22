// Was über eine Runde hinaus bleibt: Bestenliste, Tagesrekord, Erfolge und Mützen.
// Alles liegt nur auf diesem Rechner im localStorage.
import type { Hero, State } from "./minigame";

const KEY = {
  best: "briefkarsten.minigame.best", hero: "briefkarsten.minigame.hero", top: "briefkarsten.minigame.top",
  tour: "briefkarsten.minigame.tour", awards: "briefkarsten.minigame.awards", cap: "briefkarsten.minigame.cap",
  sound: "briefkarsten.minigame.sound",
} as const;

export type CapId = "post" | "blue" | "gold" | "crystal" | "party" | "helmet" | "santa" | "straw" | "top" | "space";
export const CAPS: { id: CapId; name: string }[] = [
  { id: "post", name: "Postmütze" }, { id: "blue", name: "Blaue Mütze" }, { id: "gold", name: "Goldmütze" },
  { id: "crystal", name: "Kristallkrone" }, { id: "party", name: "Partyhut" }, { id: "helmet", name: "Bauhelm" },
  { id: "santa", name: "Weihnachtsmütze" }, { id: "straw", name: "Strohhut" }, { id: "top", name: "Zylinder" },
  { id: "space", name: "Raumhelm" },
];
export const capOf = (id: CapId) => CAPS.find((c) => c.id === id) ?? CAPS[0];

export type AwardId = "level5" | "clean10" | "lizard" | "streak30" | "knock15" | "santa" | "tour50" | "office" | "endless25";
/** Erfolge mit der Mütze, die sie freischalten. `done` prüft den Stand der laufenden Runde. */
export const AWARDS: { id: AwardId; name: string; hint: string; cap: CapId; done: (s: State) => boolean }[] = [
  { id: "level5", name: "Eingearbeitet", hint: "Stufe 5 erreichen", cap: "blue", done: (s) => s.level >= 5 },
  { id: "clean10", name: "Saubere Tour", hint: "Stufe 10 ohne Treffer erreichen", cap: "gold", done: (s) => s.level >= 10 && s.stats.hits === 0 },
  { id: "lizard", name: "Echsenfänger", hint: "Kristall-Echse erwischen", cap: "crystal", done: (s) => s.stats.lizards > 0 },
  { id: "streak30", name: "Lauf des Lebens", hint: "Serie von 30 schaffen", cap: "party", done: (s) => s.stats.bestStreak >= 30 },
  { id: "knock15", name: "Freie Bahn", hint: "15 Gegner in einer Runde umhauen", cap: "helmet", done: (s) => s.stats.knocked >= 15 },
  { id: "santa", name: "Weihnachtspost", hint: "Geschenk beim Weihnachtsmann abgeben", cap: "santa", done: (s) => s.stats.gifts > 0 },
  { id: "tour50", name: "Tagestourist", hint: "50 Punkte in der Tagestour", cap: "straw", done: (s) => !!s.tour && s.delivered >= 50 },
  { id: "office", name: "Feierabend", hint: "Das Postamt nach Stufe 20 erreichen", cap: "top", done: (s) => s.officeBonus !== undefined },
  { id: "endless25", name: "Überstunden", hint: "Stufe 25 in der Endlosrunde erreichen", cap: "space", done: (s) => s.level >= 25 },
];
/** Neue Erfolge dieser Runde. Mit Godmode gibt es keine. */
export const awardsFor = (s: State, have: readonly AwardId[]): AwardId[] =>
  s.cheated ? [] : AWARDS.filter((a) => !have.includes(a.id) && a.done(s)).map((a) => a.id);

export interface Round { points: number; level: number; hero: Hero; day: string }
export const TOP = 5;
/** Runde in die Bestenliste einsortieren. Bei Gleichstand bleibt die ältere vorn. */
export function rankRound(list: readonly Round[], r: Round): Round[] {
  if (r.points <= 0) return [...list];
  return [...list, r].sort((a, b) => b.points - a.points).slice(0, TOP);
}

/** Tag in Ortszeit als JJJJ-MM-TT. */
export const dayKey = (d = new Date()) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/** Startwert für den Zufall aus einem Text (FNV-1a). */
export function seedOf(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193);
  return h | 0;
}

export interface Meta {
  best: number; hero: Hero; top: Round[]; tour: { day: string; best: number };
  awards: AwardId[]; cap: CapId; sound: boolean;
}

const read = <T>(key: string, ok: (v: unknown) => v is T, fallback: T): T => {
  try { const v: unknown = JSON.parse(localStorage.getItem(key) ?? "null"); return ok(v) ? v : fallback; } catch { return fallback; }
};
const isRound = (v: unknown): v is Round => {
  const r = v as Round | null;
  return !!r && typeof r.points === "number" && typeof r.level === "number" && typeof r.hero === "string" && typeof r.day === "string";
};

export function loadMeta(): Meta {
  const awards = read(KEY.awards, (v): v is AwardId[] => Array.isArray(v), []).filter((a) => AWARDS.some((x) => x.id === a));
  const cap = localStorage.getItem(KEY.cap) as CapId | null;
  const hero = localStorage.getItem(KEY.hero);
  return {
    best: Number(localStorage.getItem(KEY.best)) || 0,
    hero: hero === "kerstin" || hero === "bot" ? hero : "karsten",
    top: read(KEY.top, (v): v is Round[] => Array.isArray(v) && v.every(isRound), []).slice(0, TOP),
    tour: read(KEY.tour, (v): v is Meta["tour"] => !!v && typeof (v as Meta["tour"]).day === "string" && typeof (v as Meta["tour"]).best === "number", { day: "", best: 0 }),
    awards,
    cap: cap && ownedCaps(awards).includes(cap) ? cap : "post",
    sound: localStorage.getItem(KEY.sound) === "1",
  };
}

export function saveMeta(m: Meta) {
  try {
    localStorage.setItem(KEY.best, String(m.best));
    localStorage.setItem(KEY.hero, m.hero);
    localStorage.setItem(KEY.top, JSON.stringify(m.top));
    localStorage.setItem(KEY.tour, JSON.stringify(m.tour));
    localStorage.setItem(KEY.awards, JSON.stringify(m.awards));
    localStorage.setItem(KEY.cap, m.cap);
    localStorage.setItem(KEY.sound, m.sound ? "1" : "0");
  } catch { /* Speicher voll oder gesperrt: Das Spiel läuft trotzdem. */ }
}

/** Freigeschaltete Mützen, die Postmütze gehört immer dazu. */
export const ownedCaps = (awards: readonly AwardId[]): CapId[] =>
  CAPS.map((c) => c.id).filter((c) => c === "post" || AWARDS.some((a) => a.cap === c && awards.includes(a.id)));
export function nextCap(cap: CapId, awards: readonly AwardId[]): CapId {
  const own = ownedCaps(awards);
  return own[(own.indexOf(cap) + 1) % own.length];
}

/** Ergebnis einer Runde eintragen: freie Runden in Rekord und Bestenliste, Tagestouren in den Tagesrekord. */
export function recordRound(m: Meta, s: State, day = dayKey()) {
  if (s.cheated || s.delivered <= 0) return;
  if (s.tour) {
    if (m.tour.day !== s.tour || s.delivered > m.tour.best) m.tour = { day: s.tour, best: s.delivered };
    return;
  }
  m.best = Math.max(m.best, s.delivered);
  m.top = rankRound(m.top, { points: s.delivered, level: s.level, hero: s.hero, day });
}

/** Mütze auf den Kopf der Figur zeichnen; (x, y) ist die linke obere Ecke der Figur. */
export function drawCap(ctx: CanvasRenderingContext2D, cap: CapId, x: number, y: number) {
  const box = (c: string, a: number, b: number, w: number, h: number) => { ctx.fillStyle = c; ctx.fillRect(x + a, y + b, w, h); };
  const poly = (c: string, pts: [number, number][]) => {
    ctx.fillStyle = c; ctx.beginPath();
    pts.forEach(([a, b], i) => (i ? ctx.lineTo(x + a, y + b) : ctx.moveTo(x + a, y + b)));
    ctx.closePath(); ctx.fill();
  };
  const dot = (c: string, a: number, b: number, r: number) => { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x + a, y + b, r, 0, Math.PI * 2); ctx.fill(); };
  const dome = (c: string, r: number) => { ctx.fillStyle = c; ctx.beginPath(); ctx.arc(x + 13, y + 4, r, Math.PI, 0); ctx.fill(); };
  switch (cap) {
    case "blue": box("#1f6feb", 5, -1, 16, 5); box("#1f6feb", 15, 2, 9, 2); break;
    case "gold": box("#f7d774", 5, -2, 16, 6); box("#b8860b", 5, 2, 19, 2); dot("#ffffff", 13, 0, 1.6); break;
    case "crystal": poly("#6fd3ff", [[5, 4], [4, -6], [9, -1], [13, -9], [17, -1], [22, -6], [21, 4]]); box("#2f8fc4", 5, 2, 16, 2); break;
    case "party": poly("#d13fa0", [[6, 3], [13, -13], [20, 3]]); box("#ffd84a", 8, -2, 10, 2); dot("#ffd84a", 13, -13, 2.5); break;
    case "helmet": dome("#ff8c1a", 8); box("#ff8c1a", 4, 3, 20, 2); box("#ffffff", 12, -4, 2, 6); break;
    case "santa": poly("#d13438", [[5, 2], [11, -9], [1, -5]]); poly("#d13438", [[5, 2], [11, -9], [21, 2]]); box("#ffffff", 4, 1, 18, 4); dot("#ffffff", 1, -4, 2.8); break;
    case "straw": dome("#e8c871", 6.5); box("#e8c871", 1, 3, 24, 2); box("#a3262a", 7, 1, 12, 2); break;
    case "top": box("#22222a", 7, -11, 12, 14); box("#22222a", 3, 2, 20, 2.5); box("#a3262a", 7, -1, 12, 2.5); break;
    case "space":
      ctx.fillStyle = "rgba(190,225,255,0.35)"; ctx.strokeStyle = "#e6edf5"; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.arc(x + 13, y + 6, 11, 0, Math.PI * 2); ctx.fill(); ctx.stroke();
      break;
    default: box("#ffcc00", 5, -1, 16, 5); box("#ffcc00", 15, 2, 9, 2);
  }
}
