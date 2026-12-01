// Einschätzung von Links in Mails, rein lokal: Es wird nichts nachgeschlagen und keine
// Adresse an Dritte geschickt. Die Regeln fangen die üblichen Phishing-Tricks ab;
// „sicher“ heißt nur „unauffällig“, nicht geprüft.

export type LinkLevel = "ok" | "unclear" | "danger";

export interface LinkCheck {
  level: LinkLevel;
  /** Angezeigte Adresse (dekodiert). */
  url: string;
  /** Hostname, wie er aufgerufen würde (bei Punycode die ASCII-Form). */
  host: string;
  /** Registrierbare Domain, etwa „sparkasse.de“. */
  domain: string;
  reasons: string[];
}

const SHORTENERS = new Set([
  "bit.ly", "tinyurl.com", "t.co", "goo.gl", "ow.ly", "is.gd", "buff.ly", "rebrand.ly", "cutt.ly", "s.id",
  "shorturl.at", "rb.gy", "t.ly", "tiny.cc", "lnkd.in", "bl.ink", "short.io", "v.gd", "qr.de", "kurzelinks.de",
]);

// Endungen, die in Phishing-Mails auffällig oft vorkommen oder mit Dateinamen verwechselbar sind.
const ODD_TLDS = new Set(["zip", "mov", "xyz", "top", "click", "country", "kim", "work", "loan", "gq", "tk", "ml", "cf", "ga", "rest", "support", "cam"]);

// Zweistufige Endungen, unter denen die registrierbare Domain drei Teile hat.
const SECOND_LEVEL = new Set([
  "co.uk", "org.uk", "ac.uk", "gov.uk", "com.au", "net.au", "org.au", "co.nz", "co.jp", "ne.jp", "or.jp",
  "com.br", "com.tr", "co.at", "or.at", "gv.at", "ac.at", "co.za", "com.cn", "com.mx", "co.in", "co.kr",
]);

export function registrableDomain(host: string): string {
  const parts = host.toLowerCase().replace(/\.$/, "").split(".");
  if (parts.length <= 2) return parts.join(".");
  const last2 = parts.slice(-2).join(".");
  return SECOND_LEVEL.has(last2) ? parts.slice(-3).join(".") : last2;
}

const isIp = (host: string) => /^\d{1,3}(\.\d{1,3}){3}$/.test(host) || host.startsWith("[");

/** Liest aus einem Linktext eine Domain, wenn er wie eine Adresse aussieht („www.bank.de“, „https://…“). */
export function domainInText(text: string): string | null {
  const t = text.trim().toLowerCase();
  const m = t.match(/^(?:https?:\/\/)?(?:www\.)?((?:[a-z0-9-]+\.)+[a-z]{2,})(?::\d+)?(?:[/?#]\S*)?$/);
  return m ? registrableDomain(m[1]) : null;
}

export function checkLink(href: string, text = ""): LinkCheck {
  const reasons: string[] = [];
  let u: URL;
  try {
    u = new URL(href.trim());
  } catch {
    return { level: "danger", url: href, host: "", domain: "", reasons: ["Keine gültige Webadresse"] };
  }
  if (u.protocol === "mailto:") {
    return { level: "ok", url: decodeSafe(href), host: "", domain: "", reasons: ["E-Mail-Adresse"] };
  }
  if (u.protocol !== "https:" && u.protocol !== "http:") {
    return { level: "danger", url: href, host: "", domain: "", reasons: [`Kein Weblink (${u.protocol.replace(":", "")})`] };
  }
  const host = u.hostname.toLowerCase();
  const domain = isIp(host) ? host : registrableDomain(host);
  let level: LinkLevel = "ok";
  const danger = (r: string) => { level = "danger"; reasons.push(r); };
  const unclear = (r: string) => { if (level === "ok") level = "unclear"; reasons.push(r); };

  if (u.username || u.password) danger("Enthält einen Benutzernamen vor der Adresse (Täuschungstrick)");
  if (isIp(host)) danger("Zeigt auf eine IP-Adresse statt auf einen Namen");
  if (host.split(".").some((l) => l.startsWith("xn--"))) danger("Domain mit Sonderzeichen, die bekannten Namen ähneln können");
  const shown = domainInText(text);
  if (shown && shown !== domain) danger(`Linktext zeigt „${shown}“, führt aber zu „${domain}“`);
  if (u.protocol === "http:") unclear("Unverschlüsselt (http)");
  if (SHORTENERS.has(host) || SHORTENERS.has(domain)) unclear("Kurzlink: Das eigentliche Ziel ist nicht zu sehen");
  if (ODD_TLDS.has(host.split(".").pop() ?? "")) unclear(`Ungewöhnliche Endung „.${host.split(".").pop()}“`);
  if (u.port && u.port !== "443" && u.port !== "80") unclear(`Ungewöhnlicher Port ${u.port}`);
  if (host.split(".").length > 5) unclear("Sehr viele Subdomains");
  if (/(^|[.-])(login|signin|verify|secure|account|update|konto|sicherheit)[.-]/.test(host) && !shown) {
    unclear("Domain enthält Wörter wie „login“ oder „konto“");
  }
  if (level === "ok") reasons.push("Keine Auffälligkeiten (nicht online geprüft)");
  return { level, url: decodeSafe(u.href), host, domain, reasons };
}

function decodeSafe(s: string): string {
  try {
    return decodeURI(s);
  } catch {
    return s;
  }
}
