// Spiellogik des Easteregg-Minispiels. Die Simulation (step) ist von der Zeichnung getrennt,
// damit sie sich ohne Canvas testen lässt.

export const W = 760;
export const H = 280;
export const GROUND = 236;
const GRAVITY = 2200;
const JUMP = -760;
const SHORT_HOP = -320;
const PX = 110;
const PW = 24;
const PH = 42;
const HEARTS = 3;

export type Kind = "box" | "dog" | "fence";
export interface Thing { kind: Kind; x: number; y: number; w: number; h: number; done: boolean; vx: number }
export interface State {
  phase: "start" | "run" | "pause" | "over";
  t: number;
  speed: number;
  y: number;
  vy: number;
  jumping: boolean;
  holding: boolean;
  things: Thing[];
  nextSpawn: number;
  delivered: number;
  streak: number;
  hearts: number;
  hurt: number;
  dist: number;
  pops: { x: number; y: number; text: string; t: number }[];
  best: number;
}

export function newState(best = 0): State {
  return {
    phase: "start", t: 0, speed: 260, y: GROUND - PH, vy: 0, jumping: false, holding: false,
    things: [], nextSpawn: 300, delivered: 0, streak: 0, hearts: HEARTS, hurt: 0, dist: 0, pops: [], best,
  };
}

export const player = (s: State) => ({ x: PX, y: s.y, w: PW, h: PH });

const hit = (a: { x: number; y: number; w: number; h: number }, b: { x: number; y: number; w: number; h: number }) =>
  a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;

export function jump(s: State) {
  if (s.phase !== "run") return;
  if (!s.jumping) { s.vy = JUMP; s.jumping = true; }
  s.holding = true;
}

export function release(s: State) {
  s.holding = false;
  if (s.vy < SHORT_HOP) s.vy = SHORT_HOP;
}

function spawn(s: State, rnd: () => number) {
  const r = rnd();
  const x = W + 20;
  let thing: Thing;
  if (r < 0.5) {
    // Briefkasten auf einem Pfahl: niedrig (kleiner Hüpfer) oder hoch (voller Sprung).
    const high = rnd() < 0.45;
    const top = GROUND - (high ? 128 : 68);
    thing = { kind: "box", x, y: top, w: 30, h: 22, done: false, vx: 0 };
  } else if (r < 0.8) {
    thing = { kind: "dog", x, y: GROUND - 22, w: 34, h: 22, done: false, vx: 40 + rnd() * 50 };
  } else {
    thing = { kind: "fence", x, y: GROUND - 30, w: 16, h: 30, done: false, vx: 0 };
  }
  s.things.push(thing);
  const gap = 220 + rnd() * 260;
  s.nextSpawn = gap * (s.speed / 260);
}

/** Rückt das Spiel um dt Sekunden vor. */
export function step(s: State, dt: number, rnd: () => number = Math.random) {
  for (const p of s.pops) p.t += dt;
  s.pops = s.pops.filter((p) => p.t < 0.9);
  if (s.phase !== "run") return;
  s.t += dt;
  s.speed = Math.min(560, 260 + s.t * 5);
  const dx = s.speed * dt;
  s.dist += dx;

  s.vy += GRAVITY * dt;
  s.y += s.vy * dt;
  if (s.y >= GROUND - PH) { s.y = GROUND - PH; s.vy = 0; s.jumping = false; }
  if (s.hurt > 0) s.hurt -= dt;

  s.nextSpawn -= dx;
  if (s.nextSpawn <= 0) spawn(s, rnd);

  const me = player(s);
  for (const th of s.things) {
    th.x -= dx + th.vx * dt;
    if (th.done) continue;
    if (th.kind === "box") {
      if (hit(me, th)) {
        th.done = true;
        s.delivered++;
        s.streak++;
        s.pops.push({ x: th.x, y: th.y - 6, text: s.streak > 1 ? `+1 ×${s.streak}` : "+1", t: 0 });
      } else if (th.x + th.w < PX) {
        th.done = true;
        s.streak = 0;
        damage(s, th.x + 10, th.y - 6, "verpasst");
      }
    } else if (hit(me, { x: th.x + 3, y: th.y + 3, w: th.w - 6, h: th.h - 3 })) {
      th.done = true;
      damage(s, PX, s.y - 8, th.kind === "dog" ? "Wuff!" : "Autsch");
    }
  }
  s.things = s.things.filter((th) => th.x > -60);
}

