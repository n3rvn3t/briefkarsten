import { describe, expect, it } from "vitest";
import { accountOptions, aliasOf, readSender, replySender, senderKey, senderOptions } from "./accounts";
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

describe("Weitere Absenderadressen", () => {
  const a = { ...acc("a", "Eva Muster", "eva@example.org"), aliases: [{ name: "Laden", email: "Info@example.org" }, { name: null, email: "eva@example.net" }] };
  const to = (...l: string[]) => l.map((email) => ({ name: null, email }));

  it("stehen im Feld „Von“ hinter der Kontoadresse", () => {
    expect(senderOptions([a]).map((o) => o.label)).toEqual(["Eva Muster <eva@example.org>", "Laden <Info@example.org>", "Eva Muster <eva@example.net>"]);
    expect(senderOptions([a, acc("b", "", "max@example.org")]).map((o) => o.hint)).toEqual([undefined, "eva@example.org", "eva@example.org", undefined]);
  });
  it("Schlüssel lässt sich wieder lesen", () => {
    expect(readSender(senderKey("a", "Info@example.org"))).toEqual({ accountId: "a", from: "Info@example.org" });
    expect(readSender(senderKey("a"))).toEqual({ accountId: "a", from: null });
  });
  it("Antwort kommt von der angeschriebenen Adresse", () => {
    expect(replySender(a, to("x@y.de", "info@EXAMPLE.org"))).toBe("Info@example.org");
    expect(replySender(a, to("info@example.org", "eva@example.org"))).toBeNull();
    expect(replySender(a, to("liste@y.de"))).toBeNull();
  });
  it("fremde oder entfernte Adressen fallen auf das Konto zurück", () => {
    expect(aliasOf(a, "weg@example.org")).toBeNull();
    expect(aliasOf(a, "eva@example.org")).toBeNull();
    expect(aliasOf(undefined, "info@example.org")).toBeNull();
  });
});
