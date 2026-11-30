import { describe, expect, it } from "vitest";
import { addNewItems } from "./settings.svelte";

describe("addNewItems", () => {
  it("fügt Archivieren einmal nach Löschen ein", () => {
    const r = addNewItems(["new", "reply", "delete", "sync"], ["new", "reply", "replyAll", "forward", "delete", "flag", "unread", "sync"]);
    expect(r).toEqual(["new", "reply", "delete", "archive", "sync"]);
  });
  it("lässt entfernte, schon bekannte Knöpfe weg", () => {
    const seen = ["new", "reply", "replyAll", "forward", "delete", "archive", "flag", "unread", "sync"];
    expect(addNewItems(["new", "delete"], seen)).toEqual(["new", "delete"]);
  });
});