function damage(s: State, x: number, y: number, text: string) {
  s.pops.push({ x, y, text, t: 0 });
  if (s.hurt > 0) return;
  s.hearts--;
  s.hurt = 1;
  if (s.hearts <= 0) {
    s.phase = "over";
    s.best = Math.max(s.best, s.delivered);
  }
}

// ---------- Zeichnen ----------

export interface Palette { accent: string; text: string; pane: string; muted: string }
export interface Game { press(): void; release(): void; togglePause(): void; destroy(): void }

const BEST_KEY = "briefkarsten.minigame.best";

export function createGame(canvas: HTMLCanvasElement, pal: Palette): Game {
  const ctx = canvas.getContext("2d")!;
  const dpr = window.devicePixelRatio || 1;
  canvas.width = W * dpr;
  canvas.height = H * dpr;
  ctx.scale(dpr, dpr);
  let s = newState(Number(localStorage.getItem(BEST_KEY)) || 0);
  let last = performance.now();
  let raf = 0;

  const frame = (now: number) => {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    const before = s.phase;
    step(s, dt);
    if (before === "run" && s.phase === "over") localStorage.setItem(BEST_KEY, String(s.best));
    draw(ctx, s, pal);
    raf = requestAnimationFrame(frame);
  };
  raf = requestAnimationFrame(frame);

  return {
    press() {
      if (s.phase === "start") s.phase = "run";
      else if (s.phase === "over") { s = newState(s.best); s.phase = "run"; }
      else if (s.phase === "pause") s.phase = "run";
      jump(s);
    },
    release() { release(s); },
    togglePause() {
      if (s.phase === "run") s.phase = "pause";
      else if (s.phase === "pause") s.phase = "run";
    },
    destroy() { cancelAnimationFrame(raf); },
  };
}

