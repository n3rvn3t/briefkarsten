// Spalten der Tabellenansicht: welche es gibt, in welcher Reihenfolge sie stehen, welche
// sichtbar und wie breit sie sind. Gespeichert wird immer die ganze Liste, auch mit den
// ausgeblendeten Spalten, damit eine wieder eingeschaltete Spalte an ihren alten Platz kommt.
import type { SortBy } from "./sort";

export type ColumnId = "unread" | "from" | "subject" | "preview" | "tags" | "flag" | "importance" | "attachment" | "account" | "folder" | "date";

export interface ColumnDef {
  id: ColumnId;
  label: string;
  /** Hinweis in der Spaltenauswahl. */
  hint?: string;
  /** Standardbreite in Pixeln; bei dehnbaren Spalten das Verhältnis untereinander. */
  width: number;
  min: number;
  /** Teilt sich den übrigen Platz mit den anderen dehnbaren Spalten. */
  flex?: boolean;
  /** Der Spaltenkopf zeigt nur ein Symbol. */
  icon?: boolean;
  /** Klick auf den Spaltenkopf sortiert danach. */
  sort?: SortBy;
}

export interface ColumnState { id: ColumnId; on: boolean; w: number }

/** Reihenfolge hier = Standard. */
export const COLUMNS: readonly ColumnDef[] = [
  { id: "unread", label: "Ungelesen", width: 34, min: 30, icon: true, sort: "unread" },
  { id: "from", label: "Von", width: 170, min: 90, sort: "from" },
  { id: "subject", label: "Betreff", width: 300, min: 120, flex: true, sort: "subject" },
  { id: "preview", label: "Textauszug", width: 340, min: 100, flex: true },
  { id: "tags", label: "Tags", width: 110, min: 50 },
  { id: "flag", label: "Markierung", width: 36, min: 32, icon: true, sort: "flagged" },
  { id: "importance", label: "Wichtigkeit", width: 36, min: 32, icon: true },
  { id: "attachment", label: "Anhang", width: 36, min: 32, icon: true, sort: "attachments" },
  { id: "account", label: "Konto", hint: "Nur in „Alle Posteingänge“ und in Suchergebnissen", width: 120, min: 60 },
  { id: "folder", label: "Ordner", hint: "Nur in Suchergebnissen", width: 120, min: 60 },
  { id: "date", label: "Datum", width: 104, min: 64, sort: "date" },
];

export const columnDef = (id: ColumnId): ColumnDef => COLUMNS.find((c) => c.id === id)!;

export const defaultColumns = (): ColumnState[] => COLUMNS.map((c) => ({ id: c.id, on: true, w: c.width }));

const MAX_WIDTH = 4000;

/** Gespeicherte Spalten bereinigen: Unbekanntes und Doppeltes weg, neue Spalten an ihren
 *  Standardplatz, unbrauchbare Breiten auf den Standard. */
export function cleanColumns(raw: unknown): ColumnState[] {
  if (!Array.isArray(raw)) return defaultColumns();
  const out: ColumnState[] = [];
  for (const x of raw) {
    const def = COLUMNS.find((c) => c.id === x?.id);
    if (!def || out.some((c) => c.id === def.id)) continue;
    const w = typeof x.w === "number" && Number.isFinite(x.w) ? Math.min(MAX_WIDTH, Math.max(def.min, Math.round(x.w))) : def.width;
    out.push({ id: def.id, on: x.on !== false, w });
  }
  COLUMNS.forEach((def, i) => {
    if (out.some((c) => c.id === def.id)) return;
    const prev = COLUMNS.slice(0, i).reverse().find((p) => out.some((c) => c.id === p.id));
    out.splice(prev ? out.findIndex((c) => c.id === prev.id) + 1 : 0, 0, { id: def.id, on: true, w: def.width });
  });
  return out.some((c) => c.on) ? out : defaultColumns();
}

/** Spalte ein- oder ausschalten. Die letzte sichtbare Spalte bleibt immer stehen. */
export function toggleColumn(list: ColumnState[], id: ColumnId): ColumnState[] {
  const next = list.map((c) => (c.id === id ? { ...c, on: !c.on } : c));
  return next.some((c) => c.on) ? next : list;
}

