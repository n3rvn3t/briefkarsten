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
