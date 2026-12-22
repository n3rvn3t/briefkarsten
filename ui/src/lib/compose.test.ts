// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { buildDraft, hasBlockedImages, attachmentWord, ownText, withSentHistory, htmlToText, initCompose, parseAddresses, splitAddresses, suggestAddresses, swapSignature, fontOptions, cssFamily, FALLBACK_FONTS } from "./compose";
import type { Account, Message } from "./types";

const me: Account = {
  id: "a1", display_name: "Tobi", email: "tobi@example.org",
  incoming: { protocol: "imap", host: "x", port: 993, security: "tls" },
  outgoing: { host: "x", port: 587, security: "start_tls" },
  auth: { kind: "password", username: "tobi@example.org" },
};

const msg: Message = {
  summary: {
    id: "1", account_id: "a1", folder: "INBOX", from: { name: "Anna", email: "anna@firma.de" },
    subject: "AW: Treffen", preview: "", date: "2026-11-30T09:00:00Z", seen: true, flagged: false,
    has_attachments: false, avatar: { kind: "initials", text: "A", color: "#000" },
  },
  to: [{ name: "Tobi", email: "TOBI@example.org" }, { name: null, email: "bernd@firma.de" }],
  cc: [{ name: null, email: "chef@firma.de" }, { name: null, email: "anna@firma.de" }],
  reply_to: [],
  text_body: "Hallo <Tobi>,\nwie wäre Donnerstag?",
  html: null, blocked_remote: false, attachments: [],
  message_id: "abc@firma.de",
  references: ["r1@x"],
};

describe("parseAddresses", () => {
  it("liest Namen, Kommas in Anführungszeichen und Trenner", () => {
    const r = parseAddresses('"Müller, Anna" <anna@firma.de>; bernd@firma.de, kaputt');
    expect(r.ok).toEqual([{ name: "Müller, Anna", email: "anna@firma.de" }, { name: null, email: "bernd@firma.de" }]);
    expect(r.bad).toEqual(["kaputt"]);
  });
});

describe("initCompose", () => {
  it("Allen antworten ohne eigene Adresse und ohne Doppelte", () => {
    const c = initCompose("reply_all", [me], "a1", msg);
    expect(c.to).toBe("Anna <anna@firma.de>; bernd@firma.de");
    expect(c.cc).toBe("chef@firma.de");
    expect(c.subject).toBe("AW: Treffen");
    expect(c.inReplyTo).toBe("abc@firma.de");
    expect(c.bodyHtml).toContain("Hallo &lt;Tobi&gt;,<br>");
  });

  it("Weitere eigene Adressen zählen als eigene und werden zum Absender", () => {
    const alias = { ...me, aliases: [{ name: null, email: "bernd@firma.de" }] };
    const direct = { ...msg, to: [{ name: null, email: "Bernd@firma.de" }], cc: [] };
    const c = initCompose("reply_all", [alias], "a1", direct);
    expect(c.to).toBe("Anna <anna@firma.de>");
    expect(c.from).toBe("bernd@firma.de");
    expect(initCompose("new", [alias], "a1", direct).from).toBeNull();
    const editor = document.createElement("div");
    expect(buildDraft(c, c.to, "", "", "S", editor, [], "normal", c.from).draft.from).toBe("bernd@firma.de");
    expect(buildDraft(c, c.to, "", "", "S", editor).draft.from).toBeNull();
  });

  it("Weiterleiten ohne Empfänger und mit WG", () => {
    const c = initCompose("forward", [me], "a1", msg);
    expect(c.to).toBe("");
    expect(c.subject).toBe("WG: Treffen");
    expect(c.inReplyTo).toBeNull();
  });
});

describe("htmlToText", () => {
  it("rückt Zitate ein und behält Absätze", () => {
    const div = document.createElement("div");
    div.innerHTML = '<p>Danke&nbsp;<b>dir</b>!</p><ul><li>eins</li></ul><p><a href="https://x.de">Link</a></p><blockquote>Zeile 1<br>Zeile 2</blockquote>';
    expect(htmlToText(div)).toBe("Danke dir!\n\n• eins\n\nLink (https://x.de)\n\n> Zeile 1\n> Zeile 2\n");
  });
});

