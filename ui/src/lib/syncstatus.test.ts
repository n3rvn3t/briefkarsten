import { describe, expect, it } from "vitest";
import { OFFLINE_NOTICE, kindLabel, noticeFor, onError, onOnline, onSync, syncOverall, type AcctSync } from "./syncstatus";

type Info = Record<string, AcctSync>;

describe("Statusanzeige", () => {
  it("grün, gelb beim Abgleich, wieder grün danach", () => {
    let i: Info = {};
    expect(syncOverall(["a"], i, [])).toBe("ok");
    i = onSync(i, "a", true);
    expect(syncOverall(["a"], i, [])).toBe("sync");
    i = onSync(i, "a", false, 1000);
    expect(syncOverall(["a"], i, [])).toBe("ok");
    expect(i.a.at).toBe(1000);
  });

  it("gelb, solange Ordner nachgeladen werden", () => {
    expect(syncOverall(["a"], {}, [{ account_id: "a", folder: "INBOX", done: 1, total: 9 }])).toBe("sync");
  });

  it("ein Fehler bleibt, bis der Server wieder antwortet", () => {
    let i = onSync({}, "a", true);
    i = onError(i, { account_id: "a", message: "Server antwortet nicht (Zeitüberschreitung)", kind: "timeout" });
    i = onSync(i, "a", false);
    expect(syncOverall(["a", "b"], i, [])).toBe("error");
    expect(i.a.kind).toBe("timeout");
    // Ein weiterer Lauf allein macht nicht grün, erst eine Antwort des Servers.
    i = onSync(onSync(i, "a", true), "a", false);
    expect(syncOverall(["a"], i, [])).toBe("error");
    i = onOnline(i, "a", 2000);
    expect(syncOverall(["a"], i, [])).toBe("ok");
    expect(i.a.at).toBe(2000);
  });

  it("offline ist grau statt rot und endet mit der nächsten Antwort", () => {
    let i = onError({}, { account_id: "a", message: "Verbindung fehlgeschlagen: io", kind: "offline" });
    expect(syncOverall(["a"], i, [])).toBe("offline");
    expect(i.a.error).toBeNull();
    // Ein echter Fehler in einem anderen Konto hat Vorrang.
    i = onError(i, { account_id: "b", message: "Anmeldung abgelehnt", kind: "auth" });
    expect(syncOverall(["a", "b"], i, [])).toBe("error");
    i = onOnline(onOnline(i, "a"), "b");
    expect(syncOverall(["a", "b"], i, [])).toBe("ok");
  });

  it("ein einzelner Ordner färbt das Konto nicht rot", () => {
    let i = onSync({}, "a", true);
    i = onError(i, { account_id: "a", message: "Protokollfehler: no response", kind: "server", folder: "Archiv/2019" });
    i = onSync(i, "a", false);
    expect(syncOverall(["a"], i, [])).toBe("ok");
    expect(i.a.folders).toEqual({ "Archiv/2019": "Protokollfehler: no response" });
    // Der nächste volle Abgleich beginnt ohne alte Ordnerfehler.
    expect(onSync(i, "a", true).a.folders).toEqual({});
  });

  it("ohne Art gilt ein Fehler als allgemeiner Fehler", () => {
    const i = onError({}, { account_id: "a", message: "Senden fehlgeschlagen" });
    expect(syncOverall(["a"], i, [])).toBe("error");
    expect(i.a.kind).toBe("other");
  });

  it("entfernte Konten zählen nicht", () => {
    expect(syncOverall([], onError({}, { account_id: "weg", message: "x" }), [])).toBe("ok");
  });
});

describe("Meldungen", () => {
  it("offline nur einmal, solange kein Konto online war", () => {
    const e = { account_id: "a", message: "Verbindung fehlgeschlagen", kind: "offline" as const };
    expect(noticeFor({}, ["a", "b"], e)).toBe(OFFLINE_NOTICE);
    const i = onError({}, e);
    expect(noticeFor(i, ["a", "b"], e)).toBeNull();
    expect(noticeFor(i, ["a", "b"], { ...e, account_id: "b" })).toBeNull();
  });

  it("derselbe Fehler nicht bei jedem Abgleich erneut", () => {
    const e = { account_id: "a", message: "Anmeldung abgelehnt", kind: "auth" as const };
    expect(noticeFor({}, ["a"], e)).toBe("Anmeldung abgelehnt");
    let i = onError({}, e);
    expect(noticeFor(i, ["a"], e)).toBeNull();
    i = onOnline(i, "a");
    expect(noticeFor(i, ["a"], e)).toBe("Anmeldung abgelehnt");
  });

  it("Ordnerfehler ohne Meldung, „möglicherweise gesendet“ immer", () => {
    expect(noticeFor({}, ["a"], { account_id: "a", message: "x", kind: "server", folder: "Spam" })).toBeNull();
    const m = { account_id: "a", message: "Möglicherweise gesendet …", kind: "maybe_sent" as const };
    expect(noticeFor(onError({}, m), ["a"], m)).toBe(m.message);
  });

  it("Texte je Art", () => {
    expect(kindLabel("auth")).toBe("Anmeldung abgelehnt");
    expect(kindLabel("timeout")).toBe("Server antwortet nicht");
    expect(kindLabel(null)).toBe("Fehler");
  });
});
