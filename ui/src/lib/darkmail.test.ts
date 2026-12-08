// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { contrast, darkBg, darken, darkenAll, darkText, DARK_BASE, formatColor, isDark, parseColor, setDark, type Rgba } from "./darkmail";

const L = (c: Rgba) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

describe("Farben für den dunklen Modus", () => {
  it("liest berechnete Farben", () => {
    expect(parseColor("rgb(1, 2, 3)")).toEqual([1, 2, 3, 1]);
    expect(parseColor("rgba(1, 2, 3, 0.5)")).toEqual([1, 2, 3, 0.5]);
    expect(parseColor("rgb(1 2 3 / 50%)")).toEqual([1, 2, 3, 0.5]);
    expect(parseColor("transparent")).toEqual([0, 0, 0, 0]);
    expect(parseColor("red")).toBeNull();
    expect(formatColor([1.4, 2, 3, 1])).toBe("rgb(1, 2, 3)");
    expect(formatColor([1, 2, 3, 0.25])).toBe("rgba(1, 2, 3, 0.25)");
  });

  it("macht Weiß dunkel und Schwarz hell", () => {
    expect(L(darken([255, 255, 255, 1]))).toBeLessThan(45);
    expect(L(darken([0, 0, 0, 1]))).toBeGreaterThan(220);
  });

  it("behält den Farbton kräftiger Farben", () => {
    const red = darken([220, 20, 20, 1]);
    expect(red[0]).toBeGreaterThan(red[1] + 60);
    expect(red[0]).toBeGreaterThan(red[2] + 60);
    const blue = darken([0, 90, 200, 1]);
    expect(blue[2]).toBeGreaterThan(blue[0] + 60);
  });

  it("lässt Knöpfe in Markenfarbe und ihre helle Schrift stehen", () => {
    const button = darkBg([0, 120, 212, 1]);
    expect(button).toEqual([0, 120, 212, 1]);
    // Pastellkasten wird dunkel.
    expect(L(darkBg([255, 243, 205, 1]))).toBeLessThan(70);
    expect(darkText([255, 255, 255, 1], button)).toEqual([255, 255, 255, 1]);
    // Schwarzer Text ohne eigenen Hintergrund wird hell.
    const t = darkText([0, 0, 0, 1], DARK_BASE);
    expect(contrast(t, DARK_BASE)).toBeGreaterThan(7);
  });

  it("dunkelt Farbverläufe ab", () => {
    expect(darkenAll("linear-gradient(rgb(255, 255, 255), rgb(0, 0, 0))")).not.toContain("rgb(255, 255, 255)");
  });
});

describe("Mail abdunkeln", () => {
  function doc(body: string) {
    const f = document.createElement("iframe");
    document.body.appendChild(f);
    const d = f.contentDocument!;
    d.body.innerHTML = body;
    return d;
  }

  it("ändert Text und Hintergrund, aber keine Bilder, und nimmt alles zurück", () => {
    const d = doc(`<div id="box" style="background-color: #ffffff; color: #000000; padding: 2px">Text
      <img id="logo" src="data:image/png;base64,AA==" style="background-color: #ff0000"></div>
      <div id="photo" style="background-image: url(data:image/png;base64,AA==)"><span id="on" style="color: #ffffff">Hallo</span></div>`);
    setDark(d, true);
    expect(isDark(d)).toBe(true);
    const box = d.getElementById("box")!;
    expect(L(parseColor(box.style.getPropertyValue("background-color"))!)).toBeLessThan(45);
    expect(box.style.getPropertyPriority("background-color")).toBe("important");
    expect(L(parseColor(box.style.getPropertyValue("color"))!)).toBeGreaterThan(200);
    expect(box.style.getPropertyValue("padding")).toBe("2px");
    // Bild und Text auf einem Hintergrundbild bleiben unverändert.
    expect(d.getElementById("logo")!.style.getPropertyValue("background-color")).toBe("rgb(255, 0, 0)");
    expect(d.getElementById("on")!.style.getPropertyValue("color")).toBe("rgb(255, 255, 255)");

    // Andere Inline-Stile (etwa der Zoom) überstehen das Zurücknehmen.
    d.documentElement.style.setProperty("zoom", "1.2");
    setDark(d, false);
    expect(isDark(d)).toBe(false);
    expect(box.style.getPropertyValue("background-color")).toBe("rgb(255, 255, 255)");
    expect(box.style.getPropertyPriority("background-color")).toBe("");
    expect(box.style.getPropertyValue("color")).toBe("rgb(0, 0, 0)");
    expect(d.documentElement.style.getPropertyValue("zoom")).toBe("1.2");
    expect(d.documentElement.classList.contains("bk-dark")).toBe(false);
  });
});

describe("Lesbarkeit", () => {
  it("hebt zu dunkle Schrift auf Mindestkontrast an und behält den Farbton", () => {
    const red = darkText([229, 0, 18, 1], DARK_BASE);
    expect(contrast(red, DARK_BASE)).toBeGreaterThanOrEqual(4.5);
    expect(red[0]).toBeGreaterThan(red[1] + 40);
  });
});