describe("Signaturen", () => {
  it("steht bei neuen Mails am Ende und bei Antworten vor dem Zitat", () => {
    const neu = initCompose("new", [me], "a1", null, "Viele Grüße\nTobi <T>");
    expect(neu.bodyHtml).toBe('<p><br></p><p><br></p><div data-signature="1">Viele Grüße<br>Tobi &lt;T&gt;</div>');
    const re = initCompose("reply", [me], "a1", msg, "Gruß");
    expect(re.bodyHtml.indexOf("data-signature")).toBeLessThan(re.bodyHtml.indexOf("<hr>"));
    expect(initCompose("reply", [me], "a1", msg, "  ").bodyHtml).toBe(initCompose("reply", [me], "a1", msg).bodyHtml);
  });

  it("wird beim Kontowechsel getauscht, entfernt oder vor dem Zitat eingefügt", () => {
    const ed = document.createElement("div");
    ed.innerHTML = initCompose("reply", [me], "a1", msg, "Alt").bodyHtml;
    swapSignature(ed, "Neu");
    expect(ed.querySelectorAll("[data-signature]").length).toBe(1);
    expect(ed.querySelector("[data-signature]")!.textContent).toBe("Neu");
    swapSignature(ed, "");
    expect(ed.querySelector("[data-signature]")).toBeNull();
    swapSignature(ed, "Wieder da");
    expect(ed.querySelector("[data-signature]")!.nextElementSibling!.tagName).toBe("HR");
  });
});

describe("Empfänger-Chips", () => {
  it("teilt an Komma und Semikolon, Kommas im Namen bleiben", () => {
    expect(splitAddresses('a@b.de, "Müller, Anna" <anna@x.de>; c@d.de ;')).toEqual(["a@b.de", '"Müller, Anna" <anna@x.de>', "c@d.de"]);
  });

  it("schlägt Wortanfänge zuerst vor, dann nach Häufigkeit, ohne schon Eingetragene", () => {
    const pool = [
      { name: "Max Mustermann", email: "max@web.de", count: 2 },
      { name: "Anna Müller", email: "anna.mueller@example.net", count: 12 },
      { name: null, email: "info@maxpower.de", count: 50 },
      { name: "Tom", email: "tom@firma.de", count: 1 },
    ];
    expect(suggestAddresses("m", pool).map((s) => s.email)).toEqual(["anna.mueller@example.net", "max@web.de", "info@maxpower.de", "tom@firma.de"]);
    expect(suggestAddresses("max", pool, ["max@web.de"]).map((s) => s.email)).toEqual(["info@maxpower.de"]);
    expect(suggestAddresses("firma", pool).map((s) => s.email)).toEqual(["tom@firma.de"]);
    expect(suggestAddresses("  ", pool)).toEqual([]);
  });

  it("zieht den Empfänger-Verlauf des Absenderkontos vor und zeigt ihn ohne Eingabe", () => {
    const base = [
      { name: "Max Mustermann", email: "max@web.de", count: 40 },
      { name: "Mia", email: "mia@web.de", count: 2 },
    ];
    const pool = withSentHistory(base, [
      { name: null, email: "MIA@web.de", count: 3 },
      { name: "Moritz", email: "moritz@firma.de", count: 1 },
    ]);
    expect(pool.find((p) => p.email === "mia@web.de")?.sent).toBe(3);
    expect(suggestAddresses("m", pool).map((s) => s.email)).toEqual(["mia@web.de", "moritz@firma.de", "max@web.de"]);
    expect(suggestAddresses("", pool).map((s) => s.email)).toEqual(["mia@web.de", "moritz@firma.de"]);
    expect(suggestAddresses("", base)).toEqual([]);
    // Ohne Eingabe zählt, wem man zuletzt geschrieben hat; beim Tippen weiter die Häufigkeit.
    const recent = withSentHistory(base, [
      { name: null, email: "mia@web.de", count: 30, last: 100 },
      { name: "Moritz", email: "moritz@firma.de", count: 1, last: 200 },
    ]);
    expect(suggestAddresses("", recent).map((s) => s.email)).toEqual(["moritz@firma.de", "mia@web.de"]);
    expect(suggestAddresses("m", recent)[0].email).toBe("mia@web.de");
    // Anderes Konto ohne Verlauf: Zähler verschwinden wieder.
    expect(withSentHistory(pool, []).every((p) => !p.sent)).toBe(true);
  });
});

