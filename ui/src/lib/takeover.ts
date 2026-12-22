// Übernahme aus einem anderen Briefkarsten in Worte fassen. Konten, Mails und Zugangsdaten übernimmt
// das Backend, die Einstellungen führt oldsettings.ts zusammen.
import type { TakeOverReport } from "./api";

export const takeOverSource = (r: TakeOverReport) => (r.test ? "der Testausgabe „Briefkarsten Neu“" : "dem anderen Briefkarsten");

const count = (n: number, one: string, many: string) => (n === 1 ? `ein${one}` : `${n} ${many}`);
const join = (list: string[]) => (list.length < 2 ? list.join("") : `${list.slice(0, -1).join(", ")} und ${list.at(-1)}`);

/** Meldung nach der Übernahme, `null` wenn nichts Neues dabei war. */
export function takeOverText(r: TakeOverReport): string | null {
  const parts: string[] = [];
  if (r.accounts.length) parts.push(count(r.accounts.length, " Konto", "Konten"));
  if (r.contacts) parts.push(count(r.contacts, "en Kontakt", "Kontakte"));
  if (r.events) parts.push(count(r.events, "en Termin", "Termine"));
  if (r.settings && Object.keys(r.ids).length) parts.push("deine Einstellungen");
  if (!parts.length) return null;
  let text = `Aus ${takeOverSource(r)} übernommen: ${join(parts)}. Dort hat sich nichts geändert.`;
  if (r.signed_out.length) text += ` Bitte neu anmelden: ${join(r.signed_out)}.`;
  if (r.outbox) text += r.outbox === 1 ? " Eine wartende Mail bleibt dort im Postausgang." : ` ${r.outbox} wartende Mails bleiben dort im Postausgang.`;
  return text;
}