function draw(ctx: CanvasRenderingContext2D, s: State, pal: Palette) {
  const dark = isDark(pal.pane);
  // Himmel
  const sky = ctx.createLinearGradient(0, 0, 0, GROUND);
  sky.addColorStop(0, dark ? "#1d2533" : "#dcecff");
  sky.addColorStop(1, dark ? "#2b3446" : "#f6fbff");
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, W, H);

  // Häuser im Hintergrund (Parallaxe)
  const off = (s.dist * 0.35) % 180;
  for (let i = -1; i < 6; i++) {
    const x = i * 180 - off;
    const h = 70 + ((i + Math.floor(s.dist * 0.35 / 180)) % 3 + 3) % 3 * 22;
    ctx.fillStyle = dark ? "#36405a" : "#c9d8ec";
    ctx.fillRect(x + 20, GROUND - h, 90, h);
    ctx.beginPath();
    ctx.moveTo(x + 12, GROUND - h);
    ctx.lineTo(x + 65, GROUND - h - 34);
    ctx.lineTo(x + 118, GROUND - h);
    ctx.fill();
    ctx.fillStyle = dark ? "#e8c76a" : "#ffffff";
    ctx.fillRect(x + 38, GROUND - h + 16, 14, 14);
    ctx.fillRect(x + 78, GROUND - h + 16, 14, 14);
  }

  // Boden mit Gehweg-Fugen
  ctx.fillStyle = dark ? "#3a3a3a" : "#d6d6d6";
  ctx.fillRect(0, GROUND, W, H - GROUND);
  ctx.fillStyle = dark ? "#4a4a4a" : "#bdbdbd";
  ctx.fillRect(0, GROUND, W, 3);
  const tiles = s.dist % 48;
  for (let x = -tiles; x < W; x += 48) ctx.fillRect(x, GROUND + 3, 2, H - GROUND);

  for (const th of s.things) {
    if (th.kind === "box") drawBox(ctx, th, pal);
    else if (th.kind === "dog") drawDog(ctx, th, s.t, dark);
    else drawFence(ctx, th, dark);
  }

  if (!(s.hurt > 0 && Math.floor(s.hurt * 12) % 2)) drawPostman(ctx, s, pal);

  ctx.font = "bold 14px system-ui, sans-serif";
  ctx.textAlign = "center";
  for (const p of s.pops) {
    ctx.globalAlpha = 1 - p.t / 0.9;
    ctx.fillStyle = p.text.startsWith("+") ? pal.accent : "#d13438";
    ctx.fillText(p.text, p.x + 12, p.y - p.t * 30);
  }
  ctx.globalAlpha = 1;

  // Anzeige
  ctx.textAlign = "left";
  ctx.fillStyle = dark ? "#f0f0f0" : "#242424";
  ctx.font = "600 15px system-ui, sans-serif";
  ctx.fillText(`✉ ${s.delivered} zugestellt`, 14, 24);
  ctx.textAlign = "right";
  ctx.fillStyle = "#d13438";
  ctx.fillText("♥".repeat(Math.max(0, s.hearts)) + "♡".repeat(HEARTS - Math.max(0, s.hearts)), W - 14, 24);
  ctx.fillStyle = dark ? "#f0f0f0" : "#242424";
  ctx.font = "12px system-ui, sans-serif";
  ctx.fillText(`Rekord ${s.best}`, W - 14, 42);

  if (s.phase !== "run") {
    ctx.fillStyle = dark ? "rgba(0,0,0,0.55)" : "rgba(255,255,255,0.75)";
    ctx.fillRect(0, 0, W, H);
    ctx.fillStyle = dark ? "#ffffff" : "#242424";
    ctx.textAlign = "center";
    ctx.font = "bold 24px system-ui, sans-serif";
    const title = s.phase === "start" ? "Briefkarsten, der Postbote"
      : s.phase === "pause" ? "Pause" : `Feierabend! ${s.delivered} ${s.delivered === 1 ? "Brief" : "Briefe"} zugestellt`;
    ctx.fillText(title, W / 2, 110);
    ctx.font = "15px system-ui, sans-serif";
    const sub = s.phase === "start"
      ? "Spring an die Briefkästen, um Briefe einzuwerfen. Vorsicht vor Hunden und Zäunen."
      : s.phase === "pause" ? "" : s.delivered >= s.best && s.delivered > 0 ? "Neuer Rekord!" : `Rekord: ${s.best}`;
    ctx.fillText(sub, W / 2, 140);
    ctx.font = "600 15px system-ui, sans-serif";
    ctx.fillStyle = pal.accent;
    ctx.fillText(s.phase === "over" ? "Leertaste: neue Runde" : "Leertaste oder Klick: los geht's", W / 2, 178);
  }
}

