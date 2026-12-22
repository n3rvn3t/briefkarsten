// Hilfsfunktionen für den Editor: Adressen lesen, Antworten und Weiterleitungen vorbereiten.
import { ownAddresses, replySender } from "./accounts";
import type { Account, Address, Draft, Importance, Message, OutgoingAttachment } from "./types";

export type ComposeMode = "new" | "reply" | "reply_all" | "forward";

export interface ComposeInit {
  accountId: string;
  /** Weitere Absenderadresse des Kontos; fehlt = die Kontoadresse. */
  from?: string | null;
  to: string;
  cc: string;
  subject: string;
  /** HTML für den Editor; enthält bei Antworten das Zitat. */
  bodyHtml: string;
  inReplyTo: string | null;
  references: string[];
  bcc?: string;
  /** Gespeicherter Entwurf: seine ID (Kopfzeile) und ggf. die Nachricht im Entwürfe-Ordner, die er ersetzt. */
  draftId?: string | null;
  replaceId?: string | null;
  /** Anhänge, die schon dabei sind (Entwurf oder Postausgang weiterbearbeiten). */
  files?: OutgoingAttachment[];
  /** Eintrag im Postausgang, der durch diese Fassung ersetzt wird. */
  outbox?: { accountId: string; id: number } | null;
  /** Bisher geplanter Sendezeitpunkt (Millisekunden), wenn eine geplante Mail bearbeitet wird. */
  plannedFor?: number | null;
  /** Inhalt ist noch nirgends gespeichert (etwa nach „Rückgängig“): beim Schließen als Entwurf sichern. */
  unsaved?: boolean;
  /** Wichtigkeit (hoch/niedrig); fehlt = normal. */
  importance?: Importance;
}

/** Einen gespeicherten Entwurf weiterbearbeiten. */
export function initFromDraft(m: Message): ComposeInit {
  const list = (l: Address[]) => l.map(formatAddress).join("; ");
  const text = escapeHtml(m.text_body ?? "").replace(/\n/g, "<br>");
  return {
    accountId: m.summary.account_id,
    from: m.summary.from?.email,
    to: list(m.to),
    cc: list(m.cc),
    bcc: list(m.draft?.bcc ?? []),
    subject: m.summary.subject,
    bodyHtml: m.draft?.html ?? text,
    // Die letzte Bezugnahme ist die Mail, auf die geantwortet wird; ohne sie ginge der
    // Zusammenhang der Unterhaltung verloren.
    inReplyTo: m.references.at(-1) ?? null,
    references: m.references,
    draftId: m.draft?.id ?? null,
    // Fremde Entwürfe (ohne unsere Kennung) werden beim Speichern ersetzt.
    replaceId: m.draft?.id ? null : m.summary.id,
    importance: m.summary.importance ?? "normal",
  };
}

export function formatAddress(a: Address): string {
  return a.name ? `${a.name.includes(",") ? `"${a.name}"` : a.name} <${a.email}>` : a.email;
}

/** Liest „Name <a@b.de>, c@d.de; …“ in Adressen. Ungültige Einträge werden gemeldet. */
export function parseAddresses(input: string): { ok: Address[]; bad: string[] } {
  const ok: Address[] = [];
  const bad: string[] = [];
  // Kommas in Anführungszeichen gehören zum Namen.
  const parts = input.match(/("[^"]*"|[^,;])+/g) ?? [];
  for (const raw of parts.map((p) => p.trim()).filter(Boolean)) {
    const m = raw.match(/^(.*?)\s*<([^<>\s]+@[^<>\s]+)>$/);
    const email = (m ? m[2] : raw).trim();
    const name = m ? m[1].replace(/^"|"$/g, "").trim() || null : null;
    if (/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(email)) ok.push({ name, email });
    else bad.push(raw);
  }
  return { ok, bad };
}

export function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
}

function prefixed(prefix: string, subject: string): string {
  const clean = subject.replace(/^((re|aw|fw|fwd|wg)\s*:\s*)+/i, "");
  return `${prefix}: ${clean}`;
}

/** Zitatkopf wie in Outlook. */
function quoteHeader(m: Message): string {
  const list = (l: Address[]) => l.map(formatAddress).join("; ");
  const rows: [string, string][] = [
    ["Von", formatAddress(m.summary.from)],
    ["Gesendet", new Date(m.summary.date).toLocaleString("de-DE", { dateStyle: "full", timeStyle: "short" })],
    ["An", list(m.to)],
  ];
  if (m.cc.length) rows.push(["Cc", list(m.cc)]);
  rows.push(["Betreff", m.summary.subject]);
  return rows.map(([k, v]) => `<b>${k}:</b> ${escapeHtml(v)}`).join("<br>");
}

