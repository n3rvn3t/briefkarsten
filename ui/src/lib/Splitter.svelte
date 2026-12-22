<script lang="ts">
  // Ziehbarer Trenner zwischen zwei Bereichen. Meldet die neue Größe des
  // Bereichs davor; Pfeiltasten verschieben in 16-px-Schritten.
  let {
    vertical = false,
    size,
    min,
    max,
    onchange,
    ondone,
    label,
    collapseAt,
    oncollapse,
  }: {
    vertical?: boolean;
    size: number;
    min: number;
    max: number;
    onchange: (v: number) => void;
    ondone: () => void;
    label: string;
    /** Wird der Bereich beim Ziehen schmaler als das, klappt er ein (`oncollapse`). */
    collapseAt?: number;
    oncollapse?: () => void;
  } = $props();

  let start: { pos: number; size: number } | null = null;
  const clamp = (v: number) => Math.round(Math.min(max, Math.max(min, v)));

  function down(e: PointerEvent) {
    start = { pos: vertical ? e.clientY : e.clientX, size };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }
  function move(e: PointerEvent) {
    if (!start) return;
    const raw = start.size + (vertical ? e.clientY : e.clientX) - start.pos;
    if (collapseAt !== undefined && oncollapse && raw < collapseAt) {
      start = null;
      oncollapse();
      ondone();
      return;
    }
    onchange(clamp(raw));
  }
  function up() {
    if (!start) return;
    start = null;
    ondone();
  }
  function key(e: KeyboardEvent) {
    const step = { ArrowLeft: -16, ArrowUp: -16, ArrowRight: 16, ArrowDown: 16 }[e.key];
    if (!step) return;
    e.preventDefault();
    onchange(clamp(size + step));
    ondone();
  }
</script>

<!-- Fokussierbarer Trenner (ARIA separator), per Pfeiltasten bedienbar. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class="splitter"
  class:vertical
  role="separator"
  aria-label={label}
  aria-orientation={vertical ? "horizontal" : "vertical"}
  aria-valuenow={size}
  aria-valuemin={min}
  aria-valuemax={max}
  tabindex="0"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
  onkeydown={key}
></div>

<style>
  /* Liegt im Abstand zwischen zwei Tafeln; beim Zeigen erscheint in der Mitte eine feine Linie. */
  .splitter {
    position: relative; z-index: 2; flex: none; width: var(--split); margin: 0 var(--split-m); cursor: col-resize;
    touch-action: none; outline: none;
  }
  .splitter::after { content: ""; position: absolute; left: calc(50% - 1.5px); top: 24px; bottom: 24px; width: 3px; border-radius: 2px; background: transparent; }
  .splitter.vertical { width: auto; height: var(--split); margin: var(--split-m) 0; cursor: row-resize; }
  .splitter.vertical::after { left: 24px; right: 24px; top: calc(50% - 1.5px); bottom: auto; width: auto; height: 3px; }
  .splitter:hover::after, .splitter:focus-visible::after, .splitter:active::after { background: var(--accent); }
</style>
