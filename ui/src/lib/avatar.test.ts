import { describe, expect, it } from "vitest";
import { avatarFor, baseDomain, colorFor, fillsCircle, initials, isDarkLogo } from "./avatar";

// Gleiche Fälle wie in crates/avatar/src/lib.rs, damit Oberfläche und Backend übereinstimmen.
describe("Avatare für Adressen", () => {
  it("Initialen aus Name oder Adresse", () => {
    expect(initials("Anna Müller", "x@y.de")).toBe("AM");
    expect(initials("Müller, Anna", "x@y.de")).toBe("MA");
    expect(initials(null, "max.mustermann@firma.de")).toBe("MM");
    expect(initials("", "info@firma.de")).toBe("I");
    expect(initials(null, "@x")).toBe("?");
  });

  it("Farben wie im Backend", () => {
    // Werte mit der Rust-Funktion color_for ermittelt.
    expect(colorFor("anna@firma.de")).toBe("#498205");
    expect(colorFor("Max.Mustermann@Example.com")).toBe("#ca5010");
    expect(colorFor("tobi@gmail.com")).toBe("#ca5010");
    expect(colorFor("jürgen@müller.de")).toBe("#038387");
  });

  it("Freemail bekommt Initialen, Firmen das Favicon der Hauptdomain", () => {
    expect(avatarFor("Tom", "tom@gmail.com").kind).toBe("initials");
    expect(avatarFor(null, "newsletter@news.github.com")).toEqual({
      kind: "favicon", domain: "github.com",
      fallback: { text: "N", color: colorFor("newsletter@news.github.com") },
    });
    expect(baseDomain("shop.example.co.uk")).toBe("example.co.uk");
  });
});

describe("Dunkle Logos erkennen", () => {
  const px = (...p: number[][]) => p.flat();
  it("schwarzes Symbol auf transparentem Grund ist dunkel", () => {
    expect(isDarkLogo(px([20, 20, 20, 255], [0, 0, 0, 0], [30, 30, 30, 255]))).toBe(true);
  });
  it("farbige und helle Logos sind nicht dunkel, leere Bilder auch nicht", () => {
    expect(isDarkLogo(px([229, 0, 18, 255], [255, 255, 255, 255]))).toBe(false);
    expect(isDarkLogo(px([255, 204, 0, 255]))).toBe(false);
    expect(isDarkLogo(px([0, 0, 0, 0]))).toBe(false);
  });
});

describe("Logo füllt den Kreis", () => {
  const img = (size: number, solid: (x: number, y: number) => boolean) => {
    const d: number[] = [];
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) d.push(200, 0, 0, solid(x, y) ? 255 : 0);
    return d;
  };
  const mid = 15.5;
  it("deckendes Quadrat und runde Plakette füllen aus", () => {
    expect(fillsCircle(img(32, () => true), 32)).toBe(true);
    expect(fillsCircle(img(32, (x, y) => Math.hypot(x - mid, y - mid) <= 15.5), 32)).toBe(true);
  });
  it("freigestelltes Logo und leeres Bild füllen nicht aus", () => {
    expect(fillsCircle(img(32, (x, y) => Math.hypot(x - mid, y - mid) <= 9), 32)).toBe(false);
    expect(fillsCircle(img(32, () => false), 32)).toBe(false);
  });
});
