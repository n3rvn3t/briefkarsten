// Dunkler Modus für HTML-Mails.
//
// Früher lag ein CSS-Filter (invert + hue-rotate + contrast) über der ganzen Mail, und Bilder
// wurden mit einem zweiten Filter zurückgedreht. Das ging nicht sauber auf: hue-rotate ist nur
// eine Näherung und schneidet kräftige Farben nach jedem Schritt ab, und der Kontrast-Anteil
// wurde bei Bildern nie zurückgenommen. Logos und Fotos wirkten dadurch blass oder farbfalsch,
// Bilder in Elementen mit Hintergrundbild wurden sogar doppelt umgekehrt.
//
// Jetzt bleiben Bilder, Videos und SVG-Grafiken unangetastet. Stattdessen bekommen Text-,
// Hintergrund- und Rahmenfarben eine dunkle Entsprechung: Die Helligkeit wird im OKLab-Farbraum
// umgekehrt, der Farbton bleibt erhalten. Jede Fläche wird dunkel, auch Knöpfe in Markenfarbe
// (die nur so weit, dass weiße Schrift gut lesbar ist), und jede Schrift wird hell, mit
// mindestens 7:1 Kontrast zu ihrem Hintergrund.

/** Farbe mit Kanälen 0–255 und Deckkraft 0–1. */
export type Rgba = [number, number, number, number];

/** Hintergrund der Lesespalte im dunklen Modus (ungefähr --pane), für Text ohne eigenen Hintergrund. */
export const DARK_BASE: Rgba = [34, 35, 38, 1];

/** Helligkeit (OKLab L) von Weiß als Hintergrund und Schwarz als Text nach dem Umkehren. */
const L_DARK = 0.25;
const L_LIGHT = 0.94;

/**
 * Liest Farben, wie getComputedStyle sie liefert: rgb()/rgba() mit Komma oder Leerzeichen,
 * „transparent“ und moderne Schreibweisen, die der Browser unverändert durchreicht
 * (oklch(), oklab(), lab(), lch(), color(srgb …), color(display-p3 …)). Farben außerhalb
 * von sRGB werden auf sRGB abgebildet.
 */
export function parseColor(s: string): Rgba | null {
  const t = s.trim().toLowerCase();
  if (t === "transparent") return [0, 0, 0, 0];
  const m = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:\s*[,/]\s*([\d.]+)(%?))?\s*\)$/.exec(t);
  if (m) {
    let a = m[4] === undefined ? 1 : Number(m[4]);
    if (m[5] === "%") a /= 100;
    return [Number(m[1]), Number(m[2]), Number(m[3]), Math.max(0, Math.min(1, a))];
  }
  return parseModern(t);
}

/** Zahl aus einer Farbangabe; „none“ ist 0, Prozent wird mit `pct` (Wert bei 100 %) umgerechnet. */
function num(v: string, pct: number): number {
  if (v === "none") return 0;
  if (v.endsWith("%")) return (parseFloat(v) / 100) * pct;
  if (v.endsWith("deg")) return parseFloat(v);
  return parseFloat(v);
}

