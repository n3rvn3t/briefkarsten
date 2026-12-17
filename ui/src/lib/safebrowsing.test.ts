import { describe, expect, it, vi } from "vitest";

const calls: string[] = [];
let fail = false;
vi.mock("./api", () => ({
  checkLinkOnline: async (url: string) => {
    calls.push(url);
    if (fail) throw "offline";
    return /bad/.test(url) ? { state: "threat", threats: ["MALWARE"] } : { state: "clean" };
  },
}));

const { cached, checkable, verdict } = await import("./safebrowsing");

describe("safebrowsing", () => {
  it("prüft nur Webadressen", () => {
    expect(checkable("https://a.de/")).toBe(true);
    expect(checkable("HTTP://a.de/")).toBe(true);
    expect(checkable("mailto:a@b.de")).toBe(false);
    expect(checkable("javascript:alert(1)")).toBe(false);
  });

  it("teilt Überfahren und Klick dieselbe Abfrage", async () => {
    const a = verdict("https://bad.example/");
    const b = verdict("https://bad.example/");
    expect(await a).toEqual({ state: "threat", threats: ["MALWARE"] });
    expect(await b).toEqual(await a);
    expect(calls.filter((c) => c === "https://bad.example/")).toHaveLength(1);
    expect(cached("https://bad.example/")).toEqual({ state: "threat", threats: ["MALWARE"] });
  });

  it("speichert Fehler nicht zwischen", async () => {
    fail = true;
    expect((await verdict("https://good.example/")).state).toBe("error");
    expect(cached("https://good.example/")).toBeUndefined();
    fail = false;
    expect(await verdict("https://good.example/")).toEqual({ state: "clean" });
    expect(calls.filter((c) => c === "https://good.example/")).toHaveLength(2);
  });
});
