// Einstellungen der Oberfläche aus einer anderen Ausgabe übernehmen. Ohne Import aus
// settings.svelte.ts (nur Typen), weil dessen Laden diese Funktionen schon braucht.
import type { Settings } from "./settings.svelte";

/** Einfache Werte und ihr Standard bis 0.3.6. Wer dort nichts geändert hat, bekommt
 *  den neuen Standard. Breiten und Schrift gehören zum jeweiligen Aufbau und bleiben. */
const OLD_DEFAULTS: Partial<Settings> = {
  theme: "system", style: "modern", accent: "blue", readingPane: "right", density: "normal",
  notifications: true, background: false, linkCheck: true, linkCheckOnline: false, mailWhite: false,
  conversations: false, signatureOnReply: true, avatars: "logos", recipientAvatars: true, undoSend: 10,
  animMail: true, animFolders: true, calView: "month", accountAccent: false, sortBy: "date", sortAsc: false,
  textScale: 100, mailZoom: 100, updates: "notify",
};
const MAPS = ["rootFolder", "signatures", "replySignature", "hiddenFolders", "closedFolders", "accountColors", "folderColors", "folderCounts"] as const;
const ACCOUNT_LISTS = ["localTagsNoticed", "collapsed", "moreOpen"] as const;
const LISTS = ["trustedImages", "phishTrusted", "mailLight"] as const;

const isObject = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object" && !Array.isArray(v);
const texts = (v: unknown) => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);

/** Führt die alten Einstellungen in die jetzigen ein. Was hier schon eingestellt ist, gilt weiter;
 *  `ids` ordnet die Konten-IDs zu (alt → neu), `null`: es sind dieselben Konten. Ungültiges räumt danach das Laden auf. */
export function mergeOldSettings(standard: Settings, now: Settings, raw: string, ids: Record<string, string> | null): Settings {
  const old: unknown = JSON.parse(raw);
  const out = JSON.parse(JSON.stringify(now)) as Settings;
  if (!isObject(old)) return out;
  const idOf = (id: string) => (ids ? ids[id] : id);
  const target = out as unknown as Record<string, unknown>;
  for (const [key, before] of Object.entries(OLD_DEFAULTS)) {
    const untouched = target[key] === standard[key as keyof Settings];
    if (untouched && key in old && old[key] !== before && typeof old[key] === typeof before) target[key] = old[key];
  }
  for (const key of MAPS) {
    const map = target[key] as Record<string, unknown>;
    const from = old[key];
    if (!isObject(from)) continue;
    for (const [id, value] of Object.entries(from)) {
      const to = idOf(id);
      if (to && !(to in map)) map[to] = value;
    }
  }
  for (const key of ACCOUNT_LISTS) {
    out[key] = [...new Set([...out[key], ...texts(old[key]).flatMap((id) => idOf(id) ?? [])])];
  }
  for (const key of LISTS) out[key] = [...new Set([...out[key], ...texts(old[key])])];
  if (Array.isArray(old.categories)) {
    const known = new Set(out.categories.map((c) => c.keyword.toLowerCase()));
    out.categories = [...out.categories, ...old.categories.filter((c) => typeof c?.keyword === "string" && !known.has(c.keyword.toLowerCase()))];
  }
  if (isObject(old.menus)) out.menus = { ...(old.menus as Settings["menus"]), ...out.menus };
  return out;
}

/** Einstellungen, wie 0.3.6 sie gespeichert hat? Seit 0.4 stehen die Spalten der Tabelle mit darin. */
export const fromOldDesign = (raw: Record<string, unknown>) => Object.keys(raw).length > 0 && !("columns" in raw);

/** Einstellungen der Testausgabe „Briefkarsten Neu“ beim ersten Start: Sie sind die neueren und
 *  gelten, für Konten, die es nur hier gibt, bleiben die jetzigen. */
export function adoptTestSettings(now: Settings, raw: string, ids: Record<string, string>): Settings {
  const test: unknown = JSON.parse(raw);
  const out = JSON.parse(JSON.stringify(now)) as Settings;
  if (!isObject(test)) return out;
  const target = out as unknown as Record<string, unknown>;
  for (const [key, value] of Object.entries(test)) {
    // Die Testausgabe hatte keine Update-Suche, ihr Wert ist nur der Standard.
    if (key === "updates") continue;
    if ([...MAPS, "folderOrder"].includes(key)) {
      if (!isObject(value)) continue;
      const mapped = Object.entries(value).flatMap(([id, v]) => (ids[id] ? [[ids[id], v] as const] : []));
      target[key] = { ...(target[key] as object), ...Object.fromEntries(mapped) };
    } else if ([...ACCOUNT_LISTS, "outboxShown"].includes(key)) {
      const known = new Set(Object.values(ids));
      target[key] = [...texts(target[key]).filter((id) => !known.has(id)), ...texts(value).flatMap((id) => ids[id] ?? [])];
    } else if ((LISTS as readonly string[]).includes(key)) {
      target[key] = [...new Set([...texts(target[key]), ...texts(value)])];
    } else target[key] = value;
  }
  return out;
}
