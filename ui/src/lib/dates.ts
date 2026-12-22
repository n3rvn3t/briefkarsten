/** Datum für die Mailliste: heute nur die Uhrzeit, in diesem Jahr Wochentag und Tag.Monat,
 *  aus früheren Jahren Tag.Monat.Jahr, damit sich alte Mails unterscheiden lassen. */
export function listDate(d: Date, now: Date = new Date()): string {
  if (d.toDateString() === now.toDateString())
    return d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
  if (d.getFullYear() !== now.getFullYear())
    return d.toLocaleDateString("de-DE", { day: "2-digit", month: "2-digit", year: "numeric" });
  return d.toLocaleDateString("de-DE", { weekday: "short", day: "2-digit", month: "2-digit" });
}

/** Datum über der geöffneten Mail: Wochentag, Datum und Uhrzeit ohne Sekunden. */
export function mailDate(date: string | number | Date): string {
  return new Date(date).toLocaleString("de-DE", {
    weekday: "short", day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit",
  });
}

/** Getippte Uhrzeit als „HH:MM“: „9“, „930“, „9:30“, „9.30“ oder „9 Uhr“; sonst null. */
export function parseTime(s: string): string | null {
  const t = s.trim().replace(/\s*uhr$/i, "");
  const m = /^(\d{1,2})(?:[:.,h\s](\d{1,2}))?$/.exec(t) ?? /^(\d{1,2})(\d{2})$/.exec(t);
  if (!m) return null;
  const h = Number(m[1]), min = Number(m[2] ?? 0);
  return h < 24 && min < 60 ? `${String(h).padStart(2, "0")}:${String(min).padStart(2, "0")}` : null;
}

/** Geplanter Sendezeitpunkt: „Mi, 24.12., 08:00 Uhr“, in einem anderen Jahr mit Jahreszahl. */
export function sendTime(d: Date, now: Date = new Date()): string {
  const day = d.toDateString() === now.toDateString() ? "heute"
    : d.toLocaleDateString("de-DE", { weekday: "short", day: "2-digit", month: "2-digit", year: d.getFullYear() === now.getFullYear() ? undefined : "numeric" });
  return `${day}, ${d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" })} Uhr`;
}
