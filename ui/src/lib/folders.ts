import type { Folder, FolderRole } from "./types";

/** Ordner für die Anzeige: Stammordner abgezogen, eingerückt, sortiert. */
export interface FolderView {
  folder: Folder;
  label: string;
  depth: number;
}

const ROLE_ORDER: FolderRole[] = ["inbox", "drafts", "sent", "archive", "junk", "trash"];

// Sonderordner wie in Outlook auf Deutsch anzeigen, egal wie der Server sie nennt.
export const ROLE_NAMES: Partial<Record<FolderRole, string>> = {
  inbox: "Posteingang", drafts: "Entwürfe", sent: "Gesendete Elemente", archive: "Archiv",
  junk: "Junk-E-Mail", trash: "Gelöschte Elemente",
};

const GMAIL_ROOTS = ["[Gmail]", "[Google Mail]"];

/** Vorschlag, wenn nichts eingestellt ist: bei Gmail der Ordner [Gmail]. */
export function autoRoot(folders: Folder[]): string {
  return folders.find((f) => GMAIL_ROOTS.includes(f.path))?.path ?? "";
}

/** Ordner, die als Stammordner in Frage kommen (haben Unterordner). */
export function rootCandidates(folders: Folder[]): string[] {
  return folders
    .filter((f) => f.delimiter && folders.some((c) => c.path.startsWith(f.path + f.delimiter)))
    .map((f) => f.path);
}

/** INBOX ist auf dem Server unabhängig von der Schreibweise derselbe Ordner
 *  (RFC 3501). Outlook meldet ihn als „INBOX“, Unterordner aber als „Inbox/…“. */
function canonical(path: string, d: string | null | undefined): string {
  const first = d ? path.split(d)[0] : path;
  return first.toUpperCase() === "INBOX" ? "INBOX" + path.slice(first.length) : path;
}

export interface TreeRow extends FolderView {
  /** Hat Unterordner (direkt darunter, tiefer eingerückt). */
  parent: boolean;
  /** Unterordner sind eingeklappt. */
  closed: boolean;
  /** Ungelesene in eingeklappten Unterordnern (zählen beim Ordner mit). */
  childUnread: number;
}

/** Blendet die Unterordner eingeklappter Ordner aus. `views` muss in Baumreihenfolge sein
 *  (wie von `arrange`): Unterordner folgen direkt ihrem Ordner mit größerer Tiefe. */
export function collapseTree(views: FolderView[], closed: (path: string) => boolean): TreeRow[] {
  const out: TreeRow[] = [];
  let skipBelow = -1;
  views.forEach((v, i) => {
    if (skipBelow >= 0) {
      if (v.depth > skipBelow) {
        out[out.length - 1].childUnread += v.folder.unread;
        return;
      }
      skipBelow = -1;
    }
    const parent = (views[i + 1]?.depth ?? -1) > v.depth;
    const isClosed = parent && closed(v.folder.path);
    out.push({ ...v, parent, closed: isClosed, childUnread: 0 });
    if (isClosed) skipBelow = v.depth;
  });
  return out;
}

export function arrange(folders: Folder[], root: string): FolderView[] {
  const views: FolderView[] = [];
  const byPath = new Map(folders.filter((f) => f.path !== root).map((f) => [canonical(f.path, f.delimiter), f]));
  const rankOf = (role: FolderRole) => {
    const i = ROLE_ORDER.indexOf(role);
    return i < 0 ? ROLE_ORDER.length : i;
  };
  const ranks = new Map<Folder, number>();
  for (const f of folders) {
    if (root && f.path === root) continue;
    let rel = f.path;
    if (root && f.delimiter && rel.startsWith(root + f.delimiter)) rel = rel.slice(root.length + f.delimiter.length);
    const d = f.delimiter;
    const parts = d ? rel.split(d) : [rel];
    // Nur vorhandene Elternordner rücken ein. Fehlt einer (z. B. nicht
    // auswählbar), steht sein Name vor dem Ordnernamen.
    const prefix = f.path.slice(0, f.path.length - rel.length);
    let depth = 0;
    let rank = rankOf(f.role);
    const missing: string[] = [];
    for (let i = 1; i < parts.length; i++) {
      const parent = byPath.get(canonical(prefix + parts.slice(0, i).join(d!), d));
      if (parent) {
        depth += 1;
        missing.length = 0;
        // Unterordner eines Sonderordners stehen direkt unter ihm, z. B. unter dem Posteingang.
        if (f.role === "other" && rank === ROLE_ORDER.length) rank = rankOf(parent.role);
      } else missing.push(parts[i - 1]);
    }
    ranks.set(f, rank);
    const special = f.role !== "other";
    // Der Pfad ist auf dem Server kodiert (modified UTF-7), der Name schon lesbar.
    const name = ROLE_NAMES[f.role] ?? f.name;
    views.push({
      folder: f,
      label: special || !missing.length ? name : [...missing.map(decodeUtf7), name].join(" / "),
      depth: special ? 0 : depth,
    });
  }
  const key = (v: FolderView) => {
    const d = v.folder.delimiter;
    const path = canonical(v.folder.path, d);
    const rel = root && d && path.startsWith(root + d) ? path.slice(root.length + d.length) : path;
    const parts = (d ? rel.split(d) : [rel]).map(decodeUtf7);
    // Sonderordner zuerst innerhalb ihrer Gruppe, danach ihre Unterordner.
    if (parts.length === 1 && v.folder.role !== "other") return "";
    parts[parts.length - 1] = v.folder.name;
    return parts.join("\u0000");
  };
  return views.sort((a, b) => ranks.get(a.folder)! - ranks.get(b.folder)! || key(a).localeCompare(key(b), "de", { sensitivity: "base" }));
}

