import { describe, expect, it } from "vitest";
import { baseSubject, groupMessages, sortMessages } from "./sort";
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
