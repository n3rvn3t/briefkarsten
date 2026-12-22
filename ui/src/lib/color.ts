// Umrechnung zwischen Farbcode und Farbton, Sättigung, Helligkeit (für ColorPicker.svelte).

/** Farbton 0–359, Sättigung und Helligkeit 0–1. */
export interface Hsv { h: number; s: number; v: number }

/** „#rrggbb“, „rrggbb“ oder „#rgb“; sonst null. */
export function hexToHsv(hex: string): Hsv | null {
  let c = hex.trim().replace(/^#/, "");
  if (/^[0-9a-f]{3}$/i.test(c)) c = c.replace(/./g, "$&$&");
  if (!/^[0-9a-f]{6}$/i.test(c)) return null;
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16) / 255);
  const max = Math.max(r, g, b), d = max - Math.min(r, g, b);
  const h = !d ? 0 : max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return { h: Math.round(h * 60) % 360, s: max ? d / max : 0, v: max };
}

export function hsvToHex({ h, s, v }: Hsv): string {
  const f = (n: number) => {
    const k = (n + h / 60) % 6;
    return Math.round((v - v * s * Math.max(0, Math.min(k, 4 - k, 1))) * 255).toString(16).padStart(2, "0");
  };
  return `#${f(5)}${f(3)}${f(1)}`;
}