/** Modified UTF-7 (RFC 3501) für fehlende Elternordner, deren Namen der Server nicht liefert. */
export function decodeUtf7(s: string): string {
  return s.replace(/&([^-]*)-/g, (_, b64: string) => {
    if (!b64) return "&";
    const bin = atob(b64.replace(/,/g, "/").padEnd(Math.ceil(b64.length / 4) * 4, "="));
    let out = "";
    for (let i = 0; i + 1 < bin.length; i += 2) out += String.fromCharCode((bin.charCodeAt(i) << 8) | bin.charCodeAt(i + 1));
    return out;
  });
}

/** Letzte Zeile des Teilbaums ab Zeile `i` (die Zeile selbst, wenn sie keine sichtbaren Unterordner hat). */
export function collapseEnd(rows: { depth: number }[], i: number): number {
  let j = i;
  while (j + 1 < rows.length && rows[j + 1].depth > rows[i].depth) j++;
  return j;
}

// ----- Eigene Reihenfolge -----
// Verschoben wird immer unter Geschwistern: Ein Unterordner bleibt unter seinem Ordner, und
// ein Ordner nimmt seine Unterordner mit. `views` ist überall in Baumreihenfolge (`arrange`).

/** Ordner mit allem, was darunter hängt. */
interface Block {
  path: string;
  views: FolderView[];
}

/** Zerlegt eine Ebene in ihre Ordner samt Unterordnern. */
function blocks(views: FolderView[]): Block[] {
  const out: Block[] = [];
  for (const v of views) {
    if (!out.length || v.depth <= out[out.length - 1].views[0].depth) out.push({ path: v.folder.path, views: [v] });
    else out[out.length - 1].views.push(v);
  }
  return out;
}

/** Sortiert nach der gemerkten Reihenfolge. Ordner, die darin fehlen (neu angelegt), stehen
 *  hinter ihrem Vorgänger aus der Standardreihenfolge. */
export function orderFolders(views: FolderView[], order: string[] | undefined): FolderView[] {
  if (!order?.length || !views.length) return views;
  const at = new Map(order.map((p, i) => [p, i]));
  const natural = blocks(views);
  const sorted = natural.filter((b) => at.has(b.path)).sort((a, b) => at.get(a.path)! - at.get(b.path)!);
  natural.forEach((b, i) => {
    if (!at.has(b.path)) sorted.splice(i ? sorted.indexOf(natural[i - 1]) + 1 : 0, 0, b);
  });
  return sorted.flatMap((b) => [b.views[0], ...orderFolders(b.views.slice(1), order)]);
}

/** Pfade aller Ordner derselben Ebene unter demselben Elternordner, in der angezeigten Reihenfolge. */
export function siblings(views: FolderView[], path: string): string[] {
  const level = blocks(views);
  if (level.some((b) => b.path === path)) return level.map((b) => b.path);
  const home = level.find((b) => b.views.some((v) => v.folder.path === path));
  return home ? siblings(home.views.slice(1), path) : [];
}

/** Das Geschwister von `path`, in dessen Teilbaum `over` liegt (oder das `over` selbst ist). */
export function siblingAt(views: FolderView[], path: string, over: string): string | null {
  const level = blocks(views);
  const home = level.find((b) => b.views.some((v) => v.folder.path === over));
  if (level.some((b) => b.path === path)) return home?.path ?? null;
  const own = level.find((b) => b.views.some((v) => v.folder.path === path));
  return own && own === home ? siblingAt(own.views.slice(1), path, over) : null;
}

/** Neue gemerkte Reihenfolge, nachdem `path` vor oder hinter `target` abgelegt wurde. */
export function moveFolder(views: FolderView[], path: string, target: string, after: boolean): string[] {
  const all = views.map((v) => v.folder.path);
  const level = siblings(views, path).filter((p) => p !== path);
  const i = level.indexOf(target);
  if (path === target || i < 0) return all;
  level.splice(after ? i + 1 : i, 0, path);
  return orderFolders(views, level).map((v) => v.folder.path);
}

/** Setzt den Postausgang hinter „Gesendete Elemente“ (samt deren Unterordnern), sonst ans Ende. */
export function withOutbox(views: FolderView[], outbox: FolderView): FolderView[] {
  const sent = views.findIndex((v) => v.depth === 0 && v.folder.role === "sent");
  const at = sent < 0 ? views.length : collapseEnd(views, sent) + 1;
  return [...views.slice(0, at), outbox, ...views.slice(at)];
}
