// Hilfen für den Kalender: Monatsraster, Umrechnung zwischen Formular und Termin.
import type { CalEvent } from "./types";

export const WEEKDAYS = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

const pad = (n: number) => String(n).padStart(2, "0");

/** „2026-12-04“ für ein lokales Datum. */
export const isoDate = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;

/** 42 Tage (6 Wochen, Montag zuerst), die den Monat von `month` abdecken. */
export function monthGrid(month: Date): Date[] {
  const first = new Date(month.getFullYear(), month.getMonth(), 1);
  const offset = (first.getDay() + 6) % 7;
  return Array.from({ length: 42 }, (_, i) => new Date(first.getFullYear(), first.getMonth(), 1 - offset + i));
}

/** Lokaler Tag, auf den ein Zeitpunkt (bzw. ganztägiges Datum) fällt. */
function dayOf(ev: CalEvent, t: number): string {
  const d = new Date(t * 1000);
  return ev.all_day ? `${d.getUTCFullYear()}-${pad(d.getUTCMonth() + 1)}-${pad(d.getUTCDate())}` : isoDate(d);
}

/** Alle Tage (ISO), die ein Termin berührt. */
export function eventDays(ev: CalEvent): string[] {
  const out: string[] = [];
  const first = dayOf(ev, ev.start);
  const last = dayOf(ev, Math.max(ev.start, ev.end - 1));
  const [y, m, d] = first.split("-").map(Number);
  for (let i = 0; i < 366; i++) {
    const day = isoDate(new Date(y, m - 1, d + i));
    out.push(day);
    if (day >= last) break;
  }
  return out;
}

/** Termine je Tag (ISO-Datum). */
export function byDay(events: CalEvent[]): Map<string, CalEvent[]> {
  const map = new Map<string, CalEvent[]>();
  for (const ev of events) {
    for (const day of eventDays(ev)) {
      const list = map.get(day) ?? [];
      list.push(ev);
      map.set(day, list);
    }
  }
  for (const list of map.values()) list.sort((a, b) => Number(b.all_day) - Number(a.all_day) || a.start - b.start);
  return map;
}

export const timeOf = (t: number) => {
  const d = new Date(t * 1000);
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

/** Kurze Angabe wie „Do., 4.12., 10:00–11:30“ oder „Sa., 1.8. (ganztägig)“. */
export function describe(ev: CalEvent): string {
  const opts: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "numeric" };
  if (ev.all_day) {
    const s = new Date(ev.start * 1000).toLocaleDateString("de-DE", { ...opts, timeZone: "UTC" });
    const days = Math.round((ev.end - ev.start) / 86400);
    if (days <= 1) return `${s} (ganztägig)`;
    const e = new Date((ev.end - 86400) * 1000).toLocaleDateString("de-DE", { ...opts, timeZone: "UTC" });
    return `${s} bis ${e}`;
  }
  const s = new Date(ev.start * 1000);
  const e = new Date(ev.end * 1000);
  const day = s.toLocaleDateString("de-DE", opts);
  return isoDate(s) === isoDate(e)
    ? `${day}, ${timeOf(ev.start)}–${timeOf(ev.end)}`
    : `${day}, ${timeOf(ev.start)} bis ${e.toLocaleDateString("de-DE", opts)}, ${timeOf(ev.end)}`;
}

/** Formularwerte eines Termins. */
export interface EventForm {
  id: number; uid: string; title: string; allDay: boolean;
  startDate: string; startTime: string; endDate: string; endTime: string;
  location: string; description: string; organizer: string;
}

export function toForm(ev: CalEvent): EventForm {
  const utcDate = (t: number) => new Date(t * 1000).toISOString().slice(0, 10);
  return {
    id: ev.id, uid: ev.uid, title: ev.title, allDay: ev.all_day,
    startDate: ev.all_day ? utcDate(ev.start) : isoDate(new Date(ev.start * 1000)),
    startTime: ev.all_day ? "09:00" : timeOf(ev.start),
    // Ganztägig: Ende im Formular einschließlich (letzter Tag).
    endDate: ev.all_day ? utcDate(ev.end - 86400) : isoDate(new Date(ev.end * 1000)),
    endTime: ev.all_day ? "10:00" : timeOf(ev.end),
    location: ev.location, description: ev.description, organizer: ev.organizer,
  };
}

export function fromForm(f: EventForm): CalEvent {
  const local = (date: string, time: string) => Math.floor(new Date(`${date}T${time || "00:00"}:00`).getTime() / 1000);
  const utc = (date: string) => Math.floor(Date.parse(`${date}T00:00:00Z`) / 1000);
  const start = f.allDay ? utc(f.startDate) : local(f.startDate, f.startTime);
  const end = f.allDay ? utc(f.endDate || f.startDate) + 86400 : local(f.endDate || f.startDate, f.endTime);
  return {
    id: f.id, uid: f.uid, title: f.title, start, end, all_day: f.allDay,
    location: f.location, description: f.description, organizer: f.organizer,
  };
}

/** Neuer Termin an einem Tag, 9–10 Uhr. */
export function newEvent(day: string): CalEvent {
  const start = Math.floor(new Date(`${day}T09:00:00`).getTime() / 1000);
  return { id: 0, uid: "", title: "", start, end: start + 3600, all_day: false, location: "", description: "", organizer: "" };
}
