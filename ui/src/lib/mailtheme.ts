// Einzelne Mails im dunklen Modus hell (weiß) anzeigen. Die Wahl wird je Mail gemerkt.

/** Höchstens so viele Mails merken; die ältesten Einträge fallen heraus. */
export const MAIL_LIGHT_MAX = 1000;

/** Stabile Kennung einer Mail: Message-ID, sonst Konto, Ordner und Nummer. */
export function mailKey(m: { message_id: string | null; summary: { account_id: string; folder: string; id: string } }): string {
  return m.message_id?.trim() || `${m.summary.account_id}\u0000${m.summary.folder}\u0000${m.summary.id}`;
}

/** Mail in der Liste ein- oder austragen; neue Einträge kommen ans Ende. */
export function toggleLight(list: readonly string[], key: string, max = MAIL_LIGHT_MAX): string[] {
  if (list.includes(key)) return list.filter((k) => k !== key);
  const next = [...list, key];
  return next.length > max ? next.slice(next.length - max) : next;
}
