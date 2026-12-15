// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { contrast, darkBg, darken, darkenAll, darkText, DARK_BASE, formatColor, hasLoadableUrl, isDark, parseColor, setDark, supportsDark, type Rgba } from "./darkmail";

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

  it("dunkelt jede Fläche ab, Knöpfe behalten ihren Farbton", () => {
    for (const c of [[0, 120, 212, 1], [255, 210, 0, 1], [252, 236, 185, 1], [255, 255, 255, 1], [225, 236, 248, 1]] as Rgba[]) {
      // Weiße Schrift ist auf jeder abgedunkelten Fläche gut lesbar.
      expect(contrast([255, 255, 255, 1], darkBg(c))).toBeGreaterThan(5.5);
    }
    const blue = darkBg([0, 120, 212, 1]);
    expect(blue[2]).toBeGreaterThan(blue[0] + 80);
    const yellow = darkBg([255, 210, 0, 1]);
    expect(yellow[0]).toBeGreaterThan(yellow[2] + 60);
    // Hellblauer Abschnitt bleibt erkennbar blau und heller als Grau.
    const section = darkBg([225, 236, 248, 1]);
    expect(section[2]).toBeGreaterThan(section[0] + 10);
    expect(L(section)).toBeGreaterThan(L(darkBg([240, 240, 240, 1])));
  });

  it("Schrift ist immer hell, auch Schwarz auf Gelb oder Weiß auf Blau", () => {
    for (const [text, bg] of [[[0, 0, 0, 1], [255, 210, 0, 1]], [[255, 255, 255, 1], [0, 120, 212, 1]], [[0, 0, 0, 1], [255, 255, 255, 1]], [[90, 90, 90, 1], [230, 238, 245, 1]]] as [Rgba, Rgba][]) {
      const b = darkBg(bg);
      const t = darkText(text, b);
      expect(L(t)).toBeGreaterThan(190);
      expect(contrast(t, b)).toBeGreaterThanOrEqual(7);
    }
    const t = darkText([0, 0, 0, 1], DARK_BASE);
    expect(contrast(t, DARK_BASE)).toBeGreaterThan(7);
  });

  it("nimmt dunkle Schrift, falls der Hintergrund am Ende doch hell ist", () => {
    const t = darkText([255, 255, 255, 1], [233, 233, 233, 1]);
    expect(contrast(t, [233, 233, 233, 1])).toBeGreaterThanOrEqual(4.5);
  });

  it("lässt rote Überschrift auf Schwarz rot, wenn sie groß genug ist", () => {
    const red: Rgba = [204, 0, 0, 1];
    expect(darkText(red, [0, 0, 0, 1], true)).toEqual(red);
    // Kleine Schrift in derselben Farbe wird für 7:1 aufgehellt.
    expect(contrast(darkText(red, [0, 0, 0, 1]), [0, 0, 0, 1])).toBeGreaterThanOrEqual(7);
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

  it("lässt schon dunkel gestaltete Mails unangetastet, nur der Seitenhintergrund wird durchsichtig", () => {
    const d = doc(`<p id="t" style="color: #eeeeee">Hallo</p>`);
    d.body.style.backgroundColor = "#111111";
    setDark(d, true);
    expect(isDark(d)).toBe(true);
    expect(d.getElementById("t")!.style.getPropertyValue("color")).toBe("rgb(238, 238, 238)");
    expect(d.getElementById("t")!.style.getPropertyPriority("color")).toBe("");
    // Kein abgesetzter Kasten, kein heller Streifen unter der Mail.
    expect(d.body.style.getPropertyValue("background-color")).toBe("transparent");
    expect(d.documentElement.style.getPropertyValue("color-scheme")).toBe("dark");
    setDark(d, false);
    expect(d.body.style.backgroundColor).toBe("rgb(17, 17, 17)");
    expect(d.documentElement.style.getPropertyValue("color-scheme")).toBe("");
  });

  it("dunkelt helle Inseln mit heller Schrift in einer dunklen Mail ab", () => {
    // Wie die Sicherheitsmail von Google: Die eigenen Regeln für den dunklen Modus machen die
    // Schrift hell, die Tabelle mit weißem Hintergrund bleibt aber weiß.
    const d = doc(`<table id="card" style="background-color: #ffffff"><tr><td>
      <h1 id="h" style="color: #e8eaed">Zugriff gewährt</h1><p id="g" style="color: #5f6368">Fußzeile</p></td></tr></table>
      <div id="logo" style="background-color: #ffffff; color: #111111">Claude</div>`);
    d.body.style.backgroundColor = "#202124";
    setDark(d, true);
    const card = d.getElementById("card")!;
    expect(L(parseColor(card.style.getPropertyValue("background-color"))!)).toBeLessThan(60);
    expect(L(parseColor(d.getElementById("h")!.style.getPropertyValue("color") || "rgb(232, 234, 237)")!)).toBeGreaterThan(200);
    // Dunkelgraue Schrift auf der jetzt dunklen Fläche wird hell.
    expect(L(parseColor(d.getElementById("g")!.style.getPropertyValue("color"))!)).toBeGreaterThan(180);
    // Ein heller Kasten mit lesbarer dunkler Schrift bleibt hell.
    expect(d.getElementById("logo")!.style.getPropertyValue("background-color")).toBe("rgb(255, 255, 255)");
    setDark(d, false);
    expect(card.style.getPropertyValue("background-color")).toBe("rgb(255, 255, 255)");
    expect(d.getElementById("g")!.style.getPropertyValue("color")).toBe("rgb(95, 99, 104)");
  });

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

describe("Produktfotos mit mix-blend-mode", () => {
  it("zeichnet sie normal auf ihrer ursprünglichen hellen Kachel und nimmt das zurück", () => {
    const f = document.createElement("iframe");
    document.body.appendChild(f);
    const d = f.contentDocument!;
    d.head.innerHTML = `<style>.p { mix-blend-mode: multiply }</style>`;
    d.body.innerHTML = `<div style="background-color: #f2f2f2"><img id="p" class="p" src="data:image/png;base64,AA=="><img id="n" src="data:image/png;base64,AA=="></div>`;
    setDark(d, true);
    const p = d.getElementById("p")!;
    expect(p.style.getPropertyValue("mix-blend-mode")).toBe("normal");
    expect(p.style.getPropertyValue("background-color")).toBe("rgb(242, 242, 242)");
    // Bilder ohne Mischmodus bleiben ganz unberührt.
    expect(d.getElementById("n")!.getAttribute("style")).toBeNull();
    setDark(d, false);
    expect(p.style.getPropertyValue("mix-blend-mode")).toBe("");
    expect(p.style.getPropertyValue("background-color")).toBe("");
  });
});

describe("Schrift aus Stilregeln", () => {
  it("färbt auch Text um, dessen schwarze Farbe aus einer eigenen Regel stammt", () => {
    const f = document.createElement("iframe");
    document.body.appendChild(f);
    const d = f.contentDocument!;
    d.head.innerHTML = "<style>td, p { color: #000000 }</style>";
    d.body.innerHTML = `<div style="color: #000000; background-color: #e6eef5"><table><tr><td id="cell"><p id="text">Schön, dass Sie da sind</p></td></tr></table></div>`;
    setDark(d, true);
    for (const id of ["cell", "text"]) {
      const c = parseColor(d.getElementById(id)!.style.getPropertyValue("color"))!;
      expect(L(c)).toBeGreaterThan(180);
    }
  });
});

describe("Dunkle Blöcke", () => {
  it("lässt schwarze Flächen mit weißer Schrift und weißem Rahmen, wie sie sind", () => {
    expect(darkBg([0, 0, 0, 1])).toEqual([0, 0, 0, 1]);
    expect(darkBg([40, 10, 10, 1])).toEqual([40, 10, 10, 1]);
    const f = document.createElement("iframe");
    document.body.appendChild(f);
    const d = f.contentDocument!;
    d.body.innerHTML = `<div style="background-color: #f5f5f5"><div id="block" style="background-color: #000000; color: #ffffff">
      Spare jetzt 22%! <a id="btn" style="border: 1px solid #ffffff; color: #ffffff">Jetzt Rabatt abräumen</a></div>
      <div id="light" style="border: 1px solid #000000">Hell</div></div>`;
    setDark(d, true);
    const get = (id: string, prop: string) => parseColor(d.getElementById(id)!.style.getPropertyValue(prop))!;
    expect(get("block", "background-color")).toEqual([0, 0, 0, 1]);
    expect(L(get("block", "color"))).toBeGreaterThan(220);
    expect(L(get("btn", "border-top-color"))).toBeGreaterThan(220);
    // Schwarzer Rahmen auf heller Fläche wird hell, damit er sichtbar bleibt.
    expect(L(get("light", "border-top-color"))).toBeGreaterThan(180);
  });
});

describe("Gesperrte Hintergrundbilder", () => {
  it("dunkelt Flächen ab, deren externes Bild gesperrt ist", () => {
    const f = document.createElement("iframe");
    document.body.appendChild(f);
    const d = f.contentDocument!;
    d.head.innerHTML = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:">`;
    d.body.innerHTML = `<div id="wrap" style="background-color: #ebebeb; background-image: url(https://example.com/muster.png)"><p id="t" style="color: #000000">Text</p></div>`;
    setDark(d, true);
    expect(L(parseColor(d.getElementById("wrap")!.style.getPropertyValue("background-color"))!)).toBeLessThan(60);
    expect(L(parseColor(d.getElementById("t")!.style.getPropertyValue("color"))!)).toBeGreaterThan(200);
  });
  it("erkennt ladbare Bildadressen", () => {
    expect(hasLoadableUrl('url("data:image/png;base64,AA==")', false)).toBe(true);
    expect(hasLoadableUrl('url("https://x.de/a.png")', false)).toBe(false);
    expect(hasLoadableUrl('url("https://x.de/a.png")', true)).toBe(true);
  });
});

describe("Lesbarkeit", () => {
  it("hebt zu dunkle Schrift auf Mindestkontrast an und behält den Farbton", () => {
    const red = darkText([229, 0, 18, 1], DARK_BASE);
    expect(contrast(red, DARK_BASE)).toBeGreaterThanOrEqual(4.5);
    expect(red[0]).toBeGreaterThan(red[1] + 40);
  });
});

describe("Moderne Farbschreibweisen", () => {
  const near = (c: Rgba | null, want: number[]) => {
    expect(c).not.toBeNull();
    c!.slice(0, 3).forEach((v, i) => expect(Math.abs(v - want[i])).toBeLessThan(2));
  };
  it("oklch, oklab, lab, lch und color() werden gelesen", () => {
    near(parseColor("oklch(1 0 0)"), [255, 255, 255]);
    near(parseColor("oklch(0 0 0)"), [0, 0, 0]);
    near(parseColor("oklab(0.628 0.2249 0.1258)"), [255, 0, 0]);
    near(parseColor("oklch(62.8% 0.2577 29.23)"), [255, 0, 0]);
    near(parseColor("lab(54.29 80.82 69.89)"), [255, 0, 0]);
    near(parseColor("lch(100 0 0)"), [255, 255, 255]);
    near(parseColor("color(srgb 0 0.5 1)"), [0, 128, 255]);
    near(parseColor("color(display-p3 1 1 1)"), [255, 255, 255]);
    expect(parseColor("oklch(0.5 0.1 120 / 0.5)")![3]).toBeCloseTo(0.5);
    expect(parseColor("hwb(0 0% 0%)")).toBeNull();
  });
});

describe("Eigene dunkle Darstellung", () => {
  it("erkennt color-scheme und prefers-color-scheme", () => {
    expect(supportsDark(":root{color-scheme:light dark}")).toBe(true);
    expect(supportsDark("@media (prefers-color-scheme: dark) { body { background: #000 } }")).toBe(true);
    expect(supportsDark("body{color-scheme: light}")).toBe(false);
    expect(supportsDark("p{color:red}")).toBe(false);
  });
});
