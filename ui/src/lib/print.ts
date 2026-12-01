// Druckansicht einer Mail: Kopf (Von, An, Datum, Betreff, Anhänge) über dem
// Inhalt. Das Ergebnis läuft wie die Leseansicht in einem iframe ohne
// Skriptrechte; die CSP aus dem bereinigten Mail-Dokument bleibt erhalten.
// „Als PDF speichern“ bietet der Druckdialog des Systems an
// (Windows: „Microsoft Print to PDF“, Linux: „In Datei drucken“).
import { escapeHtml } from "./compose";
import type { Address, Message } from "./types";

const CSP = "default-src 'none'; style-src 'unsafe-inline'";

const STYLE = `
  @page { margin: 16mm 14mm; }
  .bk-print-head { font: 10.5pt/1.45 system-ui, "Segoe UI", sans-serif; color: #000; background: #fff;
    border-bottom: 1.5pt solid #000; padding: 0 0 8pt; margin: 0 0 12pt; }
  .bk-print-head h1 { font-size: 15pt; margin: 0 0 6pt; font-weight: 600; }
  .bk-print-head table { border-collapse: collapse; }
  .bk-print-head th { text-align: left; font-weight: 600; padding: 0 10pt 1pt 0; vertical-align: top; white-space: nowrap; }
  .bk-print-head td { padding: 0 0 1pt; }
  .bk-print-text { font: 10.5pt/1.5 system-ui, "Segoe UI", sans-serif; white-space: pre-wrap; overflow-wrap: anywhere; margin: 0; }
  @media print { a { color: inherit; } }
`;

const addr = (a: Address) => (a.name ? `${a.name} <${a.email}>` : a.email);

export function printHeader(m: Message, locale = "de-DE"): string {
  const rows: [string, string][] = [["Von", addr(m.summary.from)]];
  if (m.to.length) rows.push(["An", m.to.map(addr).join(", ")]);
  if (m.cc.length) rows.push(["Cc", m.cc.map(addr).join(", ")]);
  rows.push(["Datum", new Date(m.summary.date).toLocaleString(locale, { dateStyle: "full", timeStyle: "short" })]);
  const files = m.attachments.filter((a) => !a.inline).map((a) => a.name);
  if (files.length) rows.push(["Anhänge", files.join(", ")]);
  const body = rows.map(([k, v]) => `<tr><th>${k}:</th><td>${escapeHtml(v)}</td></tr>`).join("");
  return `<header class="bk-print-head"><h1>${escapeHtml(m.summary.subject || "(kein Betreff)")}</h1><table>${body}</table></header>`;
}

/** Vollständiges HTML-Dokument zum Drucken. */
export function printDocument(m: Message, locale = "de-DE"): string {
  const head = printHeader(m, locale);
  if (!m.html) {
    const text = `<pre class="bk-print-text">${escapeHtml(m.text_body ?? "")}</pre>`;
    return `<!DOCTYPE html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${CSP}">`
      + `<title>${escapeHtml(m.summary.subject)}</title><style>${STYLE}</style></head><body>${head}${text}</body></html>`;
  }
  // Das Mail-Dokument kommt bereinigt und mit CSP aus dem Backend; nur Kopf
  // und Druckstil kommen dazu. DOMParser führt dabei nichts aus.
  const doc = new DOMParser().parseFromString(m.html, "text/html");
  const style = doc.createElement("style");
  style.textContent = STYLE;
  doc.head.appendChild(style);
  const title = doc.createElement("title");
  title.textContent = m.summary.subject;
  doc.head.appendChild(title);
  const wrap = doc.createElement("div");
  wrap.innerHTML = head;
  doc.body.insertBefore(wrap.firstElementChild!, doc.body.firstChild);
  return "<!DOCTYPE html>" + doc.documentElement.outerHTML;
}

/** Druckt über ein unsichtbares iframe; der Systemdialog bietet auch PDF an. */
export function printMessage(m: Message): Promise<void> {
  return new Promise((resolve, reject) => {
    const frame = document.createElement("iframe");
    // Keine Skripte; „allow-modals“ erlaubt nur den Druckdialog.
    frame.setAttribute("sandbox", "allow-same-origin allow-modals");
    frame.setAttribute("aria-hidden", "true");
    frame.style.cssText = "position:fixed;right:0;bottom:0;width:0;height:0;border:0;visibility:hidden";
    frame.onload = () => {
      const win = frame.contentWindow;
      if (!win) {
        frame.remove();
        return reject(new Error("Druckansicht ließ sich nicht öffnen."));
      }
      // Aufräumen erst nach dem Dialog; manche WebViews kehren sofort zurück.
      let gone = false;
      const cleanup = () => { if (!gone) { gone = true; frame.remove(); } };
      win.addEventListener("afterprint", () => setTimeout(cleanup, 500));
      setTimeout(cleanup, 10 * 60_000);
      // Bilder kurz nachladen lassen, dann drucken.
      setTimeout(() => {
        try {
          win.focus();
          win.print();
          resolve();
        } catch (e) {
          cleanup();
          reject(e);
        }
      }, 150);
    };
    frame.srcdoc = printDocument(m);
    document.body.appendChild(frame);
  });
}
