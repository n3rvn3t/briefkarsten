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

// Endungen, die in Phishing- und Spam-Mails auffällig oft vorkommen oder mit Dateinamen verwechselbar sind.
const ODD_TLDS = new Set([
  "zip", "mov", "xyz", "top", "click", "country", "kim", "work", "loan", "gq", "tk", "ml", "cf", "ga", "rest", "support", "cam",
  "icu", "buzz", "monster", "sbs", "cfd", "bond", "quest", "cyou", "lol", "pw", "best", "beauty", "hair", "autos", "boats",
  "mom", "skin", "uno", "win", "bid", "date", "faith", "review", "stream", "racing", "download", "men", "party", "trade", "webcam",
]);

// Kostenlose Hoster und Formulardienste, auf denen Phishing-Seiten oft liegen. Allein kein Beweis.
const FREE_HOSTS = new Set([
  "web.app", "firebaseapp.com", "pages.dev", "workers.dev", "r2.dev", "netlify.app", "vercel.app", "github.io", "glitch.me",
  "000webhostapp.com", "weebly.com", "wixsite.com", "blogspot.com", "herokuapp.com", "azurewebsites.net", "ngrok.io",
  "ngrok-free.app", "repl.co", "webflow.io", "framer.app", "godaddysites.com", "square.site", "forms.gle", "jimdosite.com",
]);

// Marken, die in Phishing-Mails gern nachgeahmt werden, mit ihren echten Domains.
// Steht der Name im Hostnamen, die Domain gehört aber nicht dazu, ist das ein starkes Signal.
const BRANDS: Record<string, string[]> = {
  paypal: ["paypal.com", "paypal.de", "paypal.me", "paypalobjects.com"],
  amazon: ["amazon.de", "amazon.com", "amazonaws.com", "media-amazon.com", "amazon.co.uk", "amazon.at", "amzn.to", "amzn.eu", "amazon.fr", "amazon.it", "amazon.es"],
  apple: ["apple.com", "apple.de", "icloud.com", "apple.news"],
  icloud: ["icloud.com", "apple.com"],
  microsoft: ["microsoft.com", "live.com", "office.com", "microsoftonline.com", "outlook.com", "sharepoint.com"],
  outlook: ["outlook.com", "live.com", "office.com", "office365.com", "microsoft.com"],
  netflix: ["netflix.com"],
  dhl: ["dhl.de", "dhl.com", "deutschepost.de"],
  ebay: ["ebay.de", "ebay.com", "ebay.co.uk", "ebay.at", "ebay-kleinanzeigen.de", "ebayimg.com"],
  google: ["google.com", "google.de", "goo.gl", "youtube.com", "gmail.com", "googleapis.com", "googleusercontent.com", "googletagmanager.com", "googlemail.com"],
  sparkasse: ["sparkasse.de"],
  volksbank: ["volksbank.de", "vr.de"],
  postbank: ["postbank.de"],
  commerzbank: ["commerzbank.de", "commerzbank.com"],
  deutschebank: ["deutsche-bank.de", "db.com"],
  dkb: ["dkb.de"],
  comdirect: ["comdirect.de"],
  telekom: ["telekom.de", "t-online.de", "telekom.com"],
  vodafone: ["vodafone.de", "vodafone.com"],
  facebook: ["facebook.com", "fb.com", "meta.com", "facebookmail.com", "fbcdn.net"],
  instagram: ["instagram.com"],
  whatsapp: ["whatsapp.com", "whatsapp.net", "wa.me"],
  dpd: ["dpd.de", "dpd.com"],
  hermes: ["myhermes.de", "hermesworld.com", "hermes-europe.co.uk"],
  elster: ["elster.de"],
};
// Diese Marken haben viele eigene Domains nach dem Muster „marke-ort.de“.
const BRAND_PREFIX_OK = new Set(["sparkasse", "volksbank"]);

// Dateiendungen, die beim Öffnen Programme starten können.
const RISKY_FILES = /\.(exe|scr|msi|bat|cmd|pif|vbs|js|jse|wsf|hta|ps1|jar|apk|iso|img|vhd|lnk|reg|dll)$/i;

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

/** Zusätzliche Hinweise aus der Mail selbst, etwa wenn sie im Spam-Ordner liegt. */
export interface LinkContext {
  spam?: boolean;
  /** Die Mail selbst wirkt verdächtig (Phishing- oder Spam-Hinweis). */
  suspicious?: boolean;
}

// Wörter aus Glücksspiel- und Gewinn-Spam im Domainnamen.
const SPAM_DOMAIN = /(casino|bonus|jackpot|slots?|poker|lotto|lottery|betting|freespin|viagra|cialis|crypto|bitcoin)/;

