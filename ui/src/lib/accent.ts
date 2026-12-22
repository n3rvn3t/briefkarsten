// Lesbarkeit der frei wählbaren Akzentfarbe: Auf hellen Farben (etwa Gelb) wäre weiße
// Schrift nicht zu erkennen, und als Schriftfarbe auf Weiß wären sie zu blass.

const channel = (v: number) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const luminance = (c: number[]) => 0.2126 * channel(c[0] / 255) + 0.7152 * channel(c[1] / 255) + 0.0722 * channel(c[2] / 255);

/** Kontrastverhältnis nach WCAG (1 bis 21). */
export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(rgb(a)), luminance(rgb(b))].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

const DARK = "#14131f";

/** Schrift auf einer Fläche in der Farbe: weiß, bei hellen Farben fast schwarz. */
export const onColor = (hex: string): string => (contrast(hex, "#ffffff") >= 4 ? "#ffffff" : DARK);

/** Die Farbe als Schrift auf hellem Grund; zu helle Farben werden abgedunkelt. */
export function textColor(hex: string): string {
  let c = rgb(hex);
  const out = () => `#${c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;
  // 5,2 gegen Weiß lässt auf leicht getönten Flächen noch mindestens 4,5 übrig.
  for (let i = 0; i < 40 && contrast(out(), "#ffffff") < 5.2; i++) c = c.map((v) => v * 0.93);
  return out();
}
