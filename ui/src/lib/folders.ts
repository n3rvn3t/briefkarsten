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

export function arrange(folders: Folder[], root: string): FolderView[] {
  const views: FolderView[] = [];
  const paths = new Set(folders.filter((f) => f.path !== root).map((f) => f.path));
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
    const missing: string[] = [];
    for (let i = 1; i < parts.length; i++) {
      if (paths.has(prefix + parts.slice(0, i).join(d!))) {
        depth += 1;
        missing.length = 0;
      } else missing.push(parts[i - 1]);
    }
    const special = f.role !== "other";
    // Der Pfad ist auf dem Server kodiert (modified UTF-7), der Name schon lesbar.
    const name = ROLE_NAMES[f.role] ?? f.name;
    views.push({
      folder: f,
      label: special || !missing.length ? name : [...missing.map(decodeUtf7), name].join(" / "),
      depth: special ? 0 : depth,
    });
  }
  const rank = (v: FolderView) => {
    const i = ROLE_ORDER.indexOf(v.folder.role);
    return i < 0 ? ROLE_ORDER.length : i;
  };
  const key = (v: FolderView) => {
    const d = v.folder.delimiter;
    const rel = root && d && v.folder.path.startsWith(root + d) ? v.folder.path.slice(root.length + d.length) : v.folder.path;
    const parts = (d ? rel.split(d) : [rel]).map(decodeUtf7);
    parts[parts.length - 1] = v.folder.name;
    return parts.join("\u0000");
  };
  return views.sort((a, b) => rank(a) - rank(b) || key(a).localeCompare(key(b), "de", { sensitivity: "base" }));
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
