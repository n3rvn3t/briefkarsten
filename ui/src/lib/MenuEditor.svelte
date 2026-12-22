<script lang="ts">
  // Einträge eines Menüs ein- und ausschalten, am Griff in die gewünschte Reihenfolge ziehen
  // (oder mit Pfeil hoch/runter auf dem Griff) und, wo möglich, mit Text anzeigen.
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import { arrowTarget, dragRow, moveBefore } from "./reorder";
  import Fold from "./Fold.svelte";

  let { title, hint, all, items, text, open = true, ontoggle, onchange, ondefault }: {
    title: string;
    hint: string;
    /** Aufgeklappt (wie die Konten in den Einstellungen). */
    open?: boolean;
    ontoggle?: () => void;
    all: readonly { id: string; label: string }[];
    items: readonly string[];
    /** `null`: keine Wahl zwischen Symbol und Symbol + Text. */
    text: readonly string[] | null;
    onchange: (items: string[], text: string[]) => void;
    ondefault: () => void;
  } = $props();

  const labelOf = (id: string) => all.find((x) => x.id === id)?.label ?? id;
  const hidden = $derived(all.map((x) => x.id).filter((id) => !items.includes(id)));
  const t = () => [...(text ?? [])];

  function toggle(id: string) {
    onchange(items.includes(id) ? items.filter((x) => x !== id) : [...items, id], t());
  }
  let list = $state<HTMLUListElement>();
  let drag = $state<{ id: string; before: string | null } | null>(null);
  const place = (id: string, before: string | null) => onchange(moveBefore(items, id, before, (x) => x), t());
  function down(e: PointerEvent, id: string) {
    if (e.button !== 0) return;
    drag = { id, before: id };
    dragRow(e, list, (before) => (drag = { id, before }), (before) => {
      drag = null;
      if (before !== undefined && before !== id) place(id, before);
    });
  }
  function keys(e: KeyboardEvent, i: number) {
    const to = arrowTarget(e.key, items, i);
    if (to === undefined) return;
    place(items[i], to);
    e.preventDefault();
    e.stopPropagation();
  }
  function setText(id: string, on: boolean) {
    const cur = t().filter((x) => x !== id);
    onchange([...items], on ? [...cur, id] : cur);
  }
</script>

<Fold {title} {hint} count="{items.length} von {all.length}" {open} {ontoggle}>
  <ul class="items" bind:this={list}>
    {#each items as id, i (id)}
      <li data-id={id} class:moving={drag?.id === id} class:before={drag && drag.before === id && drag.id !== id}
        class:after={drag && drag.before === null && i === items.length - 1 && drag.id !== id}>
        <button type="button" class="grab" aria-label="{labelOf(id)} verschieben, Platz {i + 1} von {items.length} (Pfeil hoch und runter)" title="Ziehen zum Verschieben"
          onpointerdown={(e) => down(e, id)} onkeydown={(e) => keys(e, i)}><GripVertical size={16} /></button>
        <span class="name">{labelOf(id)}</span>
        {#if text}
          <span class="pair" role="group" aria-label="Darstellung von {labelOf(id)}">
            <button class:on={!text.includes(id)} aria-pressed={!text.includes(id)} onclick={() => setText(id, false)} title="Nur Symbol">Symbol</button>
            <button class:on={text.includes(id)} aria-pressed={text.includes(id)} onclick={() => setText(id, true)} title="Symbol und Text">+ Text</button>
          </span>
        {/if}
        <input type="checkbox" class="switch" checked aria-label="{labelOf(id)} anzeigen" onchange={() => toggle(id)} />
      </li>
    {/each}
    {#each hidden as id (id)}
      <li class="off"><span class="name">{labelOf(id)}</span><input type="checkbox" class="switch" aria-label="{labelOf(id)} anzeigen" onchange={() => toggle(id)} /></li>
    {/each}
  </ul>
  <button class="link" onclick={ondefault}>Standard wiederherstellen</button>
</Fold>

<style>
  .items { list-style: none; margin: 0 0 6px; padding: 0; }
  li { position: relative; display: flex; align-items: center; gap: 8px; min-height: 36px; padding-right: 10px; border-radius: var(--r-md); }
  li:hover { background: var(--hover); }
  li.moving { opacity: 0.45; }
  li.before::before, li.after::after { content: ""; position: absolute; left: 6px; right: 6px; height: 2px; border-radius: 1px; background: var(--accent); }
  li.before::before { top: -1px; }
  li.after::after { bottom: -1px; }
  li.off { color: var(--muted); padding-left: 38px; }
  .grab { flex: none; display: flex; align-items: center; justify-content: center; width: 30px; height: 32px; padding: 0; border-radius: var(--r-sm); color: var(--muted); cursor: grab; touch-action: none; }
  .name { flex: 1; min-width: 0; font-size: var(--fs-base); font-weight: 500; }
  .pair { display: inline-flex; border: 1px solid var(--border); border-radius: var(--r-sm); overflow: hidden; margin-right: 6px; }
  .pair button { padding: 2px 8px; font-size: var(--fs-sm); color: var(--muted); }
  .pair button + button { border-left: 1px solid var(--border); }
  .pair button.on { background: var(--sel-bg); color: var(--accent); font-weight: 600; }
  .link { color: var(--accent); font-size: var(--fs-md); font-weight: 600; }
</style>