describe("Schriftart-Auswahl", () => {
  it("zeigt Standard und dann die Systemschriften", () => {
    const o = fontOptions(["Bahnschrift", "Segoe Print"]);
    expect(o.map((x) => x.label)).toEqual(["Standard", "Bahnschrift", "Segoe Print"]);
    expect(o[2].value).toBe('"Segoe Print"');
  });
  it("nimmt die Ersatzliste, wenn das System nichts liefert", () => {
    expect(fontOptions([]).slice(1).map((x) => x.label)).toEqual(FALLBACK_FONTS);
  });
  it("entfernt Anführungszeichen aus Namen", () => {
    expect(cssFamily('Bad"Font\\')).toBe('"BadFont"');
  });
});

describe("Anhang-Erinnerung", () => {
  it("erkennt typische Wörter, aber keine Wortteile", () => {
    expect(attachmentWord("Hallo, anbei die Rechnung.")).toBe("anbei");
    expect(attachmentWord("Siehe ANHANG")).toBe("ANHANG");
    expect(attachmentWord("Ich habe dir das PDF angehängt")).toBe("angehängt");
    expect(attachmentWord("Die Unterlagen sind beigefügt.")).toBe("beigefügt");
    expect(attachmentWord("Details in der Anlage")).toBe("Anlage");
    expect(attachmentWord("Please find the file attached")).toBe("attached");
    expect(attachmentWord("Eine gute Geldanlage und ein Anhänger")).toBeNull();
    expect(attachmentWord("Bis morgen!")).toBeNull();
  });

  it("prüft nur den eigenen Text, nicht Zitat und Signatur", () => {
    const ed = document.createElement("div");
    ed.innerHTML = '<p>Danke dir!</p><div data-signature="1">Anlage: keine</div><hr><div class="quote-head">Am Montag schrieb Anna:</div><blockquote>Anbei das PDF</blockquote>';
    expect(ownText(ed).trim()).toBe("Danke dir!");
    expect(attachmentWord(ownText(ed))).toBeNull();
    ed.insertAdjacentHTML("afterbegin", "<p>Anbei meine Antwort.</p>");
    expect(attachmentWord(ownText(ed))).toBe("Anbei");
  });
});

describe("Wichtigkeit", () => {
  it("geht in den Entwurf und kommt aus einem gespeicherten Entwurf zurück", async () => {
    const { buildDraft, initFromDraft } = await import("./compose");
    const ed = document.createElement("div");
    ed.innerHTML = "<p>Hallo</p>";
    const init = { accountId: "a1", to: "", cc: "", subject: "x", bodyHtml: "", inReplyTo: null, references: [] };
    expect(buildDraft(init, "a@b.de", "", "", "x", ed, [], "high").draft.importance).toBe("high");
    expect(buildDraft(init, "a@b.de", "", "", "x", ed).draft.importance).toBe("normal");
    const m = { summary: { account_id: "a1", folder: "Drafts", id: "1", subject: "x", importance: "low" }, to: [], cc: [], references: [], text_body: "t", draft: null } as unknown as Message;
    expect(initFromDraft(m).importance).toBe("low");
    // Ein weiterbearbeiteter Entwurf bleibt eine Antwort auf dieselbe Mail.
    expect(initFromDraft(m).inReplyTo).toBeNull();
    expect(initFromDraft({ ...m, references: ["r1@x", "r2@x"] }).inReplyTo).toBe("r2@x");
  });
});

describe("Antworten im Originalformat", () => {
  const original = '<table style="color:#fff"><tr><td>Rechnung</td></tr></table><img src="blockiert:https://bild.example/a.png">';

  it("übernimmt Gestaltung und Kopf der Originalmail", () => {
    const c = initCompose("reply", [me], "a1", msg, undefined, original);
    expect(c.bodyHtml).toContain(`<div class="quote-original">${original}</div>`);
    expect(c.bodyHtml).toContain("quote-head");
    expect(c.bodyHtml).not.toContain("<blockquote>");
  });

  it("zitiert ohne HTML-Teil weiter den Text", () => {
    expect(initCompose("forward", [me], "a1", msg).bodyHtml).toContain("<blockquote>");
  });

  it("schickt gesperrte Bilder mit ihrer echten Adresse", () => {
    const c = initCompose("forward", [me], "a1", msg, undefined, original);
    expect(hasBlockedImages(c.bodyHtml)).toBe(true);
    const ed = document.createElement("div");
    ed.innerHTML = c.bodyHtml;
    const { draft } = buildDraft(c, "x@y.de", "", "", "Betreff", ed, [], "normal");
    expect(draft.html).toContain('src="https://bild.example/a.png"');
    expect(draft.html).not.toContain("blockiert:");
    expect(draft.text).toContain("Rechnung");
  });
});
