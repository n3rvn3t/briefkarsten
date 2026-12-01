// Kategorien: farbige Markierungen, gespeichert als IMAP-Schlüsselwörter auf
// dem Server. Die ersten fünf entsprechen den Schlagwörtern von Thunderbird
// ($label1 … $label5), damit beide Programme dieselben Markierungen zeigen.
// Name und Farbe liegen lokal in den Einstellungen.

export interface Category {
  keyword: string;
  name: string;
  color: string;
}

export const DEFAULT_CATEGORIES: Category[] = [
  { keyword: "$label1", name: "Wichtig", color: "#d13438" },
  { keyword: "$label2", name: "Arbeit", color: "#ca5010" },
  { keyword: "$label3", name: "Persönlich", color: "#107c41" },
  { keyword: "$label4", name: "Zu erledigen", color: "#0f6cbd" },
  { keyword: "$label5", name: "Später", color: "#8764b8" },
];

export const CATEGORY_COLORS = ["#d13438", "#ca5010", "#c19c00", "#107c41", "#038387", "#0f6cbd", "#8764b8", "#c239b3", "#69797e"];

const UMLAUT: Record<string, string> = { ä: "ae", ö: "oe", ü: "ue", ß: "ss" };

/** Gültiges IMAP-Schlüsselwort aus einem Namen („Projekt Müller“ → „projekt_mueller“). */
export function keywordFor(name: string, taken: string[] = []): string {
  let base = name
    .toLowerCase()
    .replace(/[äöüß]/g, (c) => UMLAUT[c])
    .normalize("NFKD")
    .replace(/\s+/g, "_")
    .replace(/[^a-z0-9_.+-]/g, "")
    .slice(0, 40);
  if (!base) base = "kategorie";
  const used = new Set(taken.map((t) => t.toLowerCase()));
  let k = base;
  for (let i = 2; used.has(k); i++) k = `${base}_${i}`;
  return k;
}

/** Kategorien einer Mail in der Reihenfolge der Einstellungen. */
export function categoriesOf(keywords: string[] | undefined, cats: Category[]): Category[] {
  if (!keywords?.length) return [];
  const have = new Set(keywords.map((k) => k.toLowerCase()));
  return cats.filter((c) => have.has(c.keyword.toLowerCase()));
}

export function hasCategory(keywords: string[] | undefined, c: Category): boolean {
  return !!keywords?.some((k) => k.toLowerCase() === c.keyword.toLowerCase());
}

/** Gespeicherte Liste prüfen; Unbrauchbares fällt weg. */
export function cleanCategories(raw: unknown): Category[] {
  if (!Array.isArray(raw)) return DEFAULT_CATEGORIES.map((c) => ({ ...c }));
  const seen = new Set<string>();
  const out: Category[] = [];
  for (const c of raw) {
    if (!c || typeof c.keyword !== "string" || typeof c.name !== "string") continue;
    const k = c.keyword.toLowerCase();
    if (!/^[^\s(){%*"\\\]]+$/.test(c.keyword) || c.keyword.startsWith("\\") || seen.has(k)) continue;
    seen.add(k);
    out.push({ keyword: c.keyword, name: c.name, color: /^#[0-9a-f]{6}$/i.test(c.color) ? c.color : CATEGORY_COLORS[8] });
  }
  return out;
}
