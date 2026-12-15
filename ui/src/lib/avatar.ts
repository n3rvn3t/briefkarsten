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
 * Ist ein Logo überwiegend dunkel (etwa ein schwarzes Symbol auf transparentem Grund)?
 * Dann bekommt es im dunklen Modus einen hellen Kreis, sonst ginge es unter.
 * `rgba` sind die Pixel aus getImageData; zählt nur, was deckend genug ist.
 */
export function isDarkLogo(rgba: ArrayLike<number>, threshold = 0.3): boolean {
  let sum = 0, n = 0;
  for (let i = 0; i + 3 < rgba.length; i += 4) {
    const a = rgba[i + 3];
    if (a < 128) continue;
    sum += (0.299 * rgba[i] + 0.587 * rgba[i + 1] + 0.114 * rgba[i + 2]) / 255;
    n++;
  }
  return n > 0 && sum / n < threshold;
}

const darkLogos = new Map<string, boolean>();

/** Logo vermessen (einmal je Bild). Gelingt das nicht, gilt es als hell. */
export function darkLogo(img: HTMLImageElement): boolean {
  const key = img.currentSrc || img.src;
  const known = darkLogos.get(key);
  if (known !== undefined) return known;
  let dark = false;
  try {
    const size = 32;
    const c = document.createElement("canvas");
    c.width = size; c.height = size;
    const ctx = c.getContext("2d", { willReadFrequently: true });
    if (ctx) {
      ctx.drawImage(img, 0, 0, size, size);
      dark = isDarkLogo(ctx.getImageData(0, 0, size, size).data);
    }
  } catch { /* fremdes Bild ohne Freigabe: nicht lesbar */ }
  darkLogos.set(key, dark);
  return dark;
}
