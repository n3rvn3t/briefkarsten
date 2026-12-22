<script lang="ts">
  // Kleines Fenster an einem Knopf (Ansicht, Filter, Spalten). Bleibt beim Umschalten offen und
  // schließt bei Klick daneben, Esc oder wenn sich die Fenstergröße ändert.
  import type { Snippet } from "svelte";
  import { inFloating } from "./portal";

  let { at, label, width = 300, onclose, children }: {
    /** Knopf oder Stelle, an der das Fenster hängt. */
    at: { left: number; right: number; top: number; bottom: number };
    label: string;
    width?: number;
    onclose: () => void;
    children: Snippet;
  } = $props();

  let el = $state<HTMLDivElement>();
  let pos = $state<{ left: number; top: number; max: number } | null>(null);

  $effect(() => {
    if (!el) return;
    const h = el.scrollHeight;
    const vw = window.innerWidth, vh = window.innerHeight;
    // Rechtsbündig zum Knopf, wenn es links daneben passt, sonst linksbündig.
    const left = at.right - width >= 8 ? at.right - width : at.left;
    const below = vh - at.bottom - 14;
    const top = h <= below || below >= at.top ? at.bottom + 6 : Math.max(8, at.top - 6 - h);
    pos = { left: Math.max(8, Math.min(left, vw - width - 8)), top, max: vh - top - 8 };
    el.focus();
  });
</script>

<svelte:window onresize={onclose}
  onmousedown={(e) => !el?.contains(e.target as Node) && !inFloating(e.target) && onclose()}
  onkeydowncapture={(e) => { if (e.key === "Escape" && !document.querySelector(".floatpop, .selectlist")) { e.stopPropagation(); e.preventDefault(); onclose(); } }} />

<div class="popover" role="dialog" aria-label={label} tabindex="-1" bind:this={el} style:width="{width}px"
  style:left="{pos?.left ?? 0}px" style:top="{pos?.top ?? 0}px" style:max-height={pos ? `${pos.max}px` : null} style:visibility={pos ? null : "hidden"}>
  {@render children()}
</div>

<style>
  .popover {
    position: fixed; z-index: 40; max-width: calc(100vw - 16px); overflow-y: auto; padding: 8px; border-radius: var(--r-xl); outline: none;
    background: var(--pane); color: var(--text); box-shadow: var(--shadow-pop);
  }
  .popover :global(.head) { display: flex; align-items: center; min-height: 28px; padding: 6px 10px 2px; font-size: var(--fs-sm); font-weight: 600; color: var(--muted); }
  .popover :global(.item) {
    display: flex; align-items: center; gap: 10px; width: 100%; min-height: 34px; padding: 0 10px; border-radius: var(--r-md); font-weight: 500;
  }
  .popover :global(.item:hover:not(:disabled)) { background: var(--hover); }
  .popover :global(.item:disabled) { opacity: 0.5; }
  .popover :global(.item > .grow) { flex: 1; min-width: 0; }
  .popover :global(.item .tick) { flex: none; display: inline-flex; width: 16px; color: var(--accent); }
  .popover :global(.block) { padding: 2px 6px 6px; }
  .popover :global(.rule) { height: 1px; margin: 6px 10px; background: var(--border); }
</style>
