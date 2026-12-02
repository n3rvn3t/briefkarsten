// Sortierung und Gruppierung der Mailliste.
import type { MessageSummary } from "./types";

export type SortBy = "date" | "from" | "to" | "subject" | "unread" | "flagged" | "attachments";

export const SORT_OPTIONS: { id: SortBy; label: string }[] = [
  { id: "date", label: "Datum" },
  { id: "from", label: "Von" },
  { id: "to", label: "An" },
  { id: "subject", label: "Betreff" },
  { id: "unread", label: "Ungelesen" },
  { id: "flagged", label: "Markiert" },
  { id: "attachments", label: "Anhänge" },
];

/** Beschriftung der Richtung je Sortierung: [absteigend, aufsteigend]. */
export function directionLabels(by: SortBy): [string, string] {
  switch (by) {
    case "date": return ["Neueste oben", "Älteste oben"];
    case "from":
    case "to":
    case "subject": return ["Z bis A", "A bis Z"];
    case "unread": return ["Ungelesene oben", "Gelesene oben"];
    case "flagged": return ["Markierte oben", "Andere oben"];
    case "attachments": return ["Mit Anhang oben", "Ohne Anhang oben"];
  }
}

/** Standardrichtung beim Wechsel der Sortierung. */
export const defaultAsc = (by: SortBy) => by === "from" || by === "to" || by === "subject";

const PREFIX = /^\s*((re|aw|wg|fw|fwd|antw|sv|vs)(\[\d+\])?\s*:\s*)+/i;

/** Betreff ohne „Re:“, „AW:“, „WG:“ … zum Sortieren. */
export function baseSubject(s: string): string {
  return s.replace(PREFIX, "").trim();
}

const senderName = (m: MessageSummary) => (m.from.name || m.from.email || "").trim();
const recipientName = (m: MessageSummary) => ((m.to?.[0]?.name || m.to?.[0]?.email) ?? "").trim();

const collator = new Intl.Collator("de", { sensitivity: "base", numeric: true });

function keyOf(m: MessageSummary, by: SortBy): string | boolean {
  switch (by) {
    case "date": return m.date;
    case "from": return senderName(m);
    case "to": return recipientName(m);
    case "subject": return baseSubject(m.subject);
    case "unread": return !m.seen;
    case "flagged": return m.flagged;
    case "attachments": return m.has_attachments;
  }
}

/** Sortiert eine Kopie; bei Gleichstand stehen neuere Mails oben. */
export function sortMessages(list: MessageSummary[], by: SortBy, asc: boolean): MessageSummary[] {
  const dir = asc ? 1 : -1;
  return [...list].sort((a, b) => {
    const ka = keyOf(a, by), kb = keyOf(b, by);
    let c: number;
    if (by === "date") c = (ka as string).localeCompare(kb as string);
    else if (typeof ka === "boolean") c = Number(ka) - Number(kb);
    else c = collator.compare(ka as string, kb as string);
    // Leere Texte immer ans Ende.
    if (typeof ka === "string" && by !== "date" && (ka === "") !== (kb === "")) return ka === "" ? 1 : -1;
    return c * dir || b.date.localeCompare(a.date);
  });
}

export interface Group { key: string; label: string; items: MessageSummary[] }

/** Fasst aufeinanderfolgende Mails mit gleicher Überschrift zusammen. */
export function groupMessages(list: MessageSummary[], by: SortBy, dateLabel: (d: Date) => string,
  /** Mail, nach der eingeordnet wird (Unterhaltungen: der Kopf). */
  anchor: (m: MessageSummary) => MessageSummary = (m) => m): Group[] {
  const out: Group[] = [];
  for (const m of list) {
    const [key, label] = groupOf(anchor(m), by, dateLabel);
    if (out.at(-1)?.key !== key) out.push({ key, label, items: [] });
    out.at(-1)!.items.push(m);
  }
  return out;
}

