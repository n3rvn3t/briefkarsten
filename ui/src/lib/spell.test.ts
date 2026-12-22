// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
vi.mock("./api", () => ({
  spellCheck: vi.fn(async (l: string[]) => l.filter((w) => !["geht", "Hallo", "Haus"].includes(w))),
  spellLanguages: async () => ["de"],
}));
import { spellCheck } from "./api";
import { misspelled, runsOf, wordsIn } from "./spell";

describe("Rechtschreibprüfung", () => {
  it("findet Wörter mit ihren Stellen und lässt Adressen, Abkürzungen und Zahlen aus", () => {
    const t = "Hallo Anna, die DSGVO steht auf https://x.de/Foo und a.b@c.de, Nr. A4711, E-Mail an GitHub geht’s";
    expect(wordsIn(t).map((w) => w.word)).toEqual(["Hallo", "Anna", "die", "steht", "auf", "und", "Nr", "Mail", "an", "geht's"]);
    for (const w of wordsIn(t)) expect(t.slice(w.start, w.end).replace("’", "'")).toBe(w.word);
  });
  it("nimmt Formen mit Apostroph an und fragt jedes Wort nur einmal", async () => {
    expect([...(await misspelled(["Hallo", "geht's", "Hasu"]))]).toEqual(["Hasu"]);
    await misspelled(["Hallo", "Hasu"]);
    expect(spellCheck).toHaveBeenCalledTimes(1);
  });
  it("liest halb formatierte Wörter zusammen und überspringt Zitat und Signatur", () => {
    const d = document.createElement("div");
    d.innerHTML = `Ein H<b>aus</b><br>am<p>See</p><div data-signature="1">Grus</div><div class="quote-original"><p>Orginal</p></div>`;
    expect(runsOf(d).map((r) => r.text)).toEqual(["Ein Haus", "am", "See"]);
  });
});
