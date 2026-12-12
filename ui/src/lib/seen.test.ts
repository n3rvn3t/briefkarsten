import { describe, expect, it } from "vitest";
import { SeenOnLeave } from "./seen";

describe("Gelesen erst beim Verlassen", () => {
  it("markiert eine geöffnete Mail erst, wenn eine andere gewählt wird", () => {
    const done: string[] = [];
    const s = new SeenOnLeave<{ id: string; seen: boolean }>((m) => done.push(m.id));
    const a = { id: "a", seen: false }, b = { id: "b", seen: false };
    s.open(a);
    expect(a.seen).toBe(false);
    s.open(a); // erneut angeklickt: bleibt vorgemerkt
    expect(done).toEqual([]);
    s.open(b);
    expect(a.seen).toBe(true);
    expect(b.seen).toBe(false);
    expect(done).toEqual(["a"]);
  });

  it("markiert beim Ordnerwechsel und lässt Gelesenes in Ruhe", () => {
    const done: string[] = [];
    const s = new SeenOnLeave<{ id: string; seen: boolean }>((m) => done.push(m.id));
    s.open({ id: "x", seen: true });
    s.flush();
    expect(done).toEqual([]);
    const c = { id: "c", seen: false };
    s.open(c);
    s.flush();
    s.flush();
    expect(done).toEqual(["c"]);
  });

  it("vergisst eine Mail, die inzwischen von Hand umgeschaltet wurde", () => {
    const done: string[] = [];
    const s = new SeenOnLeave<{ id: string; seen: boolean }>((m) => done.push(m.id));
    const d = { id: "d", seen: false };
    s.open(d);
    s.forget(d);
    s.flush();
    expect(done).toEqual([]);
    expect(d.seen).toBe(false);
  });
});