/** Kennung vor externen Bildern, die der Editor nicht laden darf (`BLOCKED_IMAGE` im Backend). */
const ORIGINAL_BLOCKED = 'src="blockiert:';
/** Beim Speichern und Senden steht wieder die echte Adresse da. Als Text ersetzen: Ein Bildelement
 *  mit dieser Adresse würde sofort geladen. */
export const restoreImages = (html: string) => html.replaceAll(ORIGINAL_BLOCKED, 'src="');
export const hasBlockedImages = (html: string) => html.includes(ORIGINAL_BLOCKED);

/** `original`: die bereinigte Originalmail mit Gestaltung und Bildern; ohne sie wird der Text zitiert. */
function quoted(m: Message, original: string | null): string {
  if (original) return `<p><br></p><p><br></p><hr><div class="quote-head">${quoteHeader(m)}</div><div class="quote-original">${original}</div>`;
  const body = escapeHtml(m.text_body ?? "").replace(/\n/g, "<br>");
  return `<p><br></p><p><br></p><hr><div class="quote-head">${quoteHeader(m)}</div><blockquote>${body}</blockquote>`;
}

/** Signatur als HTML-Block, den der Editor beim Kontowechsel wiederfindet. */
export function signatureHtml(text: string): string {
  const t = text.replace(/\s+$/, "");
  if (!t) return "";
  return `<div data-signature="1">${escapeHtml(t).replace(/\n/g, "<br>")}</div>`;
}

/** Signatur einsetzen: bei neuen Mails ans Ende, bei Antworten vor das Zitat. */
export function withSignature(bodyHtml: string, signature: string): string {
  const sig = signatureHtml(signature);
  if (!sig) return bodyHtml;
  const quote = bodyHtml.indexOf("<hr>");
  if (quote < 0) return `<p><br></p><p><br></p>${sig}`;
  return `<p><br></p>${sig}<p><br></p>${bodyHtml.slice(quote)}`;
}

/** Signatur im Editor gegen die eines anderen Kontos tauschen (oder entfernen). */
export function swapSignature(editor: HTMLElement, signature: string) {
  const old = editor.querySelector("[data-signature]");
  const html = signatureHtml(signature);
  if (old) {
    if (html) old.outerHTML = html;
    else old.remove();
    return;
  }
  if (!html) return;
  const hr = Array.from(editor.children).find((c) => c.tagName === "HR");
  const tpl = document.createElement("template");
  tpl.innerHTML = html;
  if (hr) editor.insertBefore(tpl.content, hr);
  else editor.append(tpl.content);
}

export function initCompose(mode: ComposeMode, accounts: Account[], accountId: string, m: Message | null,
  signature: string | null = null, original: string | null = null): ComposeInit {
  const c = composeBase(mode, accounts, accountId, m, original);
  return signature ? { ...c, bodyHtml: withSignature(c.bodyHtml, signature) } : c;
}

function composeBase(mode: ComposeMode, accounts: Account[], accountId: string, m: Message | null, original: string | null): ComposeInit {
  const from = mode === "new" || !m ? null : replySender(accounts.find((a) => a.id === accountId), [...m.to, ...m.cc]);
  const base: ComposeInit = { accountId, from, to: "", cc: "", subject: "", bodyHtml: "<p><br></p>", inReplyTo: null, references: [] };
  if (mode === "new" || !m) return base;

  const own = new Set(accounts.flatMap(ownAddresses));
  const notOwn = (a: Address) => !own.has(a.email.toLowerCase());
  const unique = (l: Address[]) => l.filter((a, i) => l.findIndex((b) => b.email.toLowerCase() === a.email.toLowerCase()) === i);

  if (mode === "forward") {
    return { ...base, subject: prefixed("WG", m.summary.subject), bodyHtml: quoted(m, original) };
  }
  const replyTo = m.reply_to.length ? m.reply_to : [m.summary.from];
  let to = replyTo;
  let cc: Address[] = [];
  if (mode === "reply_all") {
    to = unique([...replyTo, ...m.to.filter(notOwn)]);
    cc = unique(m.cc.filter(notOwn)).filter((a) => !to.some((t) => t.email.toLowerCase() === a.email.toLowerCase()));
  }
  return {
    ...base,
    to: to.map(formatAddress).join("; "),
    cc: cc.map(formatAddress).join("; "),
    subject: prefixed("AW", m.summary.subject),
    bodyHtml: quoted(m, original),
    inReplyTo: m.message_id,
    references: m.references,
  };
}

