// Wiedervorlage: Vorschläge für den Zeitpunkt, in lokaler Zeit.

export interface SnoozeOption { label: string; hint: string; at: Date }

const at = (base: Date, days: number, hour: number) => {
  const d = new Date(base);
  d.setDate(d.getDate() + days);
  d.setHours(hour, 0, 0, 0);
  return d;
};

const fmt = (d: Date, now: Date) => {
  const sameDay = d.toDateString() === now.toDateString();
  const time = d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
  if (sameDay) return time;
  const soon = d.getTime() - now.getTime() < 6.5 * 86400_000;
  return `${soon ? d.toLocaleDateString("de-DE", { weekday: "short" }) : d.toLocaleDateString("de-DE", { day: "numeric", month: "numeric" })}, ${time}`;
};

/** Vorschläge für „Später senden“: heute Abend, morgen früh, Montag früh. */
export function sendLaterOptions(now = new Date()): SnoozeOption[] {
  const out: SnoozeOption[] = [];
  if (now.getHours() < 17) out.push({ label: "Heute Abend", hint: "", at: at(now, 0, 18) });
  out.push({ label: "Morgen früh", hint: "", at: at(now, 1, 8) });
  const day = now.getDay();
  const toMonday = ((8 - day) % 7) || 7;
  if (toMonday > 1) out.push({ label: "Montag früh", hint: "", at: at(now, toMonday, 8) });
  return out.map((o) => ({ ...o, hint: fmt(o.at, now) }));
}

/** „Ohne Antwort erinnern“: Wiedervorlage, die eine Antwort vorzeitig beendet. */
export function replyReminderOptions(now = new Date()): SnoozeOption[] {
  return [
    { label: "Ohne Antwort erinnern", hint: "", at: at(now, 3, 8) },
    { label: "Ohne Antwort erinnern", hint: "", at: at(now, 7, 8) },
  ].map((o) => ({ ...o, hint: fmt(o.at, now) }));
}

export function snoozeOptions(now = new Date()): SnoozeOption[] {
  const out: SnoozeOption[] = [];
  const later = new Date(now.getTime() + 3 * 3600_000);
  later.setMinutes(0, 0, 0);
  if (later.getDate() === now.getDate() && later.getHours() <= 20) out.push({ label: "Später heute", hint: "", at: later });
  out.push({ label: "Morgen", hint: "", at: at(now, 1, 8) });
  const day = now.getDay(); // 0 = So
  if (day >= 1 && day <= 4) out.push({ label: "Am Wochenende", hint: "", at: at(now, 6 - day, 9) });
  const toMonday = ((8 - day) % 7) || 7;
  out.push({ label: "Nächste Woche", hint: "", at: at(now, toMonday, 8) });
  out.push({ label: "In einem Monat", hint: "", at: at(now, 30, 8) });
  return out.map((o) => ({ ...o, hint: fmt(o.at, now) }));
}
