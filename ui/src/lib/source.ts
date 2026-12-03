// Quelltext einer Mail in Kopfzeilen und Inhalt teilen.

/** Kopfzeilen (bis zur ersten Leerzeile) und Rest; Zeilenenden werden zu \n. */
export function splitSource(raw: string): { headers: string; body: string } {
  const text = raw.replace(/\r\n/g, "\n");
  const i = text.indexOf("\n\n");
  return i < 0 ? { headers: text, body: "" } : { headers: text.slice(0, i), body: text.slice(i + 2) };
}