export function checkLink(href: string, text = "", ctx: LinkContext = {}): LinkCheck {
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
  const labels = host.split(".");
  const tld = labels[labels.length - 1] ?? "";
  const name = domain.split(".")[0] ?? "";

  // Eindeutige Tricks sind sofort „Vorsicht“. Alles andere gibt Punkte: Ein einzelnes schwaches
  // Signal (etwa nur http) bleibt „unklar“, mehrere zusammen ergeben ab 3 Punkten „Vorsicht“.
  let hard = false;
  let points = 0;
  const danger = (r: string) => { hard = true; reasons.push(r); };
  const add = (n: number, r: string) => { points += n; reasons.push(r); };

  if (u.username || u.password) danger("Enthält einen Benutzernamen vor der Adresse (Täuschungstrick)");
  if (isIp(host)) danger("Zeigt auf eine IP-Adresse statt auf einen Namen");
  if (labels.some((l) => l.startsWith("xn--"))) danger("Domain mit Sonderzeichen, die bekannten Namen ähneln können");
  const shown = domainInText(text);
  if (shown && shown !== domain) danger(`Linktext zeigt „${shown}“, führt aber zu „${domain}“`);
  if (RISKY_FILES.test(u.pathname)) danger("Lädt eine Datei, die Programme starten kann");
  // „paypal.com.konto-check.info“: eine bekannte Domain als Tarnung vor der echten. Nur
  // bekannte Marken zählen; „news.de.shop.com“ ist eine gewöhnliche Subdomain (Newsletter
  // für Deutschland) und kein Hinweis.
  const sub = labels.slice(0, -domain.split(".").length).join(".");
  for (const m of sub.matchAll(/(?:^|\.)([a-z0-9-]{2,})\.(com|de|net|org|at|ch|eu)(?=\.|$)/g)) {
    const embedded = `${m[1]}.${m[2]}`;
    const known = Object.values(BRANDS).some((d) => d.includes(embedded)) || Object.keys(BRANDS).some((b) => m[1].replace(/-/g, "") === b);
    if (known && !Object.values(BRANDS).some((d) => d.includes(embedded) && d.includes(domain))) {
      danger(`Tarnt sich mit „${embedded}“ vor der eigentlichen Domain „${domain}“`);
      break;
    }
  }
  const brand = Object.keys(BRANDS).find((b) => host.replace(/-/g, "").includes(b));
  if (brand && !BRANDS[brand].includes(domain) && !(BRAND_PREFIX_OK.has(brand) && name.startsWith(`${brand}-`))) {
    add(2, `Nennt „${brand}“, gehört aber nicht zu dessen Domains`);
  }

  if (u.protocol === "http:") add(1, "Unverschlüsselt (http)");
  if (SHORTENERS.has(host) || SHORTENERS.has(domain)) add(1, "Kurzlink: Das eigentliche Ziel ist nicht zu sehen");
  if (ODD_TLDS.has(tld)) add(2, `Ungewöhnliche Endung „.${tld}“, oft in Spam genutzt`);
  if (FREE_HOSTS.has(domain)) add(1, `Liegt bei einem kostenlosen Hoster (${domain})`);
  if (u.port && u.port !== "443" && u.port !== "80") add(1, `Ungewöhnlicher Port ${u.port}`);
  if (labels.length > 5) add(1, "Sehr viele Subdomains");
  const known = Object.values(BRANDS).some((d) => d.includes(domain));
  if (!known && /(^|[.-])(login|signin|logon|verify|verif|secure|account|update|konto|sicherheit|bestaetig|billing|wallet)[.-]/.test(`${host}.`) && !shown) {
    add(1, "Domain enthält Wörter wie „login“ oder „konto“");
  }
  if ((name.match(/-/g) ?? []).length >= 2) add(1, "Domainname mit vielen Bindestrichen");
  if (name.length > 30 || /[bcdfghjklmnpqrstvwxz]{7,}/.test(name) || /\d{4,}/.test(name)) add(1, "Domainname sieht zufällig erzeugt aus");
  // Weiterleitung: Das eigentliche Ziel steckt als Parameter in der Adresse.
  const target = [...u.searchParams.values()].find((v) => /^https?:\/\//i.test(v) || /^https?%3a/i.test(v));
  if (target) {
    const t = (() => { try { return registrableDomain(new URL(decodeURIComponent(target)).hostname); } catch { return null; } })();
    if (t && t !== domain) add(1, `Leitet weiter zu „${t}“`);
  }
  if (SPAM_DOMAIN.test(name)) add(2, "Domainname mit typischen Spam-Wörtern (Casino, Bonus …)");
  if (ctx.suspicious) add(1, "Die Mail selbst wirkt verdächtig");
  if (ctx.spam && points > 0) add(1, "Die Mail liegt im Spam-Ordner");

  const level: LinkLevel = hard || points >= 3 ? "danger" : points > 0 ? "unclear" : "ok";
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

/**
 * Adresse für die Linkleiste in drei Teile zerlegen: Schema („https://“), Rechnername
 * (hervorgehoben) und Rest. Der Rest wird in der Leiste bei Platzmangel mit „…“ gekürzt,
 * der Rechnername bleibt immer ganz sichtbar.
 */
export function splitUrl(url: string): { scheme: string; host: string; rest: string } {
  const m = /^([a-z][a-z0-9+.-]*:(?:\/\/)?)([^/?#]*)(.*)$/i.exec(url);
  if (!m) return { scheme: "", host: "", rest: url };
  // mailto:name@host: alles als Rechnername zeigen.
  return { scheme: m[1], host: m[2], rest: m[3] };
}
