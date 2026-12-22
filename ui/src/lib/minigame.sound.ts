// Kurze Retro-Klänge fürs Minispiel, im Browser erzeugt (keine Tondateien). Ab Werk aus.
import type { State } from "./minigame";

export type Tone = "jump" | "point" | "pickup" | "knock" | "hurt" | "level" | "fanfare" | "over";
/** Je Klang eine Folge aus Tonhöhe (Hz) und Dauer (s). */
const TONES: Record<Tone, { wave: OscillatorType; notes: [number, number][] }> = {
  jump: { wave: "square", notes: [[330, 0.04], [440, 0.05]] },
  point: { wave: "square", notes: [[988, 0.06], [1319, 0.12]] },
  pickup: { wave: "triangle", notes: [[660, 0.06], [880, 0.08]] },
  knock: { wave: "square", notes: [[220, 0.04], [165, 0.06]] },
  hurt: { wave: "sawtooth", notes: [[220, 0.08], [147, 0.16]] },
  level: { wave: "square", notes: [[523, 0.07], [659, 0.07], [784, 0.12]] },
  fanfare: { wave: "square", notes: [[523, 0.1], [523, 0.1], [659, 0.1], [784, 0.2], [659, 0.1], [1047, 0.35]] },
  over: { wave: "triangle", notes: [[392, 0.15], [330, 0.15], [262, 0.3]] },
};

/** Was für die Klänge zählt; daraus ergibt sich, was seit dem letzten Bild passiert ist. */
export const snapshot = (s: State) => ({
  phase: s.phase, points: s.delivered, hearts: s.hearts, bag: s.carrying + (s.gifts ?? 0), knocked: s.stats.knocked,
  level: s.level, special: s.stats.lizards + (s.officeBonus === undefined ? 0 : 1),
});
/** Der wichtigste Klang für den Wechsel von `a` nach `b`, oder null. */
export function toneFor(a: ReturnType<typeof snapshot>, b: ReturnType<typeof snapshot>): Tone | null {
  if (a.phase !== "run") return null;
  if (b.phase === "over") return "over";
  if (b.special > a.special) return "fanfare";
  if (b.hearts < a.hearts) return "hurt";
  if (b.level > a.level) return "level";
  if (b.points > a.points) return "point";
  if (b.bag > a.bag || b.hearts > a.hearts) return "pickup";
  if (b.knocked > a.knocked) return "knock";
  return null;
}

export function createSound() {
  let ac: AudioContext | null = null;
  return {
    play(tone: Tone) {
      try {
        ac ??= new AudioContext();
        if (ac.state === "suspended") void ac.resume();
        const { wave, notes } = TONES[tone];
        let at = ac.currentTime;
        for (const [hz, secs] of notes) {
          const osc = ac.createOscillator(), gain = ac.createGain();
          osc.type = wave;
          osc.frequency.value = hz;
          gain.gain.setValueAtTime(0.05, at);
          gain.gain.exponentialRampToValueAtTime(0.001, at + secs);
          osc.connect(gain).connect(ac.destination);
          osc.start(at);
          osc.stop(at + secs);
          at += secs * 0.9;
        }
      } catch { /* Keine Tonausgabe: still weiterspielen. */ }
    },
    destroy() { void ac?.close().catch(() => {}); ac = null; },
  };
}
