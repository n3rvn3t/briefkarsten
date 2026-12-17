// Online-Prüfung von Links über Google Safe Browsing (v5, hashes.search). Die eigentliche
// Abfrage macht das Backend: Es bildet die Hashes der Adressvarianten und schickt nur
// 4-Byte-Präfixe an Google, nie die Adresse selbst. Hier liegt nur der Zwischenspeicher,
// damit Überfahren und Klick dieselbe Abfrage teilen und der Klick nicht noch einmal wartet.
// ENTWURF für 0.3.7: Oberfläche steht, das Backend antwortet bisher nur im Browser-Mock.
import { checkLinkOnline } from "./api";

/** Bedrohungsarten laut Safe Browsing. */
export type Threat = "SOCIAL_ENGINEERING" | "MALWARE" | "UNWANTED_SOFTWARE" | "POTENTIALLY_HARMFUL_APPLICATION";

export type OnlineVerdict =
  | { state: "clean" }
  | { state: "threat"; threats: Threat[] }
  /** Keine Verbindung, Schlüssel ungültig, Kontingent erschöpft: dann gilt nur die lokale Einschätzung. */
  | { state: "error"; message: string };

/** Wortlaut nach Googles Vorgaben: nie „ist gefährlich“, immer „möglicherweise“. */
export const THREAT_TEXT: Record<Threat, string> = {
  SOCIAL_ENGINEERING: "Möglicherweise eine Phishing- oder Betrugsseite",
  MALWARE: "Möglicherweise eine Seite mit Schadsoftware",
  UNWANTED_SOFTWARE: "Möglicherweise eine Seite mit unerwünschter Software",
  POTENTIALLY_HARMFUL_APPLICATION: "Möglicherweise eine Seite mit schädlichen Apps",
};

/** Pflichtangabe in jeder Warnung, die auf Daten von Google beruht. */
export const ADVISORY = { text: "Hinweis von Google", href: "https://developers.google.com/safe-browsing/v4/advisory" };

/** Nur Webadressen werden online geprüft (kein mailto:, tel: usw.). */
export const checkable = (href: string) => /^https?:\/\//i.test(href.trim());

// Ergebnisse gelten 30 Minuten; laufende Abfragen werden geteilt.
const TTL = 30 * 60_000;
const cache = new Map<string, { at: number; result?: OnlineVerdict; pending: Promise<OnlineVerdict> }>();

/** Liegt schon ein Ergebnis vor? undefined: unbekannt oder Abfrage läuft noch. */
export function cached(href: string): OnlineVerdict | undefined {
  const e = cache.get(href);
  return e && Date.now() - e.at < TTL ? e.result : undefined;
}

/** Ergebnis holen, bei Bedarf online abfragen. Wirft nie. */
export function verdict(href: string): Promise<OnlineVerdict> {
  const e = cache.get(href);
  if (e && Date.now() - e.at < TTL) return e.pending;
  const entry: { at: number; result?: OnlineVerdict; pending: Promise<OnlineVerdict> } = { at: Date.now(), pending: Promise.resolve({ state: "clean" }) };
  entry.pending = checkLinkOnline(href)
    .catch((err): OnlineVerdict => ({ state: "error", message: String(err) }))
    .then((r) => {
      entry.result = r;
      // Fehler nicht zwischenspeichern: beim nächsten Mal neu versuchen.
      if (r.state === "error") cache.delete(href);
      return r;
    });
  cache.set(href, entry);
  return entry.pending;
}
