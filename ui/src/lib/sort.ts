// Sortierung und Gruppierung der Mailliste.
import type { MessageSummary } from "./types";

export type SortBy = "date" | "from" | "subject" | "unread" | "flagged" | "attachments";

export const SORT_OPTIONS: { id: SortBy; label: string }[] = [
  { id: "date", label: "Datum" },
  { id: "from", label: "Von" },
  { id: "subject", label: "Betreff" },
  { id: "unread", label: "Ungelesen" },
  { id: "flagged", label: "Gekennzeichnet" },
  { id: "attachments", label: "Anhänge" },
];

/** Beschriftung der Richtung je Sortierung: [absteigend, aufsteigend]. */
export function directionLabels(by: SortBy): [string, string] {
  switch (by) {
    case "date": return ["Neueste oben", "Älteste oben"];
    case "from":
    case "subject": return ["Z bis A", "A bis Z"];
    case "unread": return ["Ungelesene oben", "Gelesene oben"];
    case "flagged": return ["Gekennzeichnete oben", "Andere oben"];
    case "attachments": return ["Mit Anhang oben", "Ohne Anhang oben"];
  }
}

/** Standardrichtung beim Wechsel der Sortierung. */
export const defaultAsc = (by: SortBy) => by === "from" || by === "subject";

const PREFIX = /^\s*((re|aw|wg|fw|fwd|antw|sv|vs)(\[\d+\])?\s*:\s*)+/i;

/** Betreff ohne „Re:“, „AW:“, „WG:“ … zum Sortieren. */
export function baseSubject(s: string): string {
  return s.replace(PREFIX, "").trim();
}

const senderName = (m: MessageSummary) => (m.from.name || m.from.email || "").trim();

const collator = new Intl.Collator("de", { sensitivity: "base", numeric: true });

function keyOf(m: MessageSummary, by: SortBy): string | boolean {
  switch (by) {
    case "date": return m.date;
    case "from": return senderName(m);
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
export function groupMessages(list: MessageSummary[], by: SortBy, dateLabel: (d: Date) => string): Group[] {
  const out: Group[] = [];
  for (const m of list) {
    const [key, label] = groupOf(m, by, dateLabel);
    if (out.at(-1)?.key !== key) out.push({ key, label, items: [] });
    out.at(-1)!.items.push(m);
  }
  return out;
}

function groupOf(m: MessageSummary, by: SortBy, dateLabel: (d: Date) => string): [string, string] {
  switch (by) {
    case "date": { const l = dateLabel(new Date(m.date)); return [l, l]; }
    case "from": { const n = senderName(m); return [n.toLocaleLowerCase("de"), n || "(ohne Absender)"]; }
    case "subject": {
      const ch = baseSubject(m.subject).charAt(0).toLocaleUpperCase("de");
      const l = !ch ? "(kein Betreff)" : /\p{L}/u.test(ch) ? ch : "#";
      return [l, l];
    }
    case "unread": return m.seen ? ["0", "Gelesen"] : ["1", "Ungelesen"];
    case "flagged": return m.flagged ? ["1", "Gekennzeichnet"] : ["0", "Nicht gekennzeichnet"];
    case "attachments": return m.has_attachments ? ["1", "Mit Anhang"] : ["0", "Ohne Anhang"];
  }
}