function groupOf(m: MessageSummary, by: SortBy, dateLabel: (d: Date) => string): [string, string] {
  switch (by) {
    case "date": { const l = dateLabel(new Date(m.date)); return [l, l]; }
    case "from": { const n = senderName(m); return [n.toLocaleLowerCase("de"), n || "(ohne Absender)"]; }
    case "to": { const n = recipientName(m); return [n.toLocaleLowerCase("de"), n || "(ohne Empfänger)"]; }
    case "subject": {
      const ch = baseSubject(m.subject).charAt(0).toLocaleUpperCase("de");
      const l = !ch ? "(kein Betreff)" : /\p{L}/u.test(ch) ? ch : "#";
      return [l, l];
    }
    case "unread": return m.seen ? ["0", "Gelesen"] : ["1", "Ungelesen"];
    case "flagged": return m.flagged ? ["1", "Markiert"] : ["0", "Nicht markiert"];
    case "attachments": return m.has_attachments ? ["1", "Mit Anhang"] : ["0", "Ohne Anhang"];
  }
}

/** Stellung einer Mail in der Unterhaltungsansicht. */
export interface ThreadInfo {
  /** Schlüssel der Unterhaltung. */
  thread: string;
  /** Anzahl Mails der Unterhaltung (nur am Kopf gesetzt, sonst 0). */
  count: number;
  /** Ungelesene der ganzen Unterhaltung (nur am Kopf). */
  unread: number;
  /** Mail unterhalb des Kopfes. */
  child: boolean;
  /** Erste Mail der Unterhaltung. */
  head: MessageSummary;
}

/** Wie Outlook: Mails mit gleichem Betreff (ohne Re:/AW:/WG:) im selben Ordner
 *  bilden eine Unterhaltung. Ohne Betreff bleibt jede Mail für sich. */
export function threadKey(m: MessageSummary): string {
  const s = baseSubject(m.subject).toLocaleLowerCase("de").replace(/\s+/g, " ");
  return s ? `${m.account_id}\u0000${m.folder}\u0000${s}` : `\u0001${m.account_id}\u0000${m.folder}\u0000${m.id}`;
}

/** Ordnet eine sortierte Liste zu Unterhaltungen: Kopf ist die erste Mail
 *  (in Sortierreihenfolge), die übrigen folgen direkt darunter, sofern aufgeklappt. */
export function threadMessages(sorted: MessageSummary[], expanded: Set<string>, key: (m: MessageSummary) => string) {
  const byThread = new Map<string, MessageSummary[]>();
  for (const m of sorted) {
    const t = threadKey(m);
    const list = byThread.get(t);
    if (list) list.push(m); else byThread.set(t, [m]);
  }
  const list: MessageSummary[] = [];
  const info = new Map<string, ThreadInfo>();
  for (const [t, items] of byThread) {
    const [head, ...rest] = items;
    list.push(head);
    info.set(key(head), { thread: t, count: items.length, unread: items.filter((m) => !m.seen).length, child: false, head });
    for (const m of rest) info.set(key(m), { thread: t, count: 0, unread: 0, child: true, head });
    if (expanded.has(t)) list.push(...rest);
  }
  return { list, info };
}

/** Schnellfilter über der Mailliste. */
export type QuickFilter = "all" | "unread" | "flagged";

export const QUICK_FILTERS: { id: QuickFilter; label: string }[] = [
  { id: "all", label: "Alle" },
  { id: "unread", label: "Ungelesen" },
  { id: "flagged", label: "Markiert" },
];

export function quickFilter(list: MessageSummary[], f: QuickFilter): MessageSummary[] {
  if (f === "unread") return list.filter((m) => !m.seen);
  if (f === "flagged") return list.filter((m) => m.flagged);
  return list;
}

/** Nur Mails, die mindestens eine der gewählten Kategorien (IMAP-Schlüsselwörter) tragen. Leere Auswahl: alle. */
export function categoryFilter(list: MessageSummary[], keywords: string[]): MessageSummary[] {
  if (!keywords.length) return list;
  const want = new Set(keywords.map((k) => k.toLowerCase()));
  return list.filter((m) => m.keywords?.some((k) => want.has(k.toLowerCase())));
}
