import { expect, it } from "vitest";
import { splitSource } from "./source";

it("teilt Quelltext an der ersten Leerzeile in Kopfzeilen und Inhalt", () => {
  const s = splitSource("From: a@b.de\r\nSubject: Hi\r\n\r\nHallo\r\n\r\nWelt");
  expect(s.headers).toBe("From: a@b.de\nSubject: Hi");
  expect(s.body).toBe("Hallo\n\nWelt");
  expect(splitSource("From: x").body).toBe("");
});
