// Suchfeld mit Befehlen (Strg+F, Strg+K): Mailsuche, Befehle, Ordner und Ziele zum Verschieben, per Tastatur gefiltert.

export interface Command {
  id: string;
  label: string;
  group: string;
  /** Zusätzliche Suchwörter, die nicht angezeigt werden. */
  keywords?: string;
  shortcut?: string;
  disabled?: boolean;
  run: () => void;
}

/** Kleinbuchstaben, Umlaute vereinfacht: „Gelöschte“ findet man auch mit „geloschte“ oder „geloeschte“. */
export function fold(s: string): string {
  return s.toLowerCase()
    .replace(/ä/g, "a").replace(/ö/g, "o").replace(/ü/g, "u").replace(/ß/g, "ss")
    .replace(/ae/g, "a").replace(/oe/g, "o").replace(/ue/g, "u")
    .normalize("NFD").replace(/[̀-ͯ]/g, "");
}

/** Bewertet, wie gut der Befehl zur Eingabe passt; null, wenn ein Suchwort fehlt. */
export function score(c: Command, query: string): number | null {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (!words.length) return 0;
  const label = fold(c.label);
  const hay = `${label} ${fold(c.group)} ${fold(c.keywords ?? "")}`;
  let total = 0;
  for (const w of words) {
    const at = hay.indexOf(w);
    if (at < 0) return null;
    // Treffer im Namen zählen mehr, Wortanfänge noch mehr.
    const inLabel = label.indexOf(w);
    if (inLabel === 0) total += 30;
    else if (inLabel > 0) total += label[inLabel - 1] === " " ? 20 : 10;
    else total += 2;
  }
  return total;
}

/** Gleiche Kennung doppelt: nur der erste Eintrag zählt. Doppelte Kennungen ließen die
 *  Palette sonst gar nicht erst erscheinen (Svelte bricht die Liste mit Fehler ab). */
function usable(all: Command[]): Command[] {
  const seen = new Set<string>();
  return all.filter((c) => !c.disabled && !seen.has(c.id) && (seen.add(c.id), true));
}

export function filterCommands(all: Command[], query: string, limit = 60): Command[] {
  if (!query.trim()) return usable(all).slice(0, limit);
  return usable(all)
    .map((c, i) => ({ c, i, s: score(c, query) }))
    .filter((x) => x.s !== null)
    .sort((a, b) => b.s! - a.s! || a.i - b.i)
    .slice(0, limit)
    .map((x) => x.c);
}

/** Ein Eintrag in der Liste unter dem Suchfeld: Mails suchen oder einen Befehl ausführen. */
export type Entry =
  | { kind: "search"; server: boolean; label: string; hint: string }
  | { kind: "cmd"; cmd: Command };

/** Eingaben mit Suchoperatoren (from:, is:unread, -wort, "Satz") sind sicher eine Mailsuche. */
export function isMailQuery(query: string): boolean {
  return /(^|\s)(from|to|subject|has|is|after|before):/i.test(query) || /(^|\s)-\S/.test(query) || query.includes('"');
}

/** Liste unter dem Suchfeld. Mit Text stehen die beiden Mailsuchen oben (Eingabe nimmt die erste),
 *  darunter passende Befehle und Ordner. Ohne Text: alle Befehle. `where` ist der Name des
 *  aktuellen Ordners für die Serversuche, null ohne Ordner (dann nur „In allen Ordnern“). */
export function searchEntries(query: string, commands: Command[], where: string | null, limit = 60): Entry[] {
  const q = query.trim();
  if (!q) return filterCommands(commands, "", limit).map((cmd) => ({ kind: "cmd", cmd }));
  const out: Entry[] = [];
  if (where !== null) out.push({ kind: "search", server: true, label: `In „${where}“ suchen`, hint: "Eingabe" });
  out.push({ kind: "search", server: false, label: "In allen Ordnern suchen", hint: where !== null ? "Umschalt+Eingabe" : "Eingabe" });
  if (!isMailQuery(q)) for (const cmd of filterCommands(commands, q, limit)) out.push({ kind: "cmd", cmd });
  return out;
}
