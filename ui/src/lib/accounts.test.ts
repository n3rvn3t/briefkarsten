import { describe, expect, it } from "vitest";
import { accountOptions } from "./accounts";
import type { Account } from "./types";

const acc = (id: string, name: string, email: string, provider?: "google" | "microsoft"): Account => ({
  id, display_name: name, email,
  incoming: { protocol: "imap", host: `imap.${id}.de`, port: 993, security: "tls" },
  outgoing: { host: "smtp.de", port: 465, security: "tls" },
  auth: provider ? { kind: "o_auth2", provider, username: email } : { kind: "password", username: email },
});

describe("accountOptions", () => {
  it("zeigt die Adresse ohne Anzeigenamen nur einmal", () => {
    expect(accountOptions([acc("a", "eva@example.org", "eva@example.org"), acc("b", "Eva", "eva@example.com")])).toEqual([
      { value: "a", label: "eva@example.org", hint: undefined },
      { value: "b", label: "Eva <eva@example.com>", hint: undefined },
    ]);
  });
  it("nennt bei gleicher Adresse den Anbieter", () => {
    const o = accountOptions([acc("a", "", "eva@example.org", "microsoft"), acc("b", "", "Eva@example.org"), acc("c", "", "max@example.org")]);
    expect(o.map((x) => x.hint)).toEqual(["Microsoft", "imap.b.de", undefined]);
  });
});
