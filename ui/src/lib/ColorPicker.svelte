<script lang="ts">
  // Eigene Farbe wählen: Feld für Sättigung und Helligkeit, Regler für den Farbton, dazu der
  // Farbcode. Liegt wie früher <input type="color"> unsichtbar über dem Farbfeld, zu dem sie gehört.
  import { hexToHsv, hsvToHex, type Hsv } from "./color";
  import Float from "./Float.svelte";

  let { value, label, oninput, onchange }: {
    /** „#rrggbb“ */
    value: string;
    label: string;
    /** Laufend beim Ziehen. */
    oninput?: (color: string) => void;
    /** Einmal, wenn die Farbe feststeht. */
    onchange?: (color: string) => void;
  } = $props();

  let open = $state(false);
  let hsv = $state<Hsv>({ h: 0, s: 0, v: 0 });
  let hex = $state("");
  let was = false;
  /** Nur eine wirklich gewählte Farbe melden, nicht das bloße Öffnen und Schließen. */
  let touched = false;
  $effect(() => {
    if (open && !was) {
      hsv = hexToHsv(value) ?? { h: 240, s: 0.6, v: 0.6 };
      hex = hsvToHex(hsv);
      touched = false;
    } else if (!open && was && touched) onchange?.(hex);
    was = open;
  });

  function set(next: Partial<Hsv>) {
    hsv = { ...hsv, ...next };
    hex = hsvToHex(hsv);
    touched = true;
    oninput?.(hex);
  }
  function typed(v: string) {
    const c = hexToHsv(v);
    if (!c) return;
    hsv = c;
    hex = hsvToHex(c);
    touched = true;
    oninput?.(hex);
  }
  function drag(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    if (e.type === "pointerdown") el.setPointerCapture(e.pointerId);
    else if (!el.hasPointerCapture(e.pointerId)) return;
    const r = el.getBoundingClientRect();
    set({ s: Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), v: 1 - Math.min(1, Math.max(0, (e.clientY - r.top) / r.height)) });
  }
  function keys(e: KeyboardEvent) {
    const step = e.shiftKey ? 0.1 : 0.02;
    const by = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, step], ArrowDown: [0, -step] }[e.key];
    if (!by) return;
    e.preventDefault();
    set({ s: Math.min(1, Math.max(0, hsv.s + by[0])), v: Math.min(1, Math.max(0, hsv.v + by[1])) });
  }
</script>

<Float bind:open {label} class="colorhit">
  <div class="colorbox">
    <div class="sv" style:--h={hsv.h} role="slider" tabindex="0" aria-label="Sättigung und Helligkeit" aria-valuenow={Math.round(hsv.v * 100)}
      aria-valuetext="Sättigung {Math.round(hsv.s * 100)} %, Helligkeit {Math.round(hsv.v * 100)} %" onpointerdown={drag} onpointermove={drag} onkeydown={keys}>
      <span class="dot" style:left="{hsv.s * 100}%" style:top="{(1 - hsv.v) * 100}%" style:background={hex}></span>
    </div>
    <input type="range" class="hue" min="0" max="359" value={hsv.h} aria-label="Farbton" oninput={(e) => set({ h: Number(e.currentTarget.value) })} />
    <div class="hexrow">
      <span class="sample" style:background={hex}></span>
      <input class="hexfield" value={hex} aria-label="Farbcode" maxlength="7" spellcheck="false" onchange={(e) => typed(e.currentTarget.value)}
        onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); typed(e.currentTarget.value); open = false; } }} />
      <button type="button" class="btn primary" onclick={() => (open = false)}>Fertig</button>
    </div>
  </div>
</Float>
