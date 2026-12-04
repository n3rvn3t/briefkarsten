import { describe, expect, it } from "vitest";
import { onError, onSync, syncOverall } from "./syncstatus";

describe("Statusanzeige", () => {
  it("grün, gelb beim Abgleich, wieder grün danach", () => {
    let i = {};
    expect(syncOverall(["a"], i, [])).toBe("ok");
    i = onSync(i, "a", true);
    expect(syncOverall(["a"], i, [])).toBe("sync");
    i = onSync(i, "a", false, 1000);
    expect(syncOverall(["a"], i, [])).toBe("ok");
    expect((i as Record<string, { at: number }>).a.at).toBe(1000);
  });

  it("gelb, solange Ordner nachgeladen werden", () => {
    expect(syncOverall(["a"], {}, [{ account_id: "a", folder: "INBOX", done: 1, total: 9 }])).toBe("sync");
  });

  it("Fehler im Lauf bleibt rot, der nächste fehlerfreie Abgleich macht wieder grün", () => {
    let i = onSync({}, "a", true);
    i = onError(i, "a", "keine Verbindung");
    i = onSync(i, "a", false);
    expect(syncOverall(["a", "b"], i, [])).toBe("error");
    expect(i.a.error).toBe("keine Verbindung");
    i = onSync(i, "a", true);
    expect(syncOverall(["a"], i, [])).toBe("error");
    i = onSync(i, "a", false);
    expect(syncOverall(["a"], i, [])).toBe("ok");
  });

  it("Fehler außerhalb eines Abgleichs zeigt rot bis zum nächsten Abgleich", () => {
    let i = onError({}, "a", "Senden fehlgeschlagen");
    expect(syncOverall(["a"], i, [])).toBe("error");
    i = onSync(onSync(i, "a", true), "a", false);
    expect(syncOverall(["a"], i, [])).toBe("ok");
  });

  it("entfernte Konten zählen nicht", () => {
    expect(syncOverall([], onError({}, "weg", "x"), [])).toBe("ok");
  });
});
