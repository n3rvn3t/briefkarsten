/** Wie lange eine Statusmeldung stehen bleibt: mindestens 4 s, längere Texte etwas länger, höchstens 10 s. */
export function noticeDuration(text: string): number {
  return Math.min(10_000, Math.max(4_000, 2_000 + text.length * 50));
}
