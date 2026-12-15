<script lang="ts">
  import { isPaletteKey } from "./shortcuts";
  import { onMount, tick } from "svelte";
  import Search from "@lucide/svelte/icons/search";
  import { filterCommands, type Command } from "./palette";

  let { commands, onclose }: { commands: Command[]; onclose: () => void } = $props();
  let query = $state("");
  let active = $state(0);
  let input: HTMLInputElement;
  let list: HTMLElement;

  const shown = $derived(filterCommands(commands, query));

  onMount(() => input.focus());

  $effect(() => {
    query;
    active = 0;
  });

  function run(c: Command) {
    onclose();
    c.run();
  }

  async function keydown(e: KeyboardEvent) {
    e.stopPropagation();
    // Strg+K schließt die Palette wieder (das Eingabefeld hält die Taste sonst fest).
    if (e.key === "Escape" || isPaletteKey(e)) { e.preventDefault(); onclose(); }
    else if (e.key === "ArrowDown") { e.preventDefault(); active = Math.min(shown.length - 1, active + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); active = Math.max(0, active - 1); }
    else if (e.key === "Enter") { e.preventDefault(); if (shown[active]) run(shown[active]); return; }
    else return;
    await tick();
    list?.querySelector(".on")?.scrollIntoView({ block: "nearest" });
  }
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="palette" role="dialog" aria-modal="true" aria-label="Befehle">
    <label class="field">
      <Search size={16} />
      <input bind:this={input} bind:value={query} onkeydown={keydown} placeholder="Befehl oder Ordner eingeben …"
        role="combobox" aria-expanded="true" aria-controls="palette-list" aria-activedescendant={shown[active] ? `cmd-${active}` : undefined} />
      <kbd>Esc</kbd>
    </label>
    <div class="items" id="palette-list" role="listbox" bind:this={list}>
      {#each shown as c, i (c.id)}
        {#if i === 0 || shown[i - 1].group !== c.group}<div class="group">{c.group}</div>{/if}
        <button id="cmd-{i}" role="option" aria-selected={i === active} class:on={i === active}
          onmousemove={() => (active = i)} onclick={() => run(c)}>
          <span class="label">{c.label}</span>
          {#if c.shortcut}<kbd>{c.shortcut}</kbd>{/if}
        </button>
      {:else}
        <div class="none">Nichts gefunden.</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 150; display: flex; justify-content: center; align-items: flex-start;
    padding-top: 12vh; background: rgb(0 0 0 / 0.25);
  }
  .palette {
    width: min(560px, calc(100vw - 32px)); max-height: 60vh; display: flex; flex-direction: column;
    background: var(--pane); color: var(--text); border: 1px solid var(--border); border-radius: var(--r-xl);
    box-shadow: var(--shadow-dialog); overflow: hidden;
  }
  .field { display: flex; align-items: center; gap: 10px; padding: 12px 14px; border-bottom: 1px solid var(--border); color: var(--muted); }
  input { flex: 1; border: 0; outline: 0; background: none; color: var(--text); font: inherit; font-size: var(--fs-base); }
  .items { overflow-y: auto; padding: 6px; }
  .group { padding: 8px 10px 4px; font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; color: var(--muted); }
  button { display: flex; align-items: center; gap: 8px; width: 100%; padding: 8px 10px; border-radius: var(--r-lg); }
  button.on { background: var(--accent-soft); }
  .label { flex: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  kbd {
    font: inherit; font-size: var(--fs-xs); color: var(--muted); padding: 1px 6px;
    border: 1px solid var(--border); border-radius: var(--r-sm); background: var(--bg);
  }
  .none { padding: 16px; color: var(--muted); text-align: center; }
</style>