function parseModern(t: string): Rgba | null {
  const m = /^(oklch|oklab|lab|lch|color)\(\s*([^)]*)\)$/.exec(t);
  if (!m) return null;
  const [main, alpha] = m[2].split("/").map((x) => x.trim());
  let parts = main.split(/[\s,]+/).filter(Boolean);
  let space = m[1];
  if (space === "color") {
    space = parts[0] ?? "";
    parts = parts.slice(1);
  }
  if (parts.length < 3) return null;
  const a = alpha === undefined ? 1 : Math.max(0, Math.min(1, num(alpha, 1)));
  const clampLin = (lin: number[]): Rgba => {
    const c = (v: number) => Math.max(0, Math.min(255, fromLin(Math.max(0, Math.min(1, v)))));
    return [c(lin[0]), c(lin[1]), c(lin[2]), a];
  };
  let rgb: [number, number, number] | null = null;
  switch (space) {
    case "oklab": {
      rgb = fromOklab(num(parts[0], 1), num(parts[1], 0.4), num(parts[2], 0.4));
      break;
    }
    case "oklch": {
      const L = num(parts[0], 1), C = num(parts[1], 0.4), h = (num(parts[2], 1) * Math.PI) / 180;
      rgb = fromOklab(L, C * Math.cos(h), C * Math.sin(h));
      break;
    }
    case "lab":
    case "lch": {
      const L = num(parts[0], 100);
      let A: number, B: number;
      if (space === "lab") {
        A = num(parts[1], 125); B = num(parts[2], 125);
      } else {
        const C = num(parts[1], 150), h = (num(parts[2], 1) * Math.PI) / 180;
        A = C * Math.cos(h); B = C * Math.sin(h);
      }
      return clampLin(labToLinSrgb(L, A, B));
    }
    case "srgb":
      return [num(parts[0], 1) * 255, num(parts[1], 1) * 255, num(parts[2], 1) * 255, a].map((v, i) => (i < 3 ? Math.max(0, Math.min(255, v)) : v)) as Rgba;
    case "srgb-linear":
      return clampLin([num(parts[0], 1), num(parts[1], 1), num(parts[2], 1)]);
    case "display-p3": {
      const [r, g, b] = [num(parts[0], 1), num(parts[1], 1), num(parts[2], 1)].map((v) => toLin(v * 255));
      // Display-P3 (linear) nach sRGB (linear).
      return clampLin([
        1.2249401 * r - 0.2249404 * g + 0 * b,
        -0.0420569 * r + 1.0420571 * g + 0 * b,
        -0.0196376 * r - 0.0786361 * g + 1.0982735 * b,
      ]);
    }
    default:
      return null;
  }
  return rgb ? [rgb[0], rgb[1], rgb[2], a] : null;
}

/** CIE Lab (D50) nach linearem sRGB (D65, mit Bradford-Anpassung). */
function labToLinSrgb(L: number, A: number, B: number): number[] {
  const fy = (L + 16) / 116, fx = fy + A / 500, fz = fy - B / 200;
  const e = 216 / 24389, k = 24389 / 27;
  const f = (v: number) => (v ** 3 > e ? v ** 3 : (116 * v - 16) / k);
  const X = f(fx) * 0.3457 / 0.3585, Y = L > k * e ? fy ** 3 : L / k, Z = f(fz) * (1 - 0.3457 - 0.3585) / 0.3585;
  // D50 → D65 (Bradford), dann XYZ → lineares sRGB.
  const X65 = 0.9554734527042182 * X - 0.023098536874261423 * Y + 0.0632593086610217 * Z;
  const Y65 = -0.028369706963208136 * X + 1.0099954580058226 * Y + 0.021041398966943008 * Z;
  const Z65 = 0.012314001688319899 * X - 0.020507696433477912 * Y + 1.3303659366080753 * Z;
  return [
    3.2409699419045226 * X65 - 1.537383177570094 * Y65 - 0.4986107602930034 * Z65,
    -0.9692436362808796 * X65 + 1.8759675015077202 * Y65 + 0.04155505740717559 * Z65,
    0.05563007969699366 * X65 - 0.20397695888897652 * Y65 + 1.0569715142428786 * Z65,
  ];
}

export function formatColor([r, g, b, a]: Rgba): string {
  const R = Math.round(r), G = Math.round(g), B = Math.round(b);
  return a >= 1 ? `rgb(${R}, ${G}, ${B})` : `rgba(${R}, ${G}, ${B}, ${Math.round(a * 1000) / 1000})`;
}

const toLin = (c: number) => { const v = c / 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
const fromLin = (v: number) => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);

