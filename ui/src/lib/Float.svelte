<script lang="ts">
  // Knopf mit kleinem schwebenden Fenster (Datum, Farbe). Das Fenster hängt am Ende der Seite und
  // schließt bei Klick daneben, Esc oder wenn sich die Fenstergröße ändert.
  import type { Snippet } from "svelte";
  import { inFloating, placeNear, portal } from "./portal";

  let { open = $bindable(false), label, title, class: cls = "", id, button, children }: {
    open?: boolean;
    /** Name für Bildschirmleser. */
    label: string;
    title?: string;
    /** Klasse des Knopfs. */
    class?: string;
    id?: string;
    /** Inhalt des Knopfs. */
    button?: Snippet;
    /** Inhalt des Fensters. */
    children: Snippet;
  } = $props();

  let btn = $state<HTMLButtonElement>();
  let box = $state<HTMLDivElement>();
  let pos = $state<{ left: number; top: number } | null>(null);

  $effect(() => {
    if (!open) { pos = null; return; }
    if (!btn || !box) return;
    pos = placeNear(btn.getBoundingClientRect(), box.offsetWidth, box.offsetHeight);
    box.focus({ preventScroll: true });
  });
  function close() {
    open = false;
    btn?.focus({ preventScroll: true });
  }
</script>

<svelte:window onresize={() => (open = false)}
  onmousedown={(e) => { if (open && !btn?.contains(e.target as Node) && !(inFloating(e.target) && box?.contains(e.target as Node))) open = false; }}
  onkeydowncapture={(e) => { if (open && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(); } }} />

<button type="button" class={cls} {id} {title} bind:this={btn} aria-label={label} aria-haspopup="dialog" aria-expanded={open}
  onclick={(e) => { e.preventDefault(); open = !open; }}>{@render button?.()}</button>

{#if open}
  <!-- Tasten bleiben im Fenster, sonst griffen Kürzel der App oder des Editors. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="floatpop" role="dialog" aria-label={label} tabindex="-1" bind:this={box} use:portal onkeydown={(e) => e.stopPropagation()}
    style:left="{pos?.left ?? 0}px" style:top="{pos?.top ?? 0}px" style:visibility={pos ? null : "hidden"}>
    {@render children()}
  </div>
{/if}
