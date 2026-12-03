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

/** Kalenderansichten. */
export type CalMode = "day" | "workweek" | "week" | "month";

export const CAL_MODES: { id: CalMode; label: string }[] = [
  { id: "day", label: "Tag" },
  { id: "workweek", label: "Arbeitswoche" },
  { id: "week", label: "Woche" },
  { id: "month", label: "Monat" },
];

/** Montag der Woche von `d` (lokal, 0 Uhr). */
export function startOfWeek(d: Date): Date {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() - ((d.getDay() + 6) % 7));
}

/** Angezeigte Tage einer Ansicht rund um `anchor`. */
export function viewDays(mode: CalMode, anchor: Date): Date[] {
  if (mode === "month") return monthGrid(anchor);
  if (mode === "day") return [new Date(anchor.getFullYear(), anchor.getMonth(), anchor.getDate())];
  const mon = startOfWeek(anchor);
  return Array.from({ length: mode === "week" ? 7 : 5 }, (_, i) => new Date(mon.getFullYear(), mon.getMonth(), mon.getDate() + i));
}

/** Eine Ansicht vor (n = 1) oder zurück (n = -1) blättern. */
export function shiftAnchor(mode: CalMode, anchor: Date, n: number): Date {
  if (mode === "month") return new Date(anchor.getFullYear(), anchor.getMonth() + n, 1);
  const step = mode === "day" ? 1 : 7;
  return new Date(anchor.getFullYear(), anchor.getMonth(), anchor.getDate() + n * step);
}

/** ISO-Kalenderwoche. */
export function weekNumber(d: Date): number {
  const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
  t.setUTCDate(t.getUTCDate() + 3 - ((t.getUTCDay() + 6) % 7));
  const jan4 = new Date(Date.UTC(t.getUTCFullYear(), 0, 4));
  return 1 + Math.round(((t.getTime() - jan4.getTime()) / 86400000 - 3 + ((jan4.getUTCDay() + 6) % 7)) / 7);
}

/** Überschrift: „Dezember 2026“, „Dienstag, 1. Dezember 2026“, „30. Nov. – 6. Dez. 2026 (KW 49)“. */
export function viewTitle(mode: CalMode, anchor: Date): string {
  if (mode === "month") return anchor.toLocaleDateString("de-DE", { month: "long", year: "numeric" });
  if (mode === "day") return anchor.toLocaleDateString("de-DE", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
  const days = viewDays(mode, anchor);
  const a = days[0];
  const b = days[days.length - 1];
  const end = b.toLocaleDateString("de-DE", { day: "numeric", month: "short", year: "numeric" });
  const start = a.getMonth() === b.getMonth() ? `${a.getDate()}.` : a.toLocaleDateString("de-DE", { day: "numeric", month: "short", ...(a.getFullYear() !== b.getFullYear() ? { year: "numeric" } : {}) });
  return `${start} – ${end} (KW ${weekNumber(a)})`;
}

/** Ein Termin im Zeitraster eines Tages: Minuten ab 0 Uhr, Spalte bei Überschneidungen. */
export interface Placed {
  ev: CalEvent;
  top: number;
  height: number;
  col: number;
  cols: number;
}

/** Termine mit Uhrzeit für den Tag `day` (ISO) anordnen; sich überschneidende stehen nebeneinander. */
export function layoutDay(events: CalEvent[], day: string): Placed[] {
  const [y, m, d] = day.split("-").map(Number);
  const dayStart = new Date(y, m - 1, d).getTime() / 1000;
  const dayEnd = new Date(y, m - 1, d + 1).getTime() / 1000;
  const items = events
    .filter((ev) => !ev.all_day && ev.start < dayEnd && Math.max(ev.end, ev.start + 1) > dayStart)
    .map((ev) => {
      const s = Math.max(ev.start, dayStart);
      const e = Math.min(Math.max(ev.end, ev.start + 15 * 60), dayEnd);
      return { ev, top: (s - dayStart) / 60, height: Math.max(15, (e - s) / 60), col: 0, cols: 1 };
    })
    .sort((a, b) => a.top - b.top || b.height - a.height);
  // Gruppen sich überschneidender Termine; innerhalb jeder Gruppe die erste freie Spalte.
  let group: Placed[] = [];
  let groupEnd = -1;
  const colEnds: number[] = [];
  const close = () => {
    for (const p of group) p.cols = colEnds.length;
    group = [];
    colEnds.length = 0;
  };
  for (const p of items) {
    if (p.top >= groupEnd) close();
    let c = colEnds.findIndex((end) => end <= p.top);
    if (c < 0) { c = colEnds.length; colEnds.push(0); }
    colEnds[c] = p.top + p.height;
    p.col = c;
    group.push(p);
    groupEnd = Math.max(groupEnd, p.top + p.height);
  }
  close();
  return items;
}

/** Neuer Termin an einem Tag zur vollen Stunde `hour`. */
/** Pixel im Zeitraster auf Minuten seit Mitternacht, auf `step` Minuten gerundet (0–1440). */
export function snapMinutes(y: number, hourPx: number, step = 15): number {
  return Math.min(1440, Math.max(0, Math.round(((y / hourPx) * 60) / step) * step));
}

/** Neuer Termin für einen gezogenen Zeitraum (Reihenfolge egal), mindestens `step` Minuten. */
export function newEventRange(day: string, a: number, b: number, step = 15): CalEvent {
  const ev = newEvent(day);
  let from = Math.min(a, b), to = Math.max(a, b);
  if (to - from < step) to = from + step;
  if (to > 1440) { to = 1440; from = Math.min(from, to - step); }
  const midnight = Math.floor(new Date(`${day}T00:00:00`).getTime() / 1000);
  ev.start = midnight + from * 60;
  ev.end = midnight + to * 60;
  return ev;
}

export function newEventAt(day: string, hour: number): CalEvent {
  const ev = newEvent(day);
  ev.start = Math.floor(new Date(`${day}T${String(hour).padStart(2, "0")}:00:00`).getTime() / 1000);
  ev.end = ev.start + 3600;
  return ev;
}

/** Neuer ganztägiger Termin an einem Tag (ganztägige Daten liegen in UTC, Ende exklusiv). */
export function newAllDayEvent(day: string): CalEvent {
  const ev = newEvent(day);
  ev.start = Math.floor(Date.parse(`${day}T00:00:00Z`) / 1000);
  ev.end = ev.start + 86400;
  ev.all_day = true;
  return ev;
}

/**
 * Termin per Ziehen verschieben: auf `day` und, wenn angegeben, auf `minutes` seit Mitternacht.
 * Ohne Minuten bleibt die Uhrzeit. Die Dauer bleibt immer gleich.
 */
export function moveEvent(ev: CalEvent, day: string, minutes: number | null): CalEvent {
  const dur = ev.end - ev.start;
  if (ev.all_day) {
    const start = Math.floor(Date.parse(`${day}T00:00:00Z`) / 1000);
    return { ...ev, start, end: start + dur };
  }
  const old = new Date(ev.start * 1000);
  const m = Math.min(1425, Math.max(0, minutes ?? old.getHours() * 60 + old.getMinutes()));
  const [y, mo, d] = day.split("-").map(Number);
  const start = Math.floor(new Date(y, mo - 1, d, Math.floor(m / 60), m % 60).getTime() / 1000);
  return { ...ev, start, end: start + dur };
}
