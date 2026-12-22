import { describe, expect, it } from "vitest";
import { addOperator, matches, parseDate, parseQuery, withLoaded } from "./search";
import type { MessageSummary } from "./types";

const m: MessageSummary = {
  id: "1", account_id: "a", folder: "INBOX",
  from: { name: "Anna Müller", email: "anna@firma.de" },
  subject: "Rechnung März", preview: "Im Anhang die Rechnung",
  date: new Date(2024, 2, 15, 10).toISOString(),
  seen: false, flagged: false, has_attachments: true,
  avatar: { kind: "initials", text: "AM", color: "#000" } as unknown as MessageSummary["avatar"],
  to: [{ name: null, email: "tobi@example.de" }],
};

describe("Suchoperatoren", () => {
  it("liest Operatoren, Anführungszeichen und Ausschlüsse", () => {
    const q = parseQuery('from:anna subject:"Rechnung März" has:attachment is:unread after:2024-01-01 vor:31.03.2024 Angebot -spam');
    expect(q.from).toEqual(["anna"]);
    expect(q.subject).toEqual(["rechnung märz"]);
    expect([q.hasAttachment, q.unread, q.after, q.before]).toEqual([true, true, "2024-01-01", "2024-03-31"]);
    expect(q.words).toEqual(["angebot"]);
    expect(q.notWords).toEqual(["spam"]);
  });

  it("deutsche Schreibweisen und Rückfall auf Wörter", () => {
    const q = parseQuery("von:Tom an:anna betreff:urlaub hat:anhang ist:markiert ist:gelesen");
    expect([q.from[0], q.to[0], q.subject[0], q.hasAttachment, q.flagged, q.unread]).toEqual(["tom", "anna", "urlaub", true, true, false]);
    expect(parseQuery("http://x.de foo:bar nach:gestern is:komisch -").words).toEqual(["http://x.de", "foo:bar", "nach:gestern", "is:komisch", "-"]);
    expect(parseDate("1.2.24")).toBe("2024-02-01");
    expect(parseDate("1.2.99")).toBe("1999-02-01");
    expect(parseDate("31.02.2024")).toBeNull();
  });

  it("prüft Mails wie die Rust-Seite", () => {
    for (const yes of ["rechnung", "from:müller", "from:firma.de to:tobi", "has:attachment is:unread", "after:2024-03-15 before:2024-03-16", "-werbung", ""])
      expect(matches(parseQuery(yes), m), yes).toBe(true);
    for (const no of ["from:tobi", "is:read", "is:flagged", "before:2024-03-15", "after:2024-03-16", "-anhang", "subject:anhang"])
      expect(matches(parseQuery(no), m), no).toBe(false);
  });

  it("hängt Operatoren an", () => {
    expect(addOperator("", "from:")).toBe("from:");
    expect(addOperator("rechnung ", "has:attachment")).toBe("rechnung has:attachment ");
  });
});

describe("Treffer der Volltextsuche", () => {
  const m = (id: string, date: string, seen = false) => ({ id, date, seen }) as unknown as MessageSummary;
  it("sortiert nach Datum und nimmt bekannte Mails aus der Liste", () => {
    const known = m("1", "2026-12-01T00:00:00Z", true);
    const out = withLoaded([m("1", "2026-12-01T00:00:00Z"), m("2", "2026-12-05T00:00:00Z")], [known], (x) => x.id);
    expect(out.map((x) => x.id)).toEqual(["2", "1"]);
    expect(out[1]).toBe(known);
  });
});