/** Klartext aus dem Editor-HTML; Zitate werden mit „> “ eingerückt. */
export function htmlToText(root: Node): string {
  const conv = (node: Node): string => {
    if (node.nodeType === Node.TEXT_NODE) return (node.textContent ?? "").replace(/\u00a0/g, " ");
    if (!(node instanceof HTMLElement)) return "";
    const inner = () => Array.from(node.childNodes).map(conv).join("");
    const quote = () => "\n" + inner().trim().split("\n").map((l) => (l.trim() ? `> ${l.trimEnd()}` : ">")).join("\n").replace(/(?:>\n){2,}/g, ">\n") + "\n";
    if (node.classList.contains("quote-original")) return quote();
    switch (node.tagName) {
      case "BR":
        return "\n";
      case "HR":
        return "\n-----\n";
      case "LI":
        return `\n• ${inner().trim()}\n`;
      case "BLOCKQUOTE":
        return quote();
      case "TR":
        return `\n${Array.from(node.children).map((c) => conv(c).trim()).filter(Boolean).join("  ")}\n`;
      case "A": {
        const text = inner();
        const href = node.getAttribute("href");
        return href && href !== text && !href.startsWith("mailto:") ? `${text} (${href})` : text;
      }
      default:
        return /^(P|DIV|UL|OL|H[1-6])$/.test(node.tagName) ? `\n${inner()}\n` : inner();
    }
  };
  return Array.from(root.childNodes).map(conv).join("").replace(/[ \t]+\n/g, "\n").replace(/\n{3,}/g, "\n\n").trim() + "\n";
}

export function buildDraft(init: ComposeInit, to: string, cc: string, bcc: string, subject: string, editor: HTMLElement,
  attachments: OutgoingAttachment[] = [], importance: Importance = "normal", from: string | null = null): { draft: Draft; bad: string[] } {
  const t = parseAddresses(to), c = parseAddresses(cc), b = parseAddresses(bcc);
  const html = `<!doctype html><html><body style="font-family: Segoe UI, Arial, sans-serif; font-size: 11pt">${restoreImages(editor.innerHTML)}</body></html>`;
  return {
    draft: {
      from, to: t.ok, cc: c.ok, bcc: b.ok, subject, text: htmlToText(editor), html,
      in_reply_to: init.inReplyTo, references: init.references, attachments, importance,
    },
    bad: [...t.bad, ...c.bad, ...b.bad],
  };
}