function drawPostman(ctx: CanvasRenderingContext2D, s: State, pal: Palette) {
  const x = PX, y = s.y;
  const run = s.phase === "run" && !s.jumping ? Math.sin(s.t * 18) : 0;
  // Beine
  ctx.strokeStyle = "#2b2b3a";
  ctx.lineWidth = 5;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(x + 9, y + 30); ctx.lineTo(x + 9 + run * 6, y + PH);
  ctx.moveTo(x + 15, y + 30); ctx.lineTo(x + 15 - run * 6, y + PH);
  ctx.stroke();
  // Körper in Akzentfarbe
  ctx.fillStyle = pal.accent;
  roundRect(ctx, x + 2, y + 13, 20, 19, 5);
  // Tasche mit Brief
  ctx.fillStyle = "#8a5a2b";
  roundRect(ctx, x - 4, y + 18, 12, 12, 3);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(x - 2, y + 15, 8, 5);
  // Kopf und Mütze
  ctx.fillStyle = "#f2c9a0";
  ctx.beginPath(); ctx.arc(x + 13, y + 8, 7, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = "#ffcc00";
  ctx.fillRect(x + 5, y - 1, 16, 5);
  ctx.fillRect(x + 15, y + 2, 9, 2);
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(x + 16, y + 7, 2, 2);
}

function drawBox(ctx: CanvasRenderingContext2D, th: Thing, pal: Palette) {
  ctx.fillStyle = "#7a6a58";
  ctx.fillRect(th.x + th.w / 2 - 3, th.y + th.h, 6, GROUND - th.y - th.h);
  ctx.fillStyle = th.done ? "#9e9e9e" : "#ffcc00";
  roundRect(ctx, th.x, th.y, th.w, th.h, 5);
  ctx.fillStyle = "#2b2b3a";
  ctx.fillRect(th.x + 6, th.y + 7, th.w - 12, 3);
  // Fähnchen: oben, sobald zugestellt
  ctx.fillStyle = th.done ? pal.accent : "#d13438";
  if (th.done) ctx.fillRect(th.x + th.w - 2, th.y - 12, 4, 14);
  else ctx.fillRect(th.x + th.w - 2, th.y + 8, 4, 12);
}

function drawDog(ctx: CanvasRenderingContext2D, th: Thing, t: number, dark: boolean) {
  const legs = Math.sin(t * 22) * 3;
  ctx.fillStyle = dark ? "#c08a55" : "#8d5a2b";
  roundRect(ctx, th.x + 4, th.y + 4, 24, 11, 5);
  ctx.beginPath(); ctx.arc(th.x + 5, th.y + 5, 7, 0, Math.PI * 2); ctx.fill();
  ctx.fillRect(th.x - 3, th.y + 4, 5, 4);
  ctx.fillRect(th.x + 26, th.y + 2, 8, 3);
  ctx.fillRect(th.x + 7 + legs, th.y + 14, 4, 8);
  ctx.fillRect(th.x + 21 - legs, th.y + 14, 4, 8);
  ctx.fillStyle = "#000";
  ctx.fillRect(th.x + 2, th.y + 2, 2, 2);
}

function drawFence(ctx: CanvasRenderingContext2D, th: Thing, dark: boolean) {
  ctx.fillStyle = dark ? "#d9d2c5" : "#ffffff";
  ctx.strokeStyle = dark ? "#9a917f" : "#9e9e9e";
  ctx.lineWidth = 1;
  for (const dx of [0, 10]) {
    ctx.beginPath();
    ctx.moveTo(th.x + dx, th.y + 5); ctx.lineTo(th.x + dx + 3, th.y); ctx.lineTo(th.x + dx + 6, th.y + 5);
    ctx.lineTo(th.x + dx + 6, GROUND); ctx.lineTo(th.x + dx, GROUND); ctx.closePath();
    ctx.fill(); ctx.stroke();
  }
  ctx.fillRect(th.x - 2, th.y + 10, th.w + 4, 4);
}

function roundRect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
  ctx.fill();
}

function isDark(color: string) {
  const m = color.match(/^#([0-9a-f]{6})$/i);
  if (!m) return false;
  const n = parseInt(m[1], 16);
  return ((n >> 16) * 299 + ((n >> 8) & 255) * 587 + (n & 255) * 114) / 1000 < 128;
}

/** Erkennt die geheime Eingabe „post“ oder den Konami-Code. */
export function secretWatcher(onFound: () => void) {
  const konami = ["ArrowUp", "ArrowUp", "ArrowDown", "ArrowDown", "ArrowLeft", "ArrowRight", "ArrowLeft", "ArrowRight", "b", "a"];
  let typed = "";
  let k = 0;
  return (e: KeyboardEvent) => {
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    k = key === konami[k] ? k + 1 : key === konami[0] ? 1 : 0;
    typed = (typed + (key.length === 1 ? key : " ")).slice(-12);
    if (k === konami.length || typed.endsWith("briefkarsten")) {
      k = 0;
      typed = "";
      onFound();
    }
  };
}
