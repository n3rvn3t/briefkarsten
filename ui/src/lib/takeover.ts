// Übernahme aus dem bisherigen Briefkarsten: Einstellungen der Oberfläche zusammenführen und
// das Ergebnis in Worte fassen. Konten, Mails und Zugangsdaten übernimmt das Backend.
import type { TakeOverReport } from "./api";
import { DEFAULTS, type Settings } from "./settings.svelte";

/** Einfache Werte und ihr Standard im bisherigen Briefkarsten. Wer dort nichts geändert hat, bekommt
 *  den neuen Standard. Breiten, Schrift und Updates gehören zum jeweiligen Aufbau und bleiben. */
const OLD_DEFAULTS: Partial<Settings> = {
  theme: "system", style: "modern", accent: "blue", readingPane: "right", density: "normal",
  notifications: true, background: false, linkCheck: true, linkCheckOnline: false, mailWhite: false,
  conversations: false, signatureOnReply: true, avatars: "logos", recipientAvatars: true, undoSend: 10,
  animMail: true, animFolders: true, calView: "month", accountAccent: false, sortBy: "date", sortAsc: false,
  textScale: 100, mailZoom: 100,
};
const MAPS = ["rootFolder", "signatures", "replySignature", "hiddenFolders", "closedFolders", "accountColors", "folderColors", "folderCounts"] as const;
const ACCOUNT_LISTS = ["localTagsNoticed", "collapsed", "moreOpen"] as const;
const LISTS = ["trustedImages", "phishTrusted", "mailLight"] as const;

const isObject = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);
const texts = (v: unknown) => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);

/** Führt die alten Einstellungen in die jetzigen ein. Was hier schon eingestellt ist, gilt weiter;
 *  `ids` ordnet die Konten-IDs zu (alt → neu). Ungültiges räumt danach das Laden auf. */
export function mergeOldSettings(now: Settings, raw: string, ids: Record<string, string>): Settings {
  const old: unknown = JSON.parse(raw);
  const out = JSON.parse(JSON.stringify(now)) as Settings;
  if (!isObject(old)) return out;
  const target = out as unknown as Record<string, unknown>;
  for (const [key, standard] of Object.entries(OLD_DEFAULTS)) {
    const untouched = target[key] === DEFAULTS[key as keyof Settings];
    if (untouched && key in old && old[key] !== standard && typeof old[key] === typeof standard) target[key] = old[key];
  }
  for (const key of MAPS) {
    const map = target[key] as Record<string, unknown>;
    const from = old[key];
    if (!isObject(from)) continue;
    for (const [id, value] of Object.entries(from)) if (ids[id] && !(ids[id] in map)) map[ids[id]] = value;
  }
  for (const key of ACCOUNT_LISTS) {
    out[key] = [...new Set([...out[key], ...texts(old[key]).flatMap((id) => ids[id] ?? [])])];
  }
  for (const key of LISTS) out[key] = [...new Set([...out[key], ...texts(old[key])])];
  if (Array.isArray(old.categories)) {
    const known = new Set(out.categories.map((c) => c.keyword.toLowerCase()));
    out.categories = [...out.categories, ...old.categories.filter((c) => typeof c?.keyword === "string" && !known.has(c.keyword.toLowerCase()))];
  }
  if (isObject(old.menus)) out.menus = { ...(old.menus as Settings["menus"]), ...out.menus };
  return out;
}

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
  let text = `Aus dem bisherigen Briefkarsten übernommen: ${join(parts)}. Dort hat sich nichts geändert.`;
  if (r.signed_out.length) text += ` Bitte neu anmelden: ${join(r.signed_out)}.`;
  if (r.outbox) text += r.outbox === 1 ? " Eine wartende Mail bleibt im Postausgang des bisherigen Briefkarsten." : ` ${r.outbox} wartende Mails bleiben im Postausgang des bisherigen Briefkarsten.`;
  return text;
}
