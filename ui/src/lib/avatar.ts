// Avatare für Adressen, die nicht aus einer Mail stammen (etwa Vorschläge im Empfängerfeld).
// Gleiche Regeln wie im Rust-Crate `avatar` (crates/avatar/src/lib.rs): Logo der Hauptdomain,
// bei Freemail-Anbietern und als Rückfall Initialen auf einer stabilen Farbe. Ändert sich
// dort etwas, muss es hier mitgezogen werden; avatar.test.ts prüft dieselben Fälle.
import type { Avatar, Initials } from "./types";

const FREEMAIL = new Set([
  "gmail.com", "googlemail.com", "outlook.com", "outlook.de", "hotmail.com", "hotmail.de",
  "live.com", "live.de", "msn.com", "yahoo.com", "yahoo.de", "icloud.com", "me.com", "mac.com",
  "aol.com", "aol.de", "gmx.de", "gmx.net", "gmx.at", "gmx.ch", "web.de", "t-online.de",
  "freenet.de", "posteo.de", "mailbox.org", "proton.me", "protonmail.com", "gmx.com", "mail.de",
  "yandex.com", "mail.ru", "zoho.com", "tutanota.com", "tuta.io",
]);

const PALETTE = [
  "#0f6cbd", "#c239b3", "#038387", "#8764b8", "#ca5010", "#498205",
  "#4f6bed", "#986f0b", "#b4009e", "#00727a", "#a4262c", "#5c2e91",
];

/** Bis zu zwei Initialen aus dem Anzeigenamen, sonst aus dem Local-Part der Adresse. */
export function initials(name: string | null | undefined, email: string): string {
  const n = name?.trim();
  const words = n && !n.includes("@")
    ? n.split(/[\s,]+/).filter(Boolean)
    : (email.split("@")[0] ?? "").split(/[._-]/).filter(Boolean);
  const first = (w: string) => [...w].find((c) => /[\p{L}\p{N}]/u.test(c))?.toUpperCase() ?? "";
  let out = words.length ? first(words[0]) : "";
  if (words.length > 1) out += first(words[words.length - 1]);
  return out || "?";
}

/** Stabile Farbe je Adresse (FNV-1a über die ASCII-kleingeschriebenen UTF-8-Bytes). */
export function colorFor(email: string): string {
  let h = 0x811c9dc5;
  for (const b of new TextEncoder().encode(email.replace(/[A-Z]/g, (c) => c.toLowerCase()))) {
    h ^= b;
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return PALETTE[h % PALETTE.length];
}

/** Registrierbare Domain grob bestimmen: `news.shop.example.de` → `example.de`. */
export function baseDomain(domain: string): string {
  const parts = domain.split(".").filter(Boolean);
  const twoLevel = ["co.uk", "com.au", "co.at", "or.at", "co.jp", "com.br"];
  const keep = parts.length >= 3 && twoLevel.includes(parts.slice(-2).join(".")) ? 3 : 2;
  return parts.slice(Math.max(0, parts.length - keep)).join(".");
}

export function avatarFor(name: string | null | undefined, email: string): Avatar {
  const fallback: Initials = { text: initials(name, email), color: colorFor(email) };
  const at = email.lastIndexOf("@");
  const domain = at >= 0 ? email.slice(at + 1).trim().toLowerCase() : "";
  if (!domain || FREEMAIL.has(domain)) return { kind: "initials", ...fallback };
  // Grobe Hauptdomain als Schlüssel; das Backend prüft sie mit der Public Suffix List
  // und fragt nichts ab, wenn die Domain unter einer Plattform wie github.io liegt.
  return { kind: "favicon", domain: baseDomain(domain), fallback };
}

/**
 * Füllt das Bild den runden Avatar ganz aus? Das ist so, wenn ein Kreis knapp innerhalb
 * des Bildrands fast überall deckend ist, etwa bei Symbolen mit eigenem farbigem Grund
 * (eckig oder rund). Freigestellte Logos wie ein einzelner Buchstabe fallen durch und
 * sitzen weiter kleiner auf einem Kreis. `rgba` ist ein quadratisches Bild mit `size` Pixeln Kantenlänge.
 */
export function fillsCircle(rgba: ArrayLike<number>, size: number, need = 0.9): boolean {
  const steps = 32, r = size * 0.44, mid = (size - 1) / 2;
  let solid = 0;
  for (let i = 0; i < steps; i++) {
    const t = (i / steps) * 2 * Math.PI;
    const x = Math.round(mid + r * Math.cos(t)), y = Math.round(mid + r * Math.sin(t));
    if (rgba[(y * size + x) * 4 + 3] >= 200) solid++;
  }
  return solid / steps >= need;
}

const fills = new Map<string, boolean>();

/** Füllt das geladene Logo den Kreis aus? Einmal je Bild gemessen; gelingt das nicht, gilt es als freigestellt. */
export function logoFills(img: HTMLImageElement): boolean {
  const key = img.currentSrc || img.src;
  const known = fills.get(key);
  if (known !== undefined) return known;
  let fill = false;
  try {
    const size = 32;
    const c = document.createElement("canvas");
    c.width = size; c.height = size;
    const ctx = c.getContext("2d", { willReadFrequently: true });
    if (ctx) {
      ctx.drawImage(img, 0, 0, size, size);
      fill = fillsCircle(ctx.getImageData(0, 0, size, size).data, size);
    }
  } catch { /* fremdes Bild ohne Freigabe: nicht lesbar */ }
  fills.set(key, fill);
  return fill;
}
