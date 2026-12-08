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
// umgekehrt, Farbton und Sättigung bleiben erhalten. Kräftig farbige Hintergründe (Knöpfe,
// Balken in Markenfarbe) bleiben wie gestaltet. Für Text gilt: Hat die Originalfarbe auf dem
// neuen Hintergrund mehr Kontrast (etwa weiße Schrift auf einem blauen Knopf), bleibt sie
// stehen, und zu schwacher Kontrast wird im selben Farbton auf 4,5:1 angehoben.

/** Farbe mit Kanälen 0–255 und Deckkraft 0–1. */
export type Rgba = [number, number, number, number];

/** Hintergrund der Lesespalte im dunklen Modus (ungefähr --pane), für Text ohne eigenen Hintergrund. */
export const DARK_BASE: Rgba = [34, 35, 38, 1];

/** Helligkeit (OKLab L) von Weiß als Hintergrund und Schwarz als Text nach dem Umkehren. */
const L_DARK = 0.25;
const L_LIGHT = 0.94;

/** Liest Farben, wie getComputedStyle sie liefert: rgb()/rgba() mit Komma oder Leerzeichen, „transparent“. */
export function parseColor(s: string): Rgba | null {
  const t = s.trim().toLowerCase();
  if (t === "transparent") return [0, 0, 0, 0];
  const m = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:\s*[,/]\s*([\d.]+)(%?))?\s*\)$/.exec(t);
  if (!m) return null;
  let a = m[4] === undefined ? 1 : Number(m[4]);
  if (m[5] === "%") a /= 100;
  return [Number(m[1]), Number(m[2]), Number(m[3]), Math.max(0, Math.min(1, a))];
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

/** Ab dieser Buntheit (OKLab-Chroma) gilt ein Hintergrund als Markenfarbe, etwa ein Knopf. */
const BRAND_CHROMA = 0.1;
/** Ab dieser Buntheit bleibt eine kleine Fläche (Knopf, Etikett) in ihrer Originalfarbe. */
const BUTTON_CHROMA = 0.04;

/**
 * Hintergrund- oder Rahmenfarbe für den dunklen Modus: Weiß und Grau werden umgekehrt,
 * kräftige Farben (Knöpfe, Balken in Markenfarbe) bleiben, wie der Absender sie gestaltet hat.
 * Pastelltöne werden dunkel, behalten aber sichtbar ihren Farbton und bleiben etwas heller als
 * reines Grau, damit farbige Abschnitte nicht im Schwarz versinken. Kleine Flächen wie Knöpfe
 * (small = true) behalten schon ab leichter Buntheit ihre Farbe. Die Schrift darauf passt
 * darkText an.
 */
export function darkBg(c: Rgba, small = false): Rgba {
  const [L, a, b] = toOklab(c[0], c[1], c[2]);
  const chroma = Math.hypot(a, b);
  if (chroma > BRAND_CHROMA || (small && chroma > BUTTON_CHROMA)) return c;
  if (chroma < 0.01) return darken(c);
  // Pastell: Farbton kräftiger, Helligkeit etwas über dem Grau-Ton.
  const k = Math.min(1, chroma / BRAND_CHROMA);
  const L2 = L_DARK + 0.06 * k + (L_LIGHT - L_DARK) * (1 - Math.max(0, Math.min(1, L)));
  const boost = 1 + 1.5 * k;
  const [r, g, bl] = fromOklab(L2, a * boost, b * boost);
  return [r, g, bl, c[3]];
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

/** Mindestkontrast für Text nach WCAG AA. */
const MIN_CONTRAST = 4.5;

/**
 * Textfarbe für den dunklen Modus: die umgekehrte, außer das Original ist auf dem neuen
 * Hintergrund besser lesbar. Reicht der Kontrast nicht (etwa Markenrot als Überschrift),
 * wird die Farbe im selben Farbton heller beziehungsweise dunkler, bis er reicht.
 */
export function darkText(orig: Rgba, bg: Rgba): Rgba {
  const mapped = darken(orig);
  const pick = contrast(over(orig, bg), bg) > contrast(over(mapped, bg), bg) ? orig : mapped;
  if (contrast(over(pick, bg), bg) >= MIN_CONTRAST) return pick;
  const [L, a, b] = toOklab(pick[0], pick[1], pick[2]);
  const up = luminance(bg) < 0.18;
  let best = pick;
  for (let i = 1; i <= 20; i++) {
    const L2 = up ? L + (1 - L) * i / 20 : L * (1 - i / 20);
    const [r, g, bl] = fromOklab(L2, a, b);
    best = [r, g, bl, 1];
    if (contrast(best, bg) >= MIN_CONTRAST) break;
  }
  return best;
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

  // Erst alles lesen, dann schreiben: sonst rechnet der Browser nach jeder Änderung neu.
  type Change = { el: HTMLElement; props: [string, string][] };
  const changes: Change[] = [];

  const visit = (el: Element, parent: { bg: Rgba } | null) => {
    if (KEEP.has(el.tagName.toUpperCase()) || el.namespaceURI === "http://www.w3.org/2000/svg") return;
    const cs = view.getComputedStyle(el);
    const props: [string, string][] = [];

    // Hintergrundbilder (Fotos, Banner) bleiben, und damit auch alles darin: Text auf einem
    // Foto ist für dessen Farben gemacht.
    const image = cs.backgroundImage;
    if (image && image !== "none" && /url\(/i.test(image)) return;
    let bg = parent?.bg ?? DARK_BASE;
    const bgc = parseColor(cs.backgroundColor);
    if (bgc && bgc[3] > 0) {
      const box = el.getBoundingClientRect();
      const small = box.width > 0 && box.height > 0 && box.width <= 400 && box.height <= 80;
      const d = darkBg(bgc, small);
      props.push(["background-color", formatColor(d)]);
      bg = over(d, bg);
    }
    if (image && image !== "none" && /gradient/i.test(image)) {
      props.push(["background-image", darkenAll(image)]);
    }
    for (const side of SIDES) {
      if (cs.getPropertyValue(`border-${side}-style`) === "none" || parseFloat(cs.getPropertyValue(`border-${side}-width`)) <= 0) continue;
      const bc = parseColor(cs.getPropertyValue(`border-${side}-color`));
      if (bc && bc[3] > 0) props.push([`border-${side}-color`, formatColor(darkBg(bc))]);
    }
    // Textfarbe an jedem Element setzen: Auch bei gleicher Farbe wie beim Elternteil kann sie
    // aus einer eigenen Stilregel stammen (etwa „td { color: #000 }“) und würde dann die
    // umgefärbte Farbe des Elternteils nicht erben, sondern schwarz bleiben.
    const color = cs.color;
    const c = parseColor(color);
    if (c) props.push(["color", formatColor(darkText(c, bg))]);
    if (props.length && "style" in el) changes.push({ el: el as HTMLElement, props });
    const mine = { bg };
    for (const child of Array.from(el.children)) visit(child, mine);
  };
  visit(root, null);

  const undo: Undo[] = [];
  for (const { el, props } of changes) {
    for (const [prop, v] of props) {
      undo.push({ el, prop, value: el.style.getPropertyValue(prop), priority: el.style.getPropertyPriority(prop) });
      el.style.setProperty(prop, v, "important");
    }
  }
  saved.set(doc, undo);
  root.classList.add("bk-dark");
}
