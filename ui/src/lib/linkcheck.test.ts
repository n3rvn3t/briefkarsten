import { describe, expect, it } from "vitest";
import { checkLink, domainInText, registrableDomain, splitUrl } from "./linkcheck";

describe("Linkprüfung", () => {
  it("registrierbare Domain", () => {
    expect(registrableDomain("www.sparkasse.de")).toBe("sparkasse.de");
    expect(registrableDomain("login.bank.co.uk")).toBe("bank.co.uk");
    expect(domainInText("www.paypal.de")).toBe("paypal.de");
    expect(domainInText("Hier klicken")).toBeNull();
  });

  it("normale https-Links sind unauffällig", () => {
    const c = checkLink("https://www.github.com/n3rvn3t", "GitHub");
    expect(c.level).toBe("ok");
    expect(c.domain).toBe("github.com");
  });

  it("Linktext mit anderer Domain ist auffällig", () => {
    const c = checkLink("https://paypal.secure-login.xyz/de", "https://www.paypal.de");
    expect(c.level).toBe("danger");
    expect(c.reasons.join()).toContain("paypal.de");
  });

  it("Tricks mit Benutzername, IP, Punycode und Skripten", () => {
    expect(checkLink("https://www.bank.de@evil.example/").level).toBe("danger");
    expect(checkLink("http://192.168.10.5/login").level).toBe("danger");
    expect(checkLink("https://xn--pypal-4ve.com/").level).toBe("danger");
    expect(checkLink("javascript:alert(1)").level).toBe("danger");
  });

  it("http, Kurzlinks und seltene Endungen sind unklar", () => {
    expect(checkLink("http://example.org").level).toBe("unclear");
    expect(checkLink("https://bit.ly/abc").level).toBe("unclear");
    expect(checkLink("https://angebot.zip/").level).toBe("unclear");
  });

  it("gleiche Domain im Linktext ist in Ordnung", () => {
    expect(checkLink("https://www.dhl.de/de/privatkunden.html", "dhl.de").level).toBe("ok");
  });
});

describe("strengere Bewertung typischer Spam-Links", () => {
  const lvl = (href: string, text = "", spam = false) => checkLink(href, text, { spam }).level;
  it("wertet http plus weitere Auffälligkeiten als Vorsicht", () => {
    expect(lvl("http://paypal-kundenservice-check.top/login")).toBe("danger");
    expect(lvl("http://xk7qzrtbw.icu/gewinn")).toBe("danger");
    expect(lvl("http://amazon-prime-verify.info/")).toBe("danger");
    expect(lvl("http://dhl.de.sendung-info.net/track")).toBe("danger");
    expect(lvl("http://angebot-jetzt-sichern.shop/")).toBe("unclear");
  });
  it("erkennt Tarn-Domains, Programme und Weiterleitungen", () => {
    expect(lvl("https://www.paypal.com.secure-check.org/")).toBe("danger");
    expect(lvl("https://files.example.org/rechnung.exe")).toBe("danger");
    expect(lvl("https://track.example.org/r?url=https%3A%2F%2Fevil.xyz%2F")).toBe("unclear");
  });
  it("zählt den Spam-Ordner nur als Verstärkung", () => {
    expect(lvl("http://newsletter.example.org/abmelden", "", true)).toBe("unclear");
    expect(lvl("http://login-portal.example.org/", "", true)).toBe("danger");
    expect(lvl("https://www.example.org/", "", true)).toBe("ok");
  });
  it("Casino-Link in einer verdächtigen Mail ist nicht unauffällig", () => {
    const href = "https://freecasino4u.com/index.php?search=4&d76405";
    expect(checkLink(href, "CLAIM BONUS").level).toBe("unclear");
    expect(checkLink(href, "CLAIM BONUS", { suspicious: true }).level).toBe("danger");
    expect(checkLink("https://www.tchibo.de/angebote", "Zur Themenwelt", { suspicious: true }).level).toBe("unclear");
    expect(checkLink("https://www.tchibo.de/angebote", "Zur Themenwelt").level).toBe("ok");
  });
  it("lässt echte Adressen bekannter Marken in Ruhe", () => {
    expect(lvl("https://www.paypal.com/de/signin")).toBe("ok");
    expect(lvl("https://login.microsoftonline.com/common/oauth2")).toBe("ok");
    expect(lvl("https://www.sparkasse-koelnbonn.de/de/home.html")).toBe("ok");
    expect(lvl("https://accounts.google.com/")).toBe("ok");
    expect(lvl("https://www.de.example.com/")).toBe("ok");
    // Gewöhnliche Subdomains, die zufällig wie eine Domain aussehen, sind kein Tarnversuch.
    expect(lvl("https://news.de.shop-canda.com/abc?x=1")).toBe("ok");
    expect(lvl("https://mail.shop.de.example.com/")).toBe("ok");
  });
});

describe("Adresse für die Linkleiste", () => {
  it("trennt Schema, Rechner und Rest", () => {
    expect(splitUrl("https://www.dhl.de/de/verfolgen.html?x=1")).toEqual({ scheme: "https://", host: "www.dhl.de", rest: "/de/verfolgen.html?x=1" });
    expect(splitUrl("http://e.customeriomail.com")).toEqual({ scheme: "http://", host: "e.customeriomail.com", rest: "" });
    expect(splitUrl("mailto:anna@firma.de")).toEqual({ scheme: "mailto:", host: "anna@firma.de", rest: "" });
    expect(splitUrl("kaputt")).toEqual({ scheme: "", host: "", rest: "kaputt" });
  });
});