/** Spalte vor `before` einordnen (`null` = ganz nach hinten). */
export function moveColumn(list: ColumnState[], id: ColumnId, before: ColumnId | null): ColumnState[] {
  const col = list.find((c) => c.id === id);
  if (!col || id === before) return list;
  const rest = list.filter((c) => c.id !== id);
  const at = before === null ? rest.length : rest.findIndex((c) => c.id === before);
  if (at < 0) return list;
  rest.splice(at, 0, col);
  return rest;
}

/** Spalte in der sichtbaren Reihenfolge um einen Platz nach links oder rechts schieben. */
export function stepColumn(list: ColumnState[], visible: ColumnState[], id: ColumnId, dir: -1 | 1): ColumnState[] {
  const i = visible.findIndex((c) => c.id === id);
  const to = i + dir;
  if (i < 0 || to < 0 || to >= visible.length) return list;
  if (dir < 0) return moveColumn(list, id, visible[to].id);
  // Direkt hinter den rechten Nachbarn, auch wenn dazwischen ausgeblendete Spalten liegen.
  const rest = list.filter((c) => c.id !== id);
  const next = rest[rest.findIndex((c) => c.id === visible[to].id) + 1];
  return moveColumn(list, id, next?.id ?? null);
}

/** Spalten, die in der aktuellen Liste etwas aussagen: Konto und Ordner sind sonst in jeder Zeile gleich. */
export function visibleColumns(list: ColumnState[], ctx: { unified: boolean; results: boolean; accounts: number }): ColumnState[] {
  return list.filter((c) => c.on
    && (c.id !== "account" || (ctx.accounts > 1 && (ctx.unified || ctx.results)))
    && (c.id !== "folder" || ctx.results));
}

/** Grenze zwischen zwei Nachbarspalten um `dx` Pixel verschieben. `px` sind die gerade
 *  angezeigten Breiten aller sichtbaren Spalten; damit folgt die Grenze genau dem Zeiger. */
export function resizeColumns(list: ColumnState[], px: Partial<Record<ColumnId, number>>, left: ColumnId, right: ColumnId, dx: number): ColumnState[] {
  const l = px[left], r = px[right];
  if (l === undefined || r === undefined) return list;
  // Ist eine Spalte schon schmaler als ihr Minimum, darf sie dadurch nicht springen.
  const min = Math.min(0, columnDef(left).min - l), max = Math.max(0, r - columnDef(right).min);
  const d = Math.round(Math.min(max, Math.max(min, dx)));
  return list.map((c) => {
    if (c.id === left) return { ...c, w: Math.round(l) + d };
    if (c.id === right) return { ...c, w: Math.round(r) - d };
    // Dehnbare Spalten mit ihrer echten Breite festhalten, sonst verschieben sich ihre Anteile.
    return columnDef(c.id).flex && px[c.id] !== undefined ? { ...c, w: Math.round(px[c.id]!) } : c;
  });
}

/** Wert für `grid-template-columns`. Ohne dehnbare Spalte füllt eine leere Spalte den Rest. */
export function gridTemplate(cols: ColumnState[]): string {
  const parts = cols.map((c) => {
    const def = columnDef(c.id);
    return def.flex ? `minmax(${def.min}px, ${Math.max(1, c.w)}fr)` : `${c.w}px`;
  });
  if (!cols.some((c) => columnDef(c.id).flex)) parts.push("minmax(0, 1fr)");
  return parts.join(" ");
}

/** Kleinste Breite, bei der alle Spalten Platz haben; darunter scrollt die Tabelle seitlich. */
export const minTableWidth = (cols: ColumnState[]): number =>
  cols.reduce((n, c) => n + (columnDef(c.id).flex ? columnDef(c.id).min : c.w), 0);

/** Karten oder Tabelle: fest gewählt oder nach der Breite der Liste. */
export type ListMode = "auto" | "cards" | "table";
export const TABLE_FROM = 680;
export const showsTable = (mode: ListMode, width: number): boolean => mode === "table" || (mode === "auto" && width >= TABLE_FROM);
