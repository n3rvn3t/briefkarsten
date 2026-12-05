import { describe, expect, it } from "vitest";
import { mailKey, toggleLight } from "./mailtheme";

const msg = (message_id: string | null) => ({ message_id, summary: { account_id: "a", folder: "INBOX", id: "7" } });

describe("Mail einzeln hell", () => {
  it("merkt Mails über die Message-ID, sonst über Konto, Ordner und Nummer", () => {
    expect(mailKey(msg("<x@y>"))).toBe("<x@y>");
    expect(mailKey(msg(null))).toBe("a\u0000INBOX\u00007");
    expect(mailKey(msg("  "))).toBe("a\u0000INBOX\u00007");
  });

  it("schaltet ein und wieder aus", () => {
    const on = toggleLight([], "m1");
    expect(on).toEqual(["m1"]);
    expect(toggleLight(on, "m1")).toEqual([]);
  });

  it("vergisst die ältesten Einträge über der Grenze", () => {
    expect(toggleLight(["a", "b", "c"], "d", 3)).toEqual(["b", "c", "d"]);
  });
});
