import { describe, expect, it } from "vitest";
import { baseSubject, groupMessages, sortMessages, threadKey, threadMessages, quickFilter, categoryFilter } from "./sort";
import type { MessageSummary } from "./types";

const m = (id: string, date: string, from: string, subject: string, extra: Partial<MessageSummary> = {}): MessageSummary => ({
  id, account_id: "a", folder: "INBOX", from: { name: from, email: `${id}@x.de` }, subject, preview: "", date,
  seen: true, flagged: false, has_attachments: false, avatar: null as never, ...extra,
});

const list = [
  m("1", "2026-11-03T10:00:00Z", "berta", "AW: Zeugnis"),
  m("2", "2026-11-05T10:00:00Z", "Anna", "Rechnung", { seen: false }),
  m("3", "2026-11-04T10:00:00Z", "Ärger GmbH", "Angebot", { flagged: true, has_attachments: true }),
  m("4", "2026-11-01T10:00:00Z", "anna", "Re: Re: Ausflug"),
];
const ids = (l: MessageSummary[]) => l.map((x) => x.id).join("");

describe("Sortierung", () => {
  it("nach Datum", () => {
    expect(ids(sortMessages(list, "date", false))).toBe("2314");
    expect(ids(sortMessages(list, "date", true))).toBe("4132");
  });
  it("nach Absender ohne Groß/Klein und Umlaute, Gleichstand neueste zuerst", () => {
    expect(ids(sortMessages(list, "from", true))).toBe("2431");
  });
  it("Betreff ohne Antwortpräfixe", () => {
    expect(baseSubject("AW: WG: Re[2]: Hallo")).toBe("Hallo");
    expect(ids(sortMessages(list, "subject", true))).toBe("3421");
  });
  it("Ungelesen und Gekennzeichnet oben", () => {
    expect(sortMessages(list, "unread", false)[0].id).toBe("2");
    expect(sortMessages(list, "flagged", false)[0].id).toBe("3");
    expect(sortMessages(list, "attachments", true).at(-1)!.id).toBe("3");
  });
  it("gruppiert nach Absender und Buchstabe", () => {
    const g = groupMessages(sortMessages(list, "from", true), "from", () => "");
    expect(g.map((x) => x.items.length)).toEqual([2, 1, 1]);
    const s = groupMessages(sortMessages(list, "subject", true), "subject", () => "");
    expect(s.map((x) => x.label)).toEqual(["A", "R", "Z"]);
  });
});

describe("Unterhaltungen", () => {
  const mk = (id: string, subject: string, date: string, seen = true, folder = "INBOX") =>
    ({ id, account_id: "a", folder, subject, date, seen, from: { name: null, email: "x@y.de" }, preview: "", flagged: false, has_attachments: false }) as unknown as MessageSummary;
  const k = (m: MessageSummary) => m.id;
  const list = [
    mk("5", "AW: Angebot", "2024-03-05"),
    mk("4", "Urlaub", "2024-03-04", false),
    mk("3", "Re: angebot", "2024-03-03", false),
    mk("2", "", "2024-03-02"),
    mk("1", "Angebot", "2024-03-01", true, "Sent"),
    mk("0", "", "2024-03-00"),
  ];

  it("fasst gleiche Betreffe im selben Ordner zusammen", () => {
    const { list: shown, info } = threadMessages(list, new Set(), k);
    expect(shown.map((m) => m.id)).toEqual(["5", "4", "2", "1", "0"]);
    expect(info.get("5")).toMatchObject({ count: 2, unread: 1, child: false });
    expect(info.get("3")).toMatchObject({ child: true });
    expect(info.get("1")!.count).toBe(1);
  });

  it("zeigt aufgeklappte Unterhaltungen unter dem Kopf", () => {
    const t = threadKey(list[0]);
    const { list: shown } = threadMessages(list, new Set([t]), k);
    expect(shown.map((m) => m.id)).toEqual(["5", "3", "4", "2", "1", "0"]);
  });
});

describe("Gruppen mit Unterhaltungen", () => {
  it("ordnet Antworten unter dem Kopf ein, auch wenn sie älter sind", () => {
    const mk = (id: string, subject: string, date: string) =>
      ({ id, account_id: "a", folder: "INBOX", subject, date, seen: true, from: { name: null, email: "x@y.de" }, preview: "", flagged: false, has_attachments: false }) as unknown as MessageSummary;
    const list = [mk("3", "AW: A", "2024-03-05T10:00:00Z"), mk("2", "B", "2024-03-04T10:00:00Z"), mk("1", "A", "2024-03-01T10:00:00Z")];
    const { list: shown, info } = threadMessages(list, new Set([threadKey(list[0])]), (m) => m.id);
    const groups = groupMessages(shown, "date", (d) => d.toISOString().slice(0, 10), (m) => info.get(m.id)!.head);
    expect(groups.map((g) => [g.label, g.items.map((m) => m.id)])).toEqual([["2024-03-05", ["3", "1"]], ["2024-03-04", ["2"]]]);
  });
});

describe("Schnell- und Kategorienfilter", () => {
  const mk = (id: string, seen: boolean, flagged: boolean, keywords: string[] = []) =>
    ({ id, seen, flagged, keywords }) as unknown as MessageSummary;
  const list = [mk("a", true, false, ["$label1"]), mk("b", false, true, ["$Label2"]), mk("c", false, false)];
  it("filtert nach Ungelesen und Markiert", () => {
    expect(quickFilter(list, "all").map((m) => m.id)).toEqual(["a", "b", "c"]);
    expect(quickFilter(list, "unread").map((m) => m.id)).toEqual(["b", "c"]);
    expect(quickFilter(list, "flagged").map((m) => m.id)).toEqual(["b"]);
  });
  it("zeigt Mails mit einer der gewählten Kategorien", () => {
    expect(categoryFilter(list, []).length).toBe(3);
    expect(categoryFilter(list, ["$label2"]).map((m) => m.id)).toEqual(["b"]);
    expect(categoryFilter(list, ["$label1", "$label2"]).map((m) => m.id)).toEqual(["a", "b"]);
  });
});
