// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { printDocument, printHeader } from "./print";
import type { Message } from "./types";

const base: Message = {
  summary: {
    id: "1", account_id: "a1", folder: "INBOX", from: { name: "Anna <Chefin>", email: "anna@firma.de" },
    subject: "Angebot <script>", preview: "", date: "2026-11-30T09:00:00Z", seen: true, flagged: false,
    has_attachments: true, avatar: { kind: "initials", text: "A", color: "#000" },
  },
  to: [{ name: null, email: "tobi@example.org" }],
  cc: [],
  reply_to: [],
  text_body: "Hallo <b>Tobi</b>\nZeile 2",
  html: null,
  blocked_remote: false,
  attachments: [
    { part: 1, name: "angebot.pdf", mime: "application/pdf", size: 10, inline: false },
    { part: 2, name: "logo.png", mime: "image/png", size: 10, inline: true },
  ],
  message_id: null,
  references: [],
};

describe("printHeader", () => {
  it("escapes all fields and lists only real attachments", () => {
    const h = printHeader(base);
    expect(h).toContain("Angebot &lt;script&gt;");
    expect(h).toContain("Anna &lt;Chefin&gt; &lt;anna@firma.de&gt;");
    expect(h).toContain("angebot.pdf");
    expect(h).not.toContain("logo.png");
    expect(h).not.toContain("<script>");
    expect(h).not.toContain("Cc:");
  });
});

describe("printDocument", () => {
  it("wraps plain text in an escaped pre with a strict CSP", () => {
    const d = printDocument(base);
    expect(d).toContain("Content-Security-Policy");
    expect(d).toContain("default-src 'none'");
    expect(d).toContain("Hallo &lt;b&gt;Tobi&lt;/b&gt;\nZeile 2");
    expect(d.indexOf("bk-print-head")).toBeLessThan(d.indexOf("bk-print-text\">"));
  });

  it("keeps the CSP of the HTML mail and puts the header first", () => {
    const html = `<!DOCTYPE html><html><head><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:">`
      + `</head><body><p id="x">Inhalt</p></body></html>`;
    const d = printDocument({ ...base, html });
    const doc = new DOMParser().parseFromString(d, "text/html");
    expect(doc.querySelector("meta[http-equiv]")?.getAttribute("content")).toBe("default-src 'none'; img-src data:");
    expect(doc.body.firstElementChild?.className).toBe("bk-print-head");
    expect(doc.querySelector("#x")?.textContent).toBe("Inhalt");
    expect(doc.querySelectorAll("script").length).toBe(0);
    expect(doc.title).toBe("Angebot <script>");
  });
});