function toOklab(r: number, g: number, b: number): [number, number, number] {
  const R = toLin(r), G = toLin(g), B = toLin(b);
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

/** OKLab nach linearem sRGB (ohne Abschneiden). */
function oklabToLin(L: number, a: number, b: number): [number, number, number] {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

const inGamut = (c: number[]) => c.every((v) => v >= -1e-4 && v <= 1 + 1e-4);

/** OKLab nach sRGB; liegt die Farbe außerhalb, wird die Sättigung verringert, nicht der Farbton. */
function fromOklab(L: number, a: number, b: number): [number, number, number] {
  let lin = oklabToLin(L, a, b);
  if (!inGamut(lin)) {
    let lo = 0, hi = 1;
    for (let i = 0; i < 16; i++) {
      const k = (lo + hi) / 2;
      if (inGamut(oklabToLin(L, a * k, b * k))) lo = k; else hi = k;
    }
    lin = oklabToLin(L, a * lo, b * lo);
  }
  const c = (v: number) => Math.max(0, Math.min(255, fromLin(Math.max(0, Math.min(1, v)))));
  return [c(lin[0]), c(lin[1]), c(lin[2])];
}

/** Dunkle Entsprechung einer Farbe: Helligkeit umkehren, Farbton und Sättigung behalten. */
export function darken(c: Rgba): Rgba {
  const [L, a, b] = toOklab(c[0], c[1], c[2]);
  const L2 = L_DARK + (L_LIGHT - L_DARK) * (1 - Math.max(0, Math.min(1, L)));
  const [r, g, bl] = fromOklab(L2, a, b);
  return [r, g, bl, c[3]];
}

/** Höchste Helligkeit (OKLab L) eines Hintergrunds im dunklen Modus, auch für Knöpfe in Markenfarbe. */
const BG_MAX_L = 0.44;

/**
 * Hintergrundfarbe für den dunklen Modus. Jede Fläche wird dunkel, damit helle Schrift darauf
 * immer lesbar ist. Was schon dunkel ist (etwa ein schwarzer Block mit weißer Schrift), bleibt
 * genau so. Helle Flächen: Weiß und Grau werden umgekehrt, Pastelltöne werden dunkel, behalten
 * aber verstärkt ihren Farbton und bleiben etwas heller als Grau. Kräftige Farben (Knöpfe,
 * Balken in Markenfarbe) behalten Farbton und Sättigung und werden nur so weit abgedunkelt,
 * dass weiße Schrift darauf gut lesbar ist.
 */
export function darkBg(c: Rgba): Rgba {
  const [L, a, b] = toOklab(c[0], c[1], c[2]);
  if (L <= BG_MAX_L) return c;
  const chroma = Math.hypot(a, b);
  const k = chroma < 0.01 ? 0 : Math.min(1, chroma / 0.1);
  const inverted = L_DARK + 0.06 * k + (L_LIGHT - L_DARK) * (1 - Math.min(1, L));
  const target = Math.min(BG_MAX_L, inverted * (1 - k) + BG_MAX_L * k);
  const boost = k > 0 && k < 1 ? 1 + 1.5 * k : 1;
  const [r, g, bl] = fromOklab(target, a * boost, b * boost);
  return [r, g, bl, c[3]];
}

/**
 * Rahmenfarbe: Auf einer ursprünglich dunklen Fläche bleibt der Rahmen, wie er ist (weißer
 * Rahmen um einen Knopf auf Schwarz). Auf heller Fläche wird seine Helligkeit umgekehrt, damit
 * er auf der abgedunkelten Fläche sichtbar bleibt.
 */
export function darkBorder(c: Rgba, origBg: Rgba): Rgba {
  return luminance(origBg) < 0.18 ? c : darken(c);
}

/** Relative Leuchtdichte nach WCAG. */
export function luminance([r, g, b]: Rgba): number {
  return 0.2126 * toLin(r) + 0.7152 * toLin(g) + 0.0722 * toLin(b);
}

/** Kontrastverhältnis nach WCAG (1–21). */
export function contrast(x: Rgba, y: Rgba): number {
  const a = luminance(x), b = luminance(y);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

/** Halbtransparente Farbe über einen deckenden Hintergrund legen. */
export function over(c: Rgba, bg: Rgba): Rgba {
  const a = c[3];
  return [c[0] * a + bg[0] * (1 - a), c[1] * a + bg[1] * (1 - a), c[2] * a + bg[2] * (1 - a), 1];
}

/** Mindestkontrast für Text; über WCAG AA (4,5:1), damit Schrift im dunklen Modus klar hervortritt. */
const MIN_CONTRAST = 7;
/** Mindesthelligkeit (OKLab L) von Text im dunklen Modus. */
const TEXT_MIN_L = 0.82;

/**
 * Textfarbe für den dunklen Modus: immer hell. Dunkle Schrift wird umgekehrt (Schwarz wird
 * fast Weiß), helle bleibt hell, farbige behält ihren Farbton. Reicht der Kontrast zum
 * Hintergrund nicht, wird sie weiter aufgehellt, notfalls bis Weiß. Schon lesbare helle oder
 * kräftige Schrift bleibt unverändert (4,5:1, bei großer Schrift 3:1).
 */
export function darkText(orig: Rgba, bg: Rgba, large = false): Rgba {
  const [L, a, b] = toOklab(orig[0], orig[1], orig[2]);
  // Helle oder kräftige Schrift, die auf dem dunklen Grund schon gut lesbar ist (etwa rote
  // Überschrift auf Schwarz), bleibt in ihrer Farbe. Große Schrift braucht weniger Kontrast.
  if (L >= 0.5 && contrast(over(orig, bg), bg) >= (large ? 3 : 4.5)) return orig;
  const inv = L_DARK + (L_LIGHT - L_DARK) * (1 - Math.max(0, Math.min(1, L)));
  let L2 = Math.max(TEXT_MIN_L, L, inv);
  let best: Rgba = [...fromOklab(L2, a, b), 1];
  for (let i = 1; i <= 20 && contrast(best, bg) < MIN_CONTRAST; i++) {
    L2 = Math.min(1, L2 + 0.02);
    const fade = 1 - i / 20;
    best = [...fromOklab(L2, a * fade, b * fade), 1];
  }
  // Absicherung: Bleibt der Hintergrund doch hell (etwa durch eine Regel der Mail, die wir
  // nicht sehen), wäre helle Schrift unlesbar. Dann lieber dunkle Schrift.
  const dark: Rgba = [24, 24, 24, 1];
  if (contrast(best, bg) < 4.5 && contrast(dark, bg) > contrast(best, bg)) return dark;
  return best;
}

/** Enthält ein background-image eine Bildadresse, die geladen wird (data: immer, http nur wenn erlaubt)? */
export function hasLoadableUrl(image: string, remote: boolean): boolean {
  for (const m of image.matchAll(/url\(\s*["']?([^"')]*)/gi)) {
    const u = m[1].trim().toLowerCase();
    if (u.startsWith("data:") || (remote && /^(https?:)?\/\//.test(u)) || (remote && !/^[a-z]+:/.test(u))) return true;
  }
  return false;
}

/** Alle rgb()/rgba()-Farben in einem Wert (etwa einem Farbverlauf) wie Hintergründe behandeln. */
export function darkenAll(value: string): string {
  return value.replace(/rgba?\([^)]*\)/gi, (m) => {
    const c = parseColor(m);
    return c ? formatColor(darkBg(c)) : m;
  });
}

// ---------------------------------------------------------------------------------------------
// Anwenden auf ein Dokument

/** Elemente, deren Inhalt unverändert bleibt (Bilder, Grafiken, eingebettete Inhalte). */
const KEEP = new Set(["IMG", "PICTURE", "VIDEO", "CANVAS", "SVG", "IFRAME", "OBJECT", "EMBED", "AUDIO"]);
const SIDES = ["top", "right", "bottom", "left"] as const;

/** Gesetzte Eigenschaft mit ihrem vorherigen Inline-Wert, damit sich das Abdunkeln zurücknehmen lässt. */
type Undo = { el: HTMLElement; prop: string; value: string; priority: string };
const saved = new WeakMap<Document, Undo[]>();

/**
 * Bringt die Mail eine eigene dunkle Darstellung mit? Erkennbar an `color-scheme` mit „dark“
 * oder an Regeln für `prefers-color-scheme: dark` in ihren Stilen.
 */
export function supportsDark(css: string): boolean {
  return /prefers-color-scheme\s*:\s*dark/i.test(css) || /color-scheme\s*:[^;}]*\bdark\b/i.test(css);
}

/**
 * Ist die Mail schon dunkel gestaltet? Maßgeblich ist der Hintergrund der Seite oder des
 * ersten großen Blocks, der fast die ganze Breite einnimmt (typisch für Newsletter).
 */
export function alreadyDark(doc: Document): boolean {
  const view = doc.defaultView;
  const body = doc.body;
  if (!view || !body) return false;
  const width = body.getBoundingClientRect().width || 1;
  const bgOf = (el: Element) => parseColor(view.getComputedStyle(el).backgroundColor);
  for (const el of [doc.documentElement, body]) {
    const c = bgOf(el);
    if (c && c[3] > 0.5) return luminance(c) < 0.2;
  }
  // Erster großer Block (bis drei Ebenen tief) mit eigener Hintergrundfarbe.
  let level: Element[] = [body];
  for (let depth = 0; depth < 3; depth++) {
    const next: Element[] = [];
    for (const parent of level) {
      for (const el of Array.from(parent.children)) {
        if (el.getBoundingClientRect().width < width * 0.8) continue;
        const c = bgOf(el);
        if (c && c[3] > 0.5) return luminance(c) < 0.2;
        next.push(el);
      }
    }
    level = next;
  }
  return false;
}

/** Liegen zwei Farben so nah beieinander, dass sie als dieselbe Fläche gelten? */
function sameColor(a: Rgba, b: Rgba): boolean {
  return Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) <= 12;
}

/**
 * Flächen, die nur den Seitenhintergrund der Mail bilden: html, body und Blöcke über (fast) die
 * ganze Breite in derselben Farbe wie der Seitenhintergrund. Im dunklen Modus werden sie
 * durchsichtig, damit die Mail ohne abgesetzten Kasten im Lesebereich steht (auch kein heller
 * Streifen unter einer kurzen Mail). Karten und Kästen schmaler als die Seite behalten ihre Farbe.
 */
export function pageLayers(doc: Document): HTMLElement[] {
  const view = doc.defaultView;
  const body = doc.body;
  if (!view || !body) return [];
  const width = body.getBoundingClientRect().width || 1;
  const bgOf = (el: Element) => {
    const c = parseColor(view.getComputedStyle(el).backgroundColor);
    return c && c[3] > 0.5 ? c : null;
  };
  const wide = (el: Element) => el.getBoundingClientRect().width >= width * 0.95;
  let page: Rgba | null = null;
  const out: HTMLElement[] = [];
  const take = (el: Element) => {
    const c = bgOf(el);
    if (!c) return;
    if (!page) page = c;
    if (sameColor(c, page)) out.push(el as HTMLElement);
  };
  take(doc.documentElement);
  take(body);
  let level: Element[] = [body];
  for (let depth = 0; depth < 4; depth++) {
    const next: Element[] = [];
    for (const parent of level) {
      for (const el of Array.from(parent.children)) {
        if (KEEP.has(el.tagName.toUpperCase()) || !wide(el)) continue;
        take(el);
        next.push(el);
      }
    }
    level = next;
  }
  return out;
}

/**
 * Helle Inseln in einer schon dunklen Mail: Bringt die Mail eigene Regeln für den dunklen
 * Modus mit, färben die oft nur die Schrift hell, während Tabellen mit `bgcolor="#ffffff"` weiß
 * bleiben (helle Schrift auf Weiß). Solche Flächen werden abgedunkelt und Schrift darauf, die
 * dann zu dunkel wäre, aufgehellt. Flächen mit gut lesbarer dunkler Schrift (etwa ein weißer
 * Kasten um ein Logo) bleiben hell.
 */
function repairIslands(doc: Document, set: (el: HTMLElement, prop: string, v: string) => void): void {
  const view = doc.defaultView;
  if (!view) return;
  const islands = new Map<Element, Rgba>();
  const directText = (el: Element) => Array.from(el.childNodes).some((n) => n.nodeType === 3 && (n.textContent ?? "").trim());
  const walk = (el: Element, bgEl: Element | null, bg: Rgba) => {
    if (KEEP.has(el.tagName.toUpperCase()) || el.namespaceURI === "http://www.w3.org/2000/svg") return;
    const cs = view.getComputedStyle(el);
    const c = parseColor(cs.backgroundColor);
    if (c && c[3] > 0.5) { bgEl = el; bg = over(c, bg); }
    if (bgEl && directText(el) && luminance(bg) > 0.4) {
      const t = parseColor(cs.color) ?? [0, 0, 0, 1];
      if (contrast(over(t, bg), bg) < 3) islands.set(bgEl, bg);
    }
    for (const child of Array.from(el.children)) walk(child, bgEl, bg);
  };
  walk(doc.documentElement, null, DARK_BASE);
  if (!islands.size) return;
  // Zweiter Durchgang: Flächen abdunkeln, Schrift darin bei Bedarf aufhellen.
  const fix = (el: Element, bg: Rgba | null) => {
    if (KEEP.has(el.tagName.toUpperCase()) || el.namespaceURI === "http://www.w3.org/2000/svg") return;
    const island = islands.get(el);
    if (island && "style" in el) {
      bg = darkBg(island);
      set(el as HTMLElement, "background-color", formatColor(bg));
    } else if (bg) {
      const c = parseColor(view.getComputedStyle(el).backgroundColor);
      if (c && c[3] > 0.5) bg = luminance(c) > 0.4 ? null : over(c, bg);
    }
    if (bg && "style" in el) {
      const cs = view.getComputedStyle(el);
      const t = parseColor(cs.color) ?? [0, 0, 0, 1];
      if (contrast(over(t, bg), bg) < 4.5) set(el as HTMLElement, "color", formatColor(darkText(t, bg)));
    }
    for (const child of Array.from(el.children)) fix(child, bg);
  };
  fix(doc.documentElement, null);
}

/** Ist die Mail gerade abgedunkelt? */
export function isDark(doc: Document): boolean {
  return saved.has(doc);
}

/** Dunklen Modus auf ein Maildokument anwenden oder (on = false) wieder zurücknehmen. */
export function setDark(doc: Document, on: boolean): void {
  if (on === isDark(doc)) return;
  if (!on) {
    // Nur die eigenen Eigenschaften zurücksetzen; andere Inline-Stile (etwa der Zoom) bleiben.
    for (const { el, prop, value, priority } of saved.get(doc)!.reverse()) {
      if (value) el.style.setProperty(prop, value, priority); else el.style.removeProperty(prop);
    }
    saved.delete(doc);
    doc.documentElement.classList.remove("bk-dark");
    return;
  }
  const view = doc.defaultView;
  const root = doc.documentElement;
  if (!view || !root) return;
  // Mails mit eigener dunkler Darstellung: die nutzen statt umzufärben.
  const css = Array.from(doc.querySelectorAll("style")).map((st) => st.textContent ?? "").join("\n") + (root.getAttribute("style") ?? "");
  const undo: Undo[] = [];
  const set = (el: HTMLElement, prop: string, v: string) => {
    undo.push({ el, prop, value: el.style.getPropertyValue(prop), priority: el.style.getPropertyPriority(prop) });
    el.style.setProperty(prop, v, "important");
  };
  // Zum Schluss: Seitenhintergrund durchsichtig, und das Dokument gilt als dunkel. Sonst legt der
  // Browser hinter ein helles Dokument im dunklen Rahmen eine weiße Fläche (heller Streifen unten).
  const finish = () => {
    for (const el of pageLayers(doc)) set(el, "background-color", "transparent");
    if (root.style.getPropertyValue("color-scheme") !== "dark") set(root, "color-scheme", "dark");
    saved.set(doc, undo);
    root.classList.add("bk-dark");
  };
  const own = supportsDark(css);
  if (own) set(root, "color-scheme", "dark");
  // Schon dunkel gestaltete Mails bleiben, wie sie sind; nur helle Inseln mit unlesbarer
  // Schrift werden abgedunkelt.
  if (alreadyDark(doc)) {
    repairIslands(doc, set);
    finish();
    return;
  }
  // Mail mit eigener dunkler Darstellung, die aber nicht dunkel ist: wie jede andere umfärben.
  if (own) {
    const u = undo.pop()!;
    if (u.value) u.el.style.setProperty(u.prop, u.value, u.priority); else u.el.style.removeProperty(u.prop);
  }
  // Externe Bilder erlaubt? Steht in der Content-Security-Policy der Mailansicht.
  const csp = doc.querySelector('meta[http-equiv="Content-Security-Policy"]')?.getAttribute("content") ?? "";
  const remote = /img-src[^;]*https?:/i.test(csp) || !csp;

  // Erst alles lesen, dann schreiben: sonst rechnet der Browser nach jeder Änderung neu.
  type Change = { el: HTMLElement; props: [string, string][] };
  const changes: Change[] = [];

  // bg: neuer Hintergrund (für die Schrift), orig: ursprünglicher (für Rahmen).
  const visit = (el: Element, parent: { bg: Rgba; orig: Rgba } | null) => {
    if (KEEP.has(el.tagName.toUpperCase()) || el.namespaceURI === "http://www.w3.org/2000/svg") {
      // Produktfotos werden in Shop-Mails oft mit „mix-blend-mode: multiply“ auf eine helle
      // Kachel gelegt, damit ihr weißer Rand verschwindet. Auf dunklem Grund färbt das das ganze
      // Foto dunkel. Deshalb normal zeichnen und die ursprüngliche helle Kachel dahinterlegen.
      if ("style" in el) {
        const blend = view.getComputedStyle(el).getPropertyValue("mix-blend-mode");
        if (blend && blend !== "normal") {
          const props: [string, string][] = [["mix-blend-mode", "normal"]];
          const tile = parent?.orig ?? [255, 255, 255, 1];
          if (luminance(tile) > 0.5) props.push(["background-color", formatColor([tile[0], tile[1], tile[2], 1])]);
          changes.push({ el: el as HTMLElement, props });
        }
      }
      return;
    }
    const cs = view.getComputedStyle(el);
    const props: [string, string][] = [];

    // Hintergrundbilder (Fotos, Banner) bleiben, und damit auch alles darin: Text auf einem
    // Foto ist für dessen Farben gemacht.
    // Zählt nur, wenn das Bild auch geladen wird: Externe Bilder sperrt die Mailansicht, bis
    // man sie erlaubt. Ein gesperrtes Hintergrundbild würde sonst die ganze Mail hell lassen.
    // Große Flächen mit Bild (Muster als Rahmen um die ganze Mail) werden trotzdem abgedunkelt.
    const image = cs.backgroundImage;
    if (image && image !== "none" && hasLoadableUrl(image, remote) && el.getBoundingClientRect().height <= 600) return;
    let bg = parent?.bg ?? DARK_BASE;
    let orig: Rgba = parent?.orig ?? [255, 255, 255, 1];
    const bgc = parseColor(cs.backgroundColor);
    if (bgc && bgc[3] > 0) {
      const d = darkBg(bgc);
      props.push(["background-color", formatColor(d)]);
      bg = over(d, bg);
      orig = over(bgc, orig);
    }
    if (image && image !== "none" && /gradient/i.test(image)) {
      props.push(["background-image", darkenAll(image)]);
    }
    for (const side of SIDES) {
      if (cs.getPropertyValue(`border-${side}-style`) === "none" || parseFloat(cs.getPropertyValue(`border-${side}-width`)) <= 0) continue;
      const bc = parseColor(cs.getPropertyValue(`border-${side}-color`));
      if (bc && bc[3] > 0) props.push([`border-${side}-color`, formatColor(darkBorder(bc, orig))]);
    }
    // Textfarbe an jedem Element setzen: Auch bei gleicher Farbe wie beim Elternteil kann sie
    // aus einer eigenen Stilregel stammen (etwa „td { color: #000 }“) und würde dann die
    // umgefärbte Farbe des Elternteils nicht erben, sondern schwarz bleiben.
    // Unbekannte Farbschreibweisen (etwa oklch()) gelten als Schwarz und werden damit hell.
    const c = parseColor(cs.color) ?? [0, 0, 0, 1];
    const size = parseFloat(cs.fontSize) || 16;
    const large = size >= 24 || (size >= 18.5 && (parseInt(cs.fontWeight) || 400) >= 700);
    const text = formatColor(darkText(c, bg, large));
    props.push(["color", text]);
    // Manche Mails färben Schrift über -webkit-text-fill-color; die würde „color“ überdecken.
    const fill = cs.getPropertyValue("-webkit-text-fill-color");
    if (fill && fill !== cs.color && fill !== "currentcolor") props.push(["-webkit-text-fill-color", text]);
    if (props.length && "style" in el) changes.push({ el: el as HTMLElement, props });
    const mine = { bg, orig };
    for (const child of Array.from(el.children)) visit(child, mine);
  };
  visit(root, null);

  for (const { el, props } of changes) {
    for (const [prop, v] of props) set(el, prop, v);
  }
  finish();
}
