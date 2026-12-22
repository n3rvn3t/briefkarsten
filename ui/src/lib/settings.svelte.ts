// Einstellungen der Oberfläche. Liegen im localStorage der WebView, im
// portablen Modus also ebenfalls in data\webview neben der EXE.

import type { SortBy } from "./sort";
import { isUpdateMode, type UpdateMode } from "./update.svelte";
import { cleanCategories, DEFAULT_CATEGORIES, type Category } from "./categories";
import type { MenuConf, MenuId } from "./menus";
import { cleanColumns, defaultColumns, type ColumnState, type ListMode } from "./columns";
import { fromOldDesign, mergeOldSettings } from "./oldsettings";
import { onColor, textColor } from "./accent";

export type Theme = "system" | "light" | "dark";
export type ReadingPane = "right" | "bottom" | "off";

export const ACCENTS = [
  { id: "indigo", name: "Indigo", color: "#4338a8" },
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
/** Vorgegebene Farbe (id) oder frei gewählte („#rrggbb“). */
export type AccentChoice = Accent | `#${string}`;
export const isHexColor = (c: unknown): c is `#${string}` => typeof c === "string" && /^#[0-9a-f]{6}$/i.test(c);
/** Farbwert einer Auswahl: eigene Farbe direkt, sonst aus der Palette. */
export function colorOf(c: string | undefined | null): string | null {
  if (!c) return null;
  if (isHexColor(c)) return c;
  return ACCENTS.find((a) => a.id === c)?.color ?? null;
}

/** Befehle für die ausgewählte Mail und das Postfach, wie sie im Suchfeld (Strg+F) stehen. */
export const ACTIONS = [
  { id: "new", label: "Neue Mail" },
  { id: "reply", label: "Antworten" },
  { id: "replyAll", label: "Allen antworten" },
  { id: "forward", label: "Weiterleiten" },
  { id: "delete", label: "Löschen" },
  { id: "archive", label: "Archivieren" },
  { id: "flag", label: "Markieren" },
  { id: "unread", label: "Gelesen/Ungelesen" },
  { id: "category", label: "Tag" },
  { id: "snooze", label: "Wiedervorlage" },
  { id: "print", label: "Drucken / PDF" },
  { id: "sync", label: "Jetzt abgleichen" },
] as const;
export type ActionId = (typeof ACTIONS)[number]["id"];

export type Style = "modern" | "classic";

/** Platz der Formatierungsleiste im Editor. */
export type FormatBar = "top" | "bottom" | "float";
export const FORMAT_BARS: readonly { id: FormatBar; label: string }[] = [
  { id: "top", label: "Oben" }, { id: "bottom", label: "Unten" }, { id: "float", label: "Schwebend" },
];

export interface Settings {
  theme: Theme;
  /** Modern: runde Tafeln mit Abstand auf getöntem Grund; klassisch: Flächen bis zum Rand mit Linien. */
  style: Style;
  accent: AccentChoice;
  readingPane: ReadingPane;
  /** Dichte der Mailliste: kompakt, normal oder luftig. */
  density: "compact" | "normal" | "wide";
  folderWidth: number;
  /** Ordnerleiste zur schmalen Symbolleiste eingeklappt. */
  foldersCollapsed: boolean;
  listWidth: number;
  listHeight: number;
  /** Stammordner je Konto-ID; "" = keiner, fehlt = automatisch. */
  rootFolder: Record<string, string>;
  /** Mailliste als Karten oder Tabelle; „auto“ richtet sich nach dem Platz. */
  listMode: ListMode;
  /** Spalten der Tabelle: Reihenfolge, sichtbar oder nicht, Breite (siehe columns.ts). */
  columns: ColumnState[];
  /** Tagesspalte rechts (Kontakt, Kalender, Termine) eingeblendet. */
  dayColumn: boolean;
  /** Desktop-Benachrichtigung bei neuer Mail. */
  notifications: boolean;
  /** Beim Schließen im Infobereich (Tray) weiterlaufen. */
  background: boolean;
  /** Links in Mails lokal einschätzen und vor auffälligen warnen. */
  linkCheck: boolean;
  /** Links zusätzlich online bei Google Safe Browsing prüfen (eigener API-Schlüssel nötig). */
  linkCheckOnline: boolean;
  /** Konten, bei denen der Hinweis „Tags nur lokal“ schon kam. */
  localTagsNoticed: string[];
  /** Im dunklen Modus HTML-Mails trotzdem hell (weißer Hintergrund) zeigen. Aus: Mails werden abgedunkelt. */
  mailWhite: boolean;
  /** Mails (siehe mailtheme.ts), die im dunklen Modus einzeln hell gezeigt werden. */
  mailLight: string[];
  /** Mails mit gleichem Betreff als Unterhaltung zusammenfassen (bei Sortierung nach Datum). */
  conversations: boolean;
  /** Mailliste bei Sortierung nach Datum in Tage gliedern (Heute, Gestern …). */
  groupByDay: boolean;
  /** Formatierungsleiste im Editor: über dem Text, darunter oder schwebend am markierten Text. */
  formatBar: FormatBar;
  /** Rechtschreibprüfung im Editor. */
  spellcheck: boolean;
  /** Eigene Wörter, die die Rechtschreibprüfung annimmt. */
  dictionary: string[];
  /** Eingeklappte Konten in der Ordnerleiste. */
  collapsed: string[];
  /** Signatur je Konto-ID als Klartext. */
  signatures: Record<string, string>;
  /** Früherer gemeinsamer Schalter; gilt für Konten ohne eigenen Wert in `replySignature`. */
  signatureOnReply: boolean;
  /** Je Konto-ID: Signatur auch beim Antworten und Weiterleiten einfügen. */
  replySignature: Record<string, boolean>;
  /** Absender (Adresse) oder Domains („@firma.de“), deren externe Bilder immer geladen werden. */
  trustedImages: string[];
  /** Absender (Adressen, klein), bei denen kein Phishing-Hinweis mehr erscheint. */
  phishTrusted: string[];
  /** Avatare: Logo (Favicon) der Absender-Domain oder immer Initialen. */
  avatars: "logos" | "initials";
  /** Avatare auch in den Vorschlägen des Empfängerfelds (Verlauf, Kontakte) zeigen. */
  recipientAvatars: boolean;
  /** „Senden rückgängig“: so viele Sekunden wartet eine Mail nach „Senden“ (0 = sofort). */
  undoSend: number;
  /** Animationen beim Öffnen und Schreiben von Mails. */
  animMail: boolean;
  /** Animationen beim Ordnerwechsel (Liste und rutschende Markierung in der Ordnerleiste). */
  animFolders: boolean;
  /** Ausgeblendete Ordner je Konto; sie stehen unter „Mehr“. */
  hiddenFolders: Record<string, string[]>;
  /** Eigene Reihenfolge der Ordner je Konto (Pfade); leer = Standard. Siehe orderFolders. */
  folderOrder: Record<string, string[]>;
  /** Konten, bei denen der Postausgang dauerhaft bei den anderen Ordnern steht statt unter „Mehr“. */
  outboxShown: string[];
  /** Fensterleiste: eigene in der Farbe der App oder die des Betriebssystems. */
  titlebar: "own" | "system";
  /** Eingeklappte Ordner (Unterordner ausgeblendet) je Konto. */
  closedFolders: Record<string, string[]>;
  /** Konten, deren „Mehr“ aufgeklappt ist. */
  moreOpen: string[];
  /** Farbe einzelner Ordner je Konto (Symbol in der Ordnerliste). */
  folderColors: Record<string, Record<string, Accent>>;
  /** Zähler je Ordner und Konto: ungelesene oder alle Elemente (fehlt er, gilt der Standard, siehe folderCountMode). */
  folderCounts: Record<string, Record<string, FolderCount>>;
  /** Farbe je Konto (Kennzeichnung in der Ordnerliste). */
  accountColors: Record<string, AccentChoice>;
  /** Akzentfarbe wechselt mit dem angezeigten Konto, sofern es eine Farbe hat. */
  accountAccent: boolean;
  /** Zuletzt gewählte Kalenderansicht. */
  calView: "day" | "workweek" | "week" | "month";
  /** Schrift der Oberfläche: Figtree oder Inter (beide mitgeliefert) oder die Systemschrift. */
  font: "figtree" | "inter" | "system";
  /** Sortierung der Mailliste. */
  sortBy: SortBy;
  sortAsc: boolean;
  /** Tags (Name und Farbe je IMAP-Schlüsselwort). */
  categories: Category[];
  /** Updates: aus, nur Hinweis oder automatisch installieren. */
  updates: UpdateMode;
  /** Textgröße der ganzen Oberfläche in Prozent (100 = Standard). */
  textScale: number;
  /** Vergrößerung des Mailtexts in der Leseansicht in Prozent. */
  mailZoom: number;
  /** Anpassungen der übrigen Menüs (fehlt ein Menü, gilt sein Standard). */
  menus: Partial<Record<MenuId, MenuConf>>;
}

export const TEXT_SCALES = [80, 90, 100, 110, 120, 130, 150] as const;
export const MAIL_ZOOM = { min: 50, max: 200, step: 10 } as const;
/** Prozentwert auf einen erlaubten Bereich bringen; Unsinn wird zu 100. */
export function clampPercent(v: unknown, min: number, max: number): number {
  const n = typeof v === "number" && Number.isFinite(v) ? Math.round(v) : 100;
  return Math.min(max, Math.max(min, n));
}

export const DEFAULTS: Settings = {
  theme: "system",
  style: "modern",
  accent: "indigo",
  readingPane: "right",
  density: "normal",
  folderWidth: 220,
  foldersCollapsed: false,
  listWidth: 372,
  listHeight: 320,
  rootFolder: {},
  listMode: "auto",
  columns: defaultColumns(),
  dayColumn: false,
  notifications: true,
  background: false,
  linkCheck: true,
  linkCheckOnline: false,
  localTagsNoticed: [],
  mailWhite: false,
  mailLight: [],
  conversations: false,
  groupByDay: true,
  formatBar: "bottom",
  spellcheck: true,
  dictionary: [],
  trustedImages: [],
  phishTrusted: [],
  collapsed: [],
  signatures: {},
  signatureOnReply: true,
  replySignature: {},
  avatars: "logos",
  recipientAvatars: true,
  undoSend: 10,
  animMail: true,
  animFolders: true,
  calView: "month",
  font: "figtree",
  hiddenFolders: {},
  folderOrder: {},
  outboxShown: [],
  titlebar: "own",
  closedFolders: {},
  moreOpen: [],
  accountColors: {},
  folderColors: {},
  folderCounts: {},
  accountAccent: false,
  sortBy: "date",
  sortAsc: false,
  categories: DEFAULT_CATEGORIES,
  updates: "notify",
  textScale: 100,
  mailZoom: 100,
  menus: {},
};

const SORT_IDS = ["date", "from", "to", "subject", "unread", "flagged", "attachments"];

const KEY = "briefkarsten.settings";

/** Früher ein gemeinsamer Schalter „animations“: war er aus, bleiben beide neuen aus. */
export function migrateAnimations(raw: Record<string, unknown>) {
  if (raw.animations === false) {
    raw.animMail ??= false;
    raw.animFolders ??= false;
  }
  delete raw.animations;
  return raw;
}

/** Wählbare Wartezeiten für „Senden rückgängig“ in Sekunden. */
export const UNDO_SEND = [0, 5, 10, 20, 30];

function load(): Settings {
  try {
    let raw = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    // Erster Start nach 0.3.6: Selbst Eingestelltes behalten, sonst gilt der neue Standard.
    if (fromOldDesign(raw)) raw = mergeOldSettings(DEFAULTS, DEFAULTS, JSON.stringify(migrateAnimations(raw)), null);
    const trustedImages = Array.isArray(raw.trustedImages) ? raw.trustedImages.filter((x: unknown) => typeof x === "string") : [];
    const phishTrusted = Array.isArray(raw.phishTrusted) ? raw.phishTrusted.filter((x: unknown) => typeof x === "string") : [];
    const mailLight = Array.isArray(raw.mailLight) ? raw.mailLight.filter((x: unknown) => typeof x === "string") : [];
    migrateAnimations(raw);
    if (!SORT_IDS.includes(raw.sortBy)) { delete raw.sortBy; delete raw.sortAsc; }
    if (!isUpdateMode(raw.updates)) delete raw.updates;
    if (!isHexColor(raw.accent) && !ACCENTS.some((a) => a.id === raw.accent)) delete raw.accent;
    raw.textScale = clampPercent(raw.textScale, 50, 200);
    raw.mailZoom = clampPercent(raw.mailZoom, MAIL_ZOOM.min, MAIL_ZOOM.max);
    if (!["auto", "cards", "table"].includes(raw.listMode)) delete raw.listMode;
    if (!FORMAT_BARS.some((b) => b.id === raw.formatBar)) delete raw.formatBar;
    if (!["figtree", "inter", "system"].includes(raw.font)) delete raw.font;
    if (!UNDO_SEND.includes(raw.undoSend)) delete raw.undoSend;
    if (!raw.menus || typeof raw.menus !== "object" || Array.isArray(raw.menus)) raw.menus = {};
    return { ...DEFAULTS, ...raw, rootFolder: { ...(raw.rootFolder ?? {}) }, signatures: { ...(raw.signatures ?? {}) }, replySignature: { ...(raw.replySignature ?? {}) },
      hiddenFolders: { ...(raw.hiddenFolders ?? {}) }, folderOrder: { ...(raw.folderOrder ?? {}) }, outboxShown: Array.isArray(raw.outboxShown) ? raw.outboxShown : [], titlebar: raw.titlebar === "system" ? "system" : "own", closedFolders: { ...(raw.closedFolders ?? {}) }, accountColors: { ...(raw.accountColors ?? {}) }, folderColors: { ...(raw.folderColors ?? {}) }, folderCounts: cleanFolderCounts(raw.folderCounts), moreOpen: Array.isArray(raw.moreOpen) ? raw.moreOpen : [], dictionary: Array.isArray(raw.dictionary) ? raw.dictionary.filter((x: unknown) => typeof x === "string") : [], columns: cleanColumns(raw.columns), trustedImages, phishTrusted, mailLight, categories: cleanCategories(raw.categories) };
  } catch {
    return { ...DEFAULTS, menus: {}, rootFolder: {}, signatures: {}, replySignature: {}, hiddenFolders: {}, folderOrder: {}, outboxShown: [], closedFolders: {}, accountColors: {}, folderColors: {}, folderCounts: {}, moreOpen: [], dictionary: [], columns: defaultColumns(), trustedImages: [], categories: cleanCategories(undefined) };
  }
}

export const settings = $state<Settings>(load());

export function save() {
  localStorage.setItem(KEY, JSON.stringify(settings));
}

/** Ersetzt alle Einstellungen, geprüft wie beim Start. */
export function replaceSettings(next: Settings) {
  localStorage.setItem(KEY, JSON.stringify(next));
  Object.assign(settings, load());
  applyAppearance();
}

const darkQuery = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
darkQuery?.addEventListener("change", () => { if (settings.theme === "system") applyAppearance(); });

/** Modus und Akzentfarbe auf das Dokument anwenden. */
export function applyAppearance(s: Settings = settings) {
  const root = document.documentElement;
  // „Wie System“ gleich auflösen: So braucht das CSS jede Farbe nur einmal je Modus.
  root.dataset.theme = s.theme === "system" ? (darkQuery?.matches ? "dark" : "light") : s.theme;
  root.dataset.style = s.style === "classic" ? "classic" : "modern";
  root.dataset.titlebar = s.titlebar === "system" ? "system" : "own";
  root.dataset.font = s.font;
  root.dataset.density = s.density === "compact" || s.density === "wide" ? s.density : "normal";
  root.dataset.motionMail = s.animMail === false ? "off" : "on";
  root.dataset.motionFolders = s.animFolders === false ? "off" : "on";
  const accent = accentColor(s, activeAccount);
  root.style.setProperty("--accent-base", accent);
  root.style.setProperty("--accent-on", onColor(accent));
  root.style.setProperty("--accent-text", textColor(accent));
  applyTextScale(s.textScale);
}

let appliedScale = 100;
/** Textgröße: im Programm über den Zoom des Webviews (skaliert alles sauber), im Browser per CSS. */
function applyTextScale(percent: number) {
  const p = clampPercent(percent, 50, 200);
  if (p === appliedScale) return;
  appliedScale = p;
  if ("__TAURI_INTERNALS__" in window) {
    import("@tauri-apps/api/webview").then(({ getCurrentWebview }) => getCurrentWebview().setZoom(p / 100)).catch(() => {});
  } else {
    document.documentElement.style.zoom = p === 100 ? "" : String(p / 100);
  }
}

let activeAccount: string | null = null;

/** Signatur beim Antworten für dieses Konto? Ohne eigenen Wert gilt der frühere gemeinsame Schalter. */
export function signsReplies(s: Settings, account: string): boolean {
  return s.replySignature?.[account] ?? s.signatureOnReply;
}

/** Akzentfarbe: die des Kontos, wenn „Akzentfarbe je Konto“ an ist und es eine hat, sonst die allgemeine. */
export function accentColor(s: Settings, account: string | null): string {
  const own = s.accountAccent && account ? s.accountColors?.[account] : undefined;
  return colorOf(own) ?? colorOf(s.accent) ?? ACCENTS[0].color;
}

/** Angezeigtes Konto melden; bei „Akzentfarbe je Konto“ wechselt damit die Farbe. */
export function setActiveAccount(id: string | null) {
  activeAccount = id;
  applyAppearance();
}

/** Farbe eines Kontos (für die Kennzeichnung), sonst `null`. */
export function accountColor(id: string): string | null {
  return colorOf(settings.accountColors?.[id]);
}

/** Kontofarbe zum Unterscheiden mehrerer Konten: die gewählte, sonst eine feste aus der
 *  Palette nach Position (ohne die allgemeine Akzentfarbe, damit sie sich abhebt). */
export function accountTint(id: string, index: number): string {
  const own = accountColor(id);
  if (own) return own;
  // Reihenfolge so, dass benachbarte Konten deutlich verschiedene Töne bekommen.
  const order: Accent[] = ["blue", "orange", "violet", "teal", "pink", "green", "red"];
  const pool = order.filter((id) => id !== settings.accent);
  return ACCENTS.find((a) => a.id === pool[index % pool.length])!.color;
}

export function folderColor(account: string, path: string): string | null {
  return colorOf(settings.folderColors?.[account]?.[path]);
}

export function setFolderColor(account: string, path: string, color: Accent | null) {
  const map = { ...(settings.folderColors[account] ?? {}) };
  if (color) map[path] = color;
  else delete map[path];
  settings.folderColors[account] = map;
  save();
}

/** Ordner umbenannt oder verschoben: Farbe, Ausblenden und Einklappen wandern mit (auch für Unterordner). */
export function moveFolderSettings(account: string, from: string, to: string, delimiter: string | null | undefined) {
  const moved = (p: string) => (p === from ? to : delimiter && p.startsWith(from + delimiter) ? to + p.slice(from.length) : p);
  const colors = settings.folderColors[account];
  if (colors) settings.folderColors[account] = Object.fromEntries(Object.entries(colors).map(([p, c]) => [moved(p), c]));
  const counts = settings.folderCounts?.[account];
  if (counts) settings.folderCounts[account] = Object.fromEntries(Object.entries(counts).map(([p, c]) => [moved(p), c]));
  if (settings.hiddenFolders[account]) settings.hiddenFolders[account] = settings.hiddenFolders[account].map(moved);
  if (settings.folderOrder[account]) settings.folderOrder[account] = settings.folderOrder[account].map(moved);
  if (settings.closedFolders?.[account]) settings.closedFolders[account] = settings.closedFolders[account].map(moved);
  save();
}

/** Was der Zähler eines Ordners zeigt: „unread“ (ungelesene) oder „total“ (alle, in eckigen Klammern wie in Outlook). */
export type FolderCount = "unread" | "total";

/** Standard wie in Outlook: Entwürfe zeigen alle Elemente, alle anderen Ordner die ungelesenen. */
export const defaultFolderCount = (role: string): FolderCount => (role === "drafts" ? "total" : "unread");

export function folderCountMode(account: string, path: string, role: string): FolderCount {
  return settings.folderCounts?.[account]?.[path] ?? defaultFolderCount(role);
}

/** Zähler umstellen; entspricht die Wahl dem Standard des Ordners, wird der Eintrag entfernt. */
export function setFolderCountMode(account: string, path: string, role: string, mode: FolderCount) {
  const map = { ...(settings.folderCounts[account] ?? {}) };
  if (mode === defaultFolderCount(role)) delete map[path];
  else map[path] = mode;
  settings.folderCounts[account] = map;
  save();
}

function cleanFolderCounts(raw: unknown): Record<string, Record<string, FolderCount>> {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return {};
  const out: Record<string, Record<string, FolderCount>> = {};
  for (const [acc, map] of Object.entries(raw as Record<string, unknown>)) {
    if (!map || typeof map !== "object" || Array.isArray(map)) continue;
    out[acc] = Object.fromEntries(Object.entries(map as Record<string, unknown>).filter(([, v]) => v === "unread" || v === "total")) as Record<string, FolderCount>;
  }
  return out;
}

/** Beim ersten Laden eines Kontos stehen selten gebrauchte Ordner unter „Mehr“. Danach
 *  entscheidet der Nutzer (Rechtsklick auf den Ordner). */
export function initHiddenFolders(account: string, paths: string[]) {
  if (settings.hiddenFolders[account]) return;
  settings.hiddenFolders[account] = paths;
  save();
}

/** Ist der Ordner (oder einer seiner Elternordner) ausgeblendet? */
export function folderHidden(account: string, path: string, delimiter: string | null | undefined): boolean {
  const list = settings.hiddenFolders?.[account];
  if (!list?.length) return false;
  return list.some((h) => h === path || (!!delimiter && path.startsWith(h + delimiter)));
}

export function setFolderHidden(account: string, path: string, hidden: boolean) {
  const list = (settings.hiddenFolders[account] ?? []).filter((p) => p !== path);
  if (hidden) list.push(path);
  settings.hiddenFolders[account] = list;
  save();
}

/** Der Postausgang gehört keinem Server; ob er unter „Mehr“ steht, merkt sich eine eigene Liste. */
export function setOutboxHidden(account: string, hidden: boolean) {
  settings.outboxShown = settings.outboxShown.filter((a) => a !== account);
  if (!hidden) settings.outboxShown.push(account);
  save();
}

/** Reihenfolge der Ordner eines Kontos merken; `null` stellt den Standard wieder her. */
export function setFolderOrder(account: string, order: string[] | null) {
  if (order) settings.folderOrder[account] = order;
  else delete settings.folderOrder[account];
  save();
}

export const clamp = (v: number, min: number, max: number) => Math.min(max, Math.max(min, v));

/** Externe Bilder dieses Absenders immer laden? */
export function imagesTrusted(email: string): boolean {
  const e = email.trim().toLowerCase();
  const domain = e.slice(e.lastIndexOf("@"));
  return settings.trustedImages.some((t) => t === e || (t.startsWith("@") && t === domain));
}

/** Absender oder Domain („@firma.de“) zur Liste hinzufügen. */
export function trustImages(entry: string) {
  const e = entry.trim().toLowerCase();
  if (e && !settings.trustedImages.includes(e)) {
    settings.trustedImages = [...settings.trustedImages, e].sort();
    save();
  }
}
