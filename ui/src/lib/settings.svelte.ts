// Einstellungen der Oberfläche. Liegen im localStorage der WebView, im
// portablen Modus also ebenfalls in data\webview neben der EXE.

export type Theme = "system" | "light" | "dark";
export type ReadingPane = "right" | "bottom" | "off";

export const ACCENTS = [
  { id: "blue", name: "Blau", color: "#0f6cbd" },
  { id: "teal", name: "Petrol", color: "#037c84" },
  { id: "green", name: "Grün", color: "#107c41" },
  { id: "violet", name: "Violett", color: "#6b4fbb" },
  { id: "pink", name: "Beere", color: "#b4256e" },
  { id: "red", name: "Rot", color: "#c50f1f" },
  { id: "orange", name: "Orange", color: "#bc4b09" },
  { id: "graphite", name: "Graphit", color: "#4f5660" },
] as const;
export type Accent = (typeof ACCENTS)[number]["id"];

/** Knöpfe der Menüleiste; Reihenfolge hier = Standard. */
export const RIBBON_ITEMS = [
  { id: "new", label: "Neue E-Mail", group: 0 },
  { id: "reply", label: "Antworten", group: 1 },
  { id: "replyAll", label: "Allen antworten", group: 1 },
  { id: "forward", label: "Weiterleiten", group: 1 },
  { id: "delete", label: "Löschen", group: 2 },
  { id: "flag", label: "Kennzeichnen", group: 2 },
  { id: "unread", label: "Gelesen/Ungelesen", group: 2 },
  { id: "sync", label: "Senden/Empfangen", group: 3 },
] as const;
export type RibbonId = (typeof RIBBON_ITEMS)[number]["id"];
export const DEFAULT_RIBBON: RibbonId[] = RIBBON_ITEMS.map((i) => i.id);

export interface Settings {
  theme: Theme;
  accent: Accent;
  readingPane: ReadingPane;
  folderWidth: number;
  listWidth: number;
  listHeight: number;
  /** Stammordner je Konto-ID; "" = keiner, fehlt = automatisch. */
  rootFolder: Record<string, string>;
  /** Sichtbare Knöpfe der Menüleiste in dieser Reihenfolge. */
  ribbon: RibbonId[];
  /** Desktop-Benachrichtigung bei neuer Mail. */
  notifications: boolean;
}

export const DEFAULTS: Settings = {
  theme: "system",
  accent: "blue",
  readingPane: "right",
  folderWidth: 230,
  listWidth: 380,
  listHeight: 320,
  rootFolder: {},
  ribbon: DEFAULT_RIBBON,
  notifications: true,
};

const KEY = "briefkarsten.settings";

function load(): Settings {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    const known = new Set<string>(DEFAULT_RIBBON);
    const ribbon = Array.isArray(raw.ribbon) ? raw.ribbon.filter((x: string) => known.has(x)) : [...DEFAULT_RIBBON];
    return { ...DEFAULTS, ...raw, rootFolder: { ...(raw.rootFolder ?? {}) }, ribbon };
  } catch {
    return { ...DEFAULTS, rootFolder: {}, ribbon: [...DEFAULT_RIBBON] };
  }
}

export const settings = $state<Settings>(load());

export function save() {
  localStorage.setItem(KEY, JSON.stringify(settings));
}

/** Modus und Akzentfarbe auf das Dokument anwenden. */
export function applyAppearance(s: Settings = settings) {
  const root = document.documentElement;
  if (s.theme === "system") delete root.dataset.theme;
  else root.dataset.theme = s.theme;
  const accent = ACCENTS.find((a) => a.id === s.accent) ?? ACCENTS[0];
  root.style.setProperty("--accent-base", accent.color);
}

export const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));