/** Teilt „Name <a@b.de>, c@d.de; …“ in einzelne Einträge (Kommas in Anführungszeichen bleiben). */
export function splitAddresses(input: string): string[] {
  return (input.match(/("[^"]*"|[^,;])+/g) ?? []).map((p) => p.trim()).filter(Boolean);
}

/** `sent`: so viele Mails gingen vom gewählten Absenderkonto an diese Adresse, `last`: wann zuletzt. */
export interface Suggestion { name: string | null; email: string; count: number; sent?: number; last?: number }

/**
 * Vorschläge fürs Empfängerfeld: Treffer im Namen oder in der Adresse, Wortanfänge
 * zuerst, dann Adressen, an die das Absenderkonto schon geschrieben hat, dann nach
 * Häufigkeit. Ohne Eingabe kommt der Empfänger-Verlauf des Kontos, zuletzt
 * angeschriebene zuerst. Schon eingetragene Adressen fallen weg.
 */
export function suggestAddresses(query: string, pool: Suggestion[], exclude: string[] = [], limit = 8): Suggestion[] {
  const q = query.trim().toLowerCase();
  const skip = new Set(exclude.map((e) => e.toLowerCase()));
  const scored: { s: Suggestion; score: number }[] = [];
  const seen = new Set<string>();
  for (const s of pool) {
    const email = s.email.toLowerCase();
    if (skip.has(email) || seen.has(email)) continue;
    const name = (s.name ?? "").toLowerCase();
    let score = -1;
    if (!q) score = s.sent ? 0 : -1;
    else if (email.startsWith(q)) score = 3;
    else if (name.split(/[\s.,-]+/).some((w) => w.startsWith(q))) score = 3;
    else if (email.split(/[@.]/).some((w) => w.startsWith(q))) score = 2;
    else if (email.includes(q) || name.includes(q)) score = 1;
    if (score < 0) continue;
    seen.add(email);
    scored.push({ s, score });
  }
  return scored
    .sort((a, b) => b.score - a.score || (q ? 0 : (b.s.last ?? 0) - (a.s.last ?? 0)) || (b.s.sent ?? 0) - (a.s.sent ?? 0) || b.s.count - a.s.count)
    .slice(0, limit)
    .map((x) => x.s);
}

/**
 * Legt den Empfänger-Verlauf eines Kontos über die allgemeinen Vorschläge: gleiche
 * Adressen bekommen ihren `sent`-Zähler, neue kommen dazu.
 */
export function withSentHistory(pool: Suggestion[], sent: { name: string | null; email: string; count: number; last?: number }[]): Suggestion[] {
  const byMail = new Map(sent.map((s) => [s.email.toLowerCase(), s]));
  const out = pool.map((p) => {
    const h = byMail.get(p.email.toLowerCase());
    return h ? { ...p, name: p.name ?? h.name, sent: h.count, last: h.last } : { ...p, sent: undefined, last: undefined };
  });
  const known = new Set(pool.map((p) => p.email.toLowerCase()));
  for (const h of sent) if (!known.has(h.email.toLowerCase())) out.push({ name: h.name, email: h.email, count: h.count, sent: h.count, last: h.last });
  return out;
}

/** Schriften, die die Auswahl zeigt, wenn das System keine Liste liefert. */
export const FALLBACK_FONTS = ["Arial", "Calibri", "Courier New", "Georgia", "Tahoma", "Times New Roman", "Verdana"];
export const STANDARD_FONT = "Segoe UI, Arial, sans-serif";

/** Einträge der Schriftart-Auswahl: „Standard“ und dann die installierten Schriften. */
export function fontOptions(system: string[]): { label: string; value: string }[] {
  const names = system.length ? system : FALLBACK_FONTS;
  return [
    { label: "Standard", value: STANDARD_FONT },
    ...names.map((n) => ({ label: n, value: cssFamily(n) })),
  ];
}

/** Familienname als CSS-Wert: in Anführungszeichen, damit Leer- und Sonderzeichen passen. */
export function cssFamily(name: string): string {
  return `"${name.replace(/["\\]/g, "")}"`;
}

/**
 * Wörter, die auf einen Anhang hindeuten (wie die Anhang-Erinnerung in Thunderbird).
 * Ganze Wörter, ohne Rücksicht auf Groß- und Kleinschreibung; „Geldanlage“ zählt nicht.
 */
const ATTACH_WORDS = new RegExp(
  "(?<![\\p{L}\\p{N}])(" +
    [
      "anbei", "anhang", "anhänge", "anhängen", "anhängt", "angehängt", "angehaengt", "anlage", "anlagen",
      "angefügt", "beigefügt", "beigefügte[nrs]?", "beiliegend(e[nrs]?)?", "beigelegt", "mitgeschickt",
      "attached", "attachment", "attachments", "enclosed",
    ].join("|") +
    ")(?![\\p{L}\\p{N}])",
  "iu",
);

/** Das gefundene Anhang-Wort im Text oder null. */
export function attachmentWord(text: string): string | null {
  return text.match(ATTACH_WORDS)?.[0] ?? null;
}

/**
 * Nur der selbst geschriebene Text: ohne zitierte Mail (Kopfzeile, Zitat und alles
 * nach der Trennlinie davor) und ohne Signatur. Sonst schlüge die Erinnerung bei
 * jeder Antwort an, deren Original „Anhang“ erwähnt.
 */
export function ownText(editor: HTMLElement): string {
  const c = editor.cloneNode(true) as HTMLElement;
  const head = c.querySelector(".quote-head");
  if (head) {
    let n: ChildNode | null = head;
    const prev = head.previousElementSibling;
    if (prev?.tagName === "HR") prev.remove();
    while (n) {
      const next: ChildNode | null = n.nextSibling;
      n.remove();
      n = next;
    }
  }
  c.querySelectorAll("blockquote, [data-signature]").forEach((e) => e.remove());
  return c.textContent ?? "";
}

/** 16 Standardfarben für die Schriftfarbe: Grautöne, dann Farbkreis, dann dunkle Töne. */
export const TEXT_COLORS = [
  "#000000", "#5f6368", "#9aa0a6", "#ffffff",
  "#c50f1f", "#e8590c", "#f2c200", "#2f9e44",
  "#0b7a75", "#1971c2", "#3b5bdb", "#7048e8",
  "#ae3ec9", "#d6336c", "#8b5a2b", "#1b3a6b",
];
