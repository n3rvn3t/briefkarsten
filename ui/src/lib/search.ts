// Suchoperatoren für den Sofortfilter der Liste; dieselbe Sprache wie
// mail_core::query auf der Rust-Seite (lokale Suche und Serversuche).
import type { MessageSummary } from "./types";

export interface Query {
  words: string[];
  notWords: string[];
  from: string[];
  to: string[];
  subject: string[];
  hasAttachment: boolean | null;
  unread: boolean | null;
  flagged: boolean | null;
  /** YYYY-MM-DD, ausschließlich. */
  before: string | null;
  /** YYYY-MM-DD, einschließlich. */
  after: string | null;
}

/** Für die Hilfe unter dem Suchfeld. */
export const OPERATORS: { insert: string; label: string }[] = [
  { insert: "from:", label: "Absender" },
  { insert: "to:", label: "Empfänger" },
  { insert: "subject:", label: "Betreff" },
  { insert: "has:attachment", label: "mit Anhang" },
  { insert: "is:unread", label: "ungelesen" },
  { insert: "is:flagged", label: "markiert" },
  { insert: "after:", label: "ab Datum" },
  { insert: "before:", label: "vor Datum" },
];

function tokens(input: string): string[] {
  const out: string[] = [];
  let cur = "";
  let quoted = false;
  for (const c of input) {
    if (c === '"') quoted = !quoted;
    else if (/\s/.test(c) && !quoted) {
      if (cur) out.push(cur);
      cur = "";
    } else cur += c;
  }
  if (cur) out.push(cur);
  return out;
}

const pad = (n: number) => String(n).padStart(2, "0");

function valid(y: number, m: number, d: number): string | null {
  const dt = new Date(Date.UTC(y, m - 1, d));
  if (dt.getUTCFullYear() !== y || dt.getUTCMonth() !== m - 1 || dt.getUTCDate() !== d) return null;
  return `${y}-${pad(m)}-${pad(d)}`;
}

/** `2024-03-31`, `2024/03/31`, `31.03.2024` oder `31.3.24` → `YYYY-MM-DD`. */
export function parseDate(s: string): string | null {
  let m = /^(\d{4})[-/](\d{1,2})[-/](\d{1,2})$/.exec(s.trim());
  if (m) return valid(+m[1], +m[2], +m[3]);
  m = /^(\d{1,2})\.(\d{1,2})\.(\d{4}|\d{2})$/.exec(s.trim());
  if (!m) return null;
  let y = +m[3];
  if (m[3].length === 2) y += y < 69 ? 2000 : 1900;
  return valid(y, +m[2], +m[1]);
}

export function parseQuery(input: string): Query {
  const q: Query = { words: [], notWords: [], from: [], to: [], subject: [], hasAttachment: null, unread: null, flagged: null, before: null, after: null };
  for (const t of tokens(input)) {
    const i = t.indexOf(":");
    const key = i > 0 && i < t.length - 1 ? t.slice(0, i).toLowerCase() : "";
    const raw = key ? t.slice(i + 1) : t;
    const v = raw.toLowerCase();
    const word = () => q.words.push(t.toLowerCase());
    switch (key) {
      case "from": case "von": q.from.push(v); break;
      case "to": case "an": q.to.push(v); break;
      case "subject": case "betreff": q.subject.push(v); break;
      case "has": case "hat":
        if (["attachment", "attachments", "anhang", "anhänge"].includes(v)) q.hasAttachment = true;
        else word();
        break;
      case "is": case "ist":
        if (["unread", "ungelesen", "neu"].includes(v)) q.unread = true;
        else if (["read", "gelesen"].includes(v)) q.unread = false;
        else if (["flagged", "starred", "markiert", "gekennzeichnet"].includes(v)) q.flagged = true;
        else word();
        break;
      case "before": case "vor": case "bis": {
        const d = parseDate(raw);
        if (d) q.before = d; else word();
        break;
      }
      case "after": case "nach": case "ab": case "seit": {
        const d = parseDate(raw);
        if (d) q.after = d; else word();
        break;
      }
      default:
        if (t.startsWith("-") && t.length > 1) q.notWords.push(t.slice(1).toLowerCase());
        else word();
    }
  }
  return q;
}

/** Tag der Mail in lokaler Zeit, wie in der Liste angezeigt. */
function localDay(iso: string): string {
  const d = new Date(iso);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** Treffer der Volltextsuche, nach Datum. Mails, die die Liste schon kennt, kommen aus ihr: So wirken
 *  Änderungen (gelesen, markiert) sofort. */
export function withLoaded(hits: MessageSummary[], loaded: MessageSummary[], key: (m: MessageSummary) => string): MessageSummary[] {
  const known = new Map(loaded.map((m) => [key(m), m]));
  return hits.map((h) => known.get(key(h)) ?? h).sort((a, b) => b.date.localeCompare(a.date));
}

export function matches(q: Query, m: MessageSummary): boolean {
  const from = `${m.from.name ?? ""} ${m.from.email}`.toLowerCase();
  const to = (m.to ?? []).map((a) => `${a.name ?? ""} ${a.email}`).join(" ").toLowerCase();
  const subject = m.subject.toLowerCase();
  const all = `${subject} ${from} ${to} ${m.preview.toLowerCase()}`;
  const day = q.before || q.after ? localDay(m.date) : "";
  return q.words.every((w) => all.includes(w))
    && !q.notWords.some((w) => all.includes(w))
    && q.from.every((w) => from.includes(w))
    && q.to.every((w) => to.includes(w))
    && q.subject.every((w) => subject.includes(w))
    && (q.hasAttachment === null || m.has_attachments === q.hasAttachment)
    && (q.unread === null || m.seen !== q.unread)
    && (q.flagged === null || m.flagged === q.flagged)
    && (q.before === null || day < q.before)
    && (q.after === null || day >= q.after);
}

/** Hängt einen Operator an die Eingabe an (mit Leerzeichen davor, falls nötig). */
export function addOperator(input: string, op: string): string {
  const base = input.trimEnd();
  return `${base}${base ? " " : ""}${op}${op.endsWith(":") ? "" : " "}`;
}
