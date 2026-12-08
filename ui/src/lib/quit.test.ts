import { describe, expect, it } from "vitest";
import { openComposerCount, quitQuestion, registerComposer, saveOpenComposers } from "./quit";

describe("Beenden mit Rückfrage", () => {
  it("fragt nur, wenn etwas offen ist", () => {
    expect(quitQuestion(0, 0)).toBeNull();
    expect(quitQuestion(0, 2)).toEqual({ lines: ["Im Postausgang liegen noch 2 Nachrichten, die nicht gesendet wurden."], countdown: true });
    const q = quitQuestion(1, 0)!;
    expect(q.countdown).toBe(false);
    expect(q.lines[0]).toContain("als Entwurf gespeichert");
    expect(quitQuestion(2, 1)!.lines).toHaveLength(2);
  });

  it("speichert alle angemeldeten Editoren", async () => {
    let saved = 0;
    const off1 = registerComposer(async () => { saved++; });
    const off2 = registerComposer(async () => { throw new Error("offline"); });
    expect(openComposerCount()).toBe(2);
    await saveOpenComposers();
    expect(saved).toBe(1);
    off1(); off2();
    expect(openComposerCount()).toBe(0);
  });
});
