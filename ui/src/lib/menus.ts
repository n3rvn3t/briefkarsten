// Anpassbare Menüs: welche Einträge sichtbar sind, in welcher Reihenfolge und ob mit Text.
// Die Menüleiste oben hat ihre eigenen, älteren Einstellungen (ribbon/ribbonText).

export type MenuId = "reader" | "hover" | "bulk" | "context";

export interface MenuItemDef { id: string; label: string; group: number }
export interface MenuDef {
  id: MenuId;
  title: string;
  hint: string;
  items: readonly MenuItemDef[];
  defaultItems: readonly string[];
  /** `null`: das Menü kennt nur Ein/Aus und Reihenfolge (Rechtsklickmenü). */
  defaultText: readonly string[] | null;
  /** Später hinzugekommene Einträge: erscheinen auch in schon angepassten Menüs (wenn im Standard). */
  added?: readonly string[];
}
export interface MenuConf {
  items: string[];
  text: string[];
  /** Einträge, die es beim Speichern schon gab. Fehlt bei älteren Einstellungen. */
  seen?: string[];
}

export const MENUS: readonly MenuDef[] = [
  {
    id: "reader", title: "Symbolleiste im Lesebereich", hint: "Die Schaltflächen über der Mail im Lesebereich.",
    items: [
      { id: "reply", label: "Antworten", group: 1 }, { id: "replyAll", label: "Allen antworten", group: 1 },
      { id: "forward", label: "Weiterleiten", group: 1 }, { id: "archive", label: "Archivieren", group: 2 },
      { id: "delete", label: "Löschen", group: 2 }, { id: "flag", label: "Markieren", group: 2 },
      { id: "unread", label: "Gelesen/Ungelesen", group: 2 }, { id: "category", label: "Tag", group: 3 },
      { id: "snooze", label: "Wiedervorlage", group: 3 }, { id: "print", label: "Drucken", group: 3 },
      { id: "mailTheme", label: "Mail hell/dunkel (nur im dunklen Modus)", group: 4 },
    ],
    defaultItems: ["reply", "replyAll", "forward", "archive", "delete", "flag", "unread", "print", "mailTheme"],
    defaultText: ["reply", "replyAll", "forward"],
    added: ["mailTheme"],
  },
  {
    id: "hover", title: "Schnellaktionen in der Mailliste", hint: "Die Schaltflächen, die beim Zeigen auf eine Mail in der Liste erscheinen.",
    items: [
      { id: "unread", label: "Gelesen/Ungelesen", group: 1 }, { id: "flag", label: "Markieren", group: 1 },
      { id: "category", label: "Tag", group: 1 }, { id: "snooze", label: "Wiedervorlage", group: 1 },
      { id: "archive", label: "Archivieren", group: 1 }, { id: "delete", label: "Löschen", group: 1 },
    ],
    defaultItems: ["unread", "flag", "category", "archive", "delete"],
    defaultText: [],
    added: ["category"],
  },
  {
    id: "bulk", title: "Mehrfachauswahl", hint: "Die Schaltflächen, die bei mehreren ausgewählten Mails erscheinen.",
    items: [
      { id: "read", label: "Gelesen", group: 1 }, { id: "unread", label: "Ungelesen", group: 1 },
      { id: "flag", label: "Markieren", group: 1 }, { id: "unflag", label: "Markierung entfernen", group: 1 },
      { id: "archive", label: "Archivieren", group: 1 }, { id: "move", label: "Verschieben", group: 1 },
      { id: "copy", label: "Kopieren", group: 1 }, { id: "junk", label: "Junk", group: 1 },
      { id: "delete", label: "Löschen", group: 1 },
    ],
    defaultItems: ["read", "unread", "flag", "unflag", "archive", "move", "copy", "junk", "delete"],
    defaultText: ["read", "unread", "flag", "unflag", "archive", "move", "copy", "junk", "delete"],
  },
  {
    id: "context", title: "Kontextmenü einer Mail", hint: "Das Menü beim Rechtsklick auf eine Mail. Einträge lassen sich ein- und ausblenden und sortieren.",
    items: [
      { id: "reply", label: "Antworten", group: 1 }, { id: "replyAll", label: "Allen antworten", group: 1 },
      { id: "forward", label: "Weiterleiten", group: 1 }, { id: "unread", label: "Gelesen/Ungelesen", group: 2 },
      { id: "flag", label: "Markieren", group: 2 }, { id: "snooze", label: "Wiedervorlage", group: 2 },
      { id: "category", label: "Tag", group: 2 }, { id: "archive", label: "Archivieren", group: 3 },
      { id: "move", label: "Verschieben …", group: 3 }, { id: "copy", label: "Kopieren …", group: 3 },
      { id: "print", label: "Drucken / als PDF …", group: 3 }, { id: "source", label: "Quellcode anzeigen", group: 3 },
      { id: "junk", label: "Junk", group: 3 }, { id: "block", label: "Absender blockieren", group: 3 },
      { id: "delete", label: "Löschen", group: 4 },
    ],
    defaultItems: ["reply", "replyAll", "forward", "unread", "flag", "snooze", "category", "archive", "move", "copy", "print", "source", "junk", "block", "delete"],
    defaultText: null,
    added: ["source", "block"],
  },
];

export const menuDef = (id: MenuId) => MENUS.find((m) => m.id === id)!;

/** Alle Eintrags-IDs eines Menüs (zum Speichern als `seen`). */
export const menuIds = (id: MenuId) => menuDef(id).items.map((i) => i.id);

/** Gespeicherte Einstellung eines Menüs, bereinigt; ohne Eintrag der Standard. */
export function menuConf(saved: Partial<Record<MenuId, MenuConf>> | undefined, id: MenuId): MenuConf {
  const def = menuDef(id);
  const known = new Set(def.items.map((i) => i.id));
  const s = saved?.[id];
  if (!s || !Array.isArray(s.items)) return { items: [...def.defaultItems], text: [...(def.defaultText ?? [])] };
  const items = [...new Set(s.items.filter((x) => known.has(x)))];
  const text = Array.isArray(s.text) ? s.text.filter((x) => known.has(x)) : [...(def.defaultText ?? [])];
  // Neue Standardeinträge, die der Nutzer noch nie gesehen hat, hinter ihrem Vorgänger einfügen.
  const seen = new Set(Array.isArray(s.seen) ? s.seen : def.items.map((i) => i.id).filter((x) => !def.added?.includes(x)));
  def.defaultItems.forEach((id, i) => {
    if (seen.has(id) || items.includes(id)) return;
    const prev = def.defaultItems.slice(0, i).reverse().find((x) => items.includes(x));
    items.splice(prev ? items.indexOf(prev) + 1 : 0, 0, id);
  });
  return { items, text };
}

/** Gruppe eines Eintrags, für Trennstriche zwischen Gruppen. */
export const groupOf = (id: MenuId, item: string) => menuDef(id).items.find((i) => i.id === item)?.group ?? 0;
