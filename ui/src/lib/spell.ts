// Rechtschreibprüfung im Editor. Geprüft wird im Backend mit den Wörterbüchern des Systems
// (crates/spell), nichts verlässt den Rechner. Die Wellenlinie zeichnet die CSS Custom Highlight
// API; so bleibt der Text der Mail unverändert. Zitate, Links und die Signatur bleiben außen vor.
import { spellCheck, spellLanguages } from "./api";

export interface Word { word: string; start: number; end: number }

/** Wörter eines Texts. Adressen, Abkürzungen in Großbuchstaben, Einzelbuchstaben und alles mit Ziffern fallen weg. */
export function wordsIn(text: string): Word[] {
  // Adressen und Dateinamen durch gleich viele Leerzeichen ersetzen, damit die Stellen stimmen.
  const clean = text.replace(/\S*(?:@|:\/\/|www\.|\w\.\w)\S*|\S*\d\S*/g, (m) => " ".repeat(m.length));
  const out: Word[] = [];
  for (const m of clean.matchAll(/[\p{L}\p{M}]+(?:['’][\p{L}\p{M}]+)*/gu)) {
    const w = m[0];
    if (w.length < 2 || w === w.toUpperCase() || /\p{Ll}\p{Lu}/u.test(w)) continue;
    out.push({ word: w.replaceAll("’", "'"), start: m.index, end: m.index + w.length });
  }
  return out;
}

/** Teil vor dem Apostroph: „geht's“ ist richtig, wenn „geht“ es ist. */
const stem = (w: string) => w.split("'")[0];

/** Bekannte Ergebnisse, damit jedes Wort nur einmal geprüft wird. */
const known = new Map<string, boolean>();
export async function misspelled(words: string[]): Promise<Set<string>> {
  const ask = [...new Set(words.flatMap((w) => [w, stem(w)]))].filter((w) => !known.has(w));
  if (ask.length) {
    const bad = new Set(await spellCheck(ask));
    for (const w of ask) known.set(w, !bad.has(w));
  }
  return new Set(words.filter((w) => !known.get(w) && !known.get(stem(w))));
}

const SKIP = ".quote-original, .quote-head, blockquote, [data-signature], a, code, pre";
const BLOCK = /^(P|DIV|LI|UL|OL|TD|TH|TR|TABLE|H[1-6]|HR|BLOCKQUOTE)$/;

interface Run { text: string; nodes: { node: Text; start: number }[] }

/** Zusammenhängender Text: Ein Wort kann über mehrere Knoten gehen, etwa halb fett. */
export function runsOf(root: HTMLElement): Run[] {
  const out: Run[] = [];
  let cur: Run = { text: "", nodes: [] };
  const flush = () => { if (cur.nodes.length) out.push(cur); cur = { text: "", nodes: [] }; };
  const walk = (n: Node) => {
    if (n instanceof Text) {
      cur.nodes.push({ node: n, start: cur.text.length });
      cur.text += n.data;
    } else if (n instanceof HTMLElement) {
      const cut = n.tagName === "BR" || BLOCK.test(n.tagName) || n.matches(SKIP);
      if (cut) flush();
      if (!n.matches(SKIP)) n.childNodes.forEach(walk);
      if (cut) flush();
    }
  };
  root.childNodes.forEach(walk);
  flush();
  return out;
}

function rangeOf(run: Run, w: Word): Range {
  const at = (pos: number, end: boolean) => {
    const before = run.nodes.filter((n) => (end ? n.start < pos : n.start <= pos));
    const n = before[before.length - 1] ?? run.nodes[0];
    return [n.node, pos - n.start] as const;
  };
  const r = document.createRange();
  r.setStart(...at(w.start, false));
  r.setEnd(...at(w.end, true));
  return r;
}

export const canHighlight = () => typeof CSS !== "undefined" && "highlights" in CSS && typeof Highlight !== "undefined";

/** Prüft den Editor und hält die Wellenlinien aktuell. */
export class SpellChecker {
  private found: { range: Range; word: string }[] = [];
  private timer: ReturnType<typeof setTimeout> | undefined;
  private seq = 0;
  private ready: Promise<boolean>;
  constructor(private editor: HTMLElement, private accepted: () => readonly string[]) {
    this.ready = spellLanguages().then((l) => l.length > 0).catch(() => false);
  }

  /** Bald neu prüfen (nach dem Tippen). */
  later(ms = 350) {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.run().catch(() => {}), ms);
  }

  async run() {
    const seq = ++this.seq;
    if (!(await this.ready)) return;
    const ok = new Set(this.accepted().map((w) => w.toLowerCase()));
    const sel = getSelection();
    const all = runsOf(this.editor).flatMap((run) => wordsIn(run.text).map((w) => ({ run, w })))
      .filter(({ w }) => !ok.has(w.word.toLowerCase()));
    const bad = await misspelled(all.map(({ w }) => w.word));
    // Inzwischen weitergetippt: Die nächste Prüfung läuft schon.
    if (seq !== this.seq || !this.editor.isConnected) return;
    this.found = all.filter(({ w }) => bad.has(w.word)).flatMap(({ run, w }) => {
      try {
        const range = rangeOf(run, w);
        // Das Wort, das gerade entsteht, noch nicht anstreichen.
        if (sel?.isCollapsed && sel.anchorNode === range.endContainer && sel.anchorOffset === range.endOffset && document.activeElement === this.editor) return [];
        return [{ range, word: w.word }];
      } catch {
        return [];
      }
    });
    CSS.highlights.set("spell", new Highlight(...this.found.map((f) => f.range)));
  }

  /** Angestrichenes Wort an dieser Stelle im Fenster. */
  at(x: number, y: number): { range: Range; word: string } | null {
    return this.found.find((f) => !f.range.collapsed && [...f.range.getClientRects()].some((r) => x >= r.left && x <= r.right && y >= r.top && y <= r.bottom)) ?? null;
  }

  stop() {
    clearTimeout(this.timer);
    this.seq++;
    this.found = [];
    CSS.highlights.delete("spell");
  }
}
