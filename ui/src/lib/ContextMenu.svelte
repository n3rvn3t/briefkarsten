<script lang="ts" module>
  import type { Component } from "svelte";
  export type MenuItem =
    | { label: string; icon?: Component<{ size?: number }>; action: () => void; disabled?: boolean; danger?: boolean; hint?: string }
    | { colors: { id: string; color: string; name: string }[]; value: string | null; label: string; pick: (id: string | null) => void }
    | "sep";
</script>

<script lang="ts">
  // Kontextmenü an der Mausposition. Schließt bei Klick daneben, Esc, Scrollen.
  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();
  let el = $state<HTMLDivElement>();
  let pos = $state({ left: 0, top: 0 });

  $effect(() => {
    if (!el) return;
    const r = el.getBoundingClientRect();
    pos = {
      left: Math.max(4, Math.min(x, window.innerWidth - r.width - 4)),
      top: Math.max(4, Math.min(y, window.innerHeight - r.height - 4)),
    };
    el.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus();
  });

  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onclose();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const all = [...el!.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
      const i = all.indexOf(document.activeElement as HTMLButtonElement);
      all[(i + (e.key === "ArrowDown" ? 1 : all.length - 1)) % all.length]?.focus();
    }
  }

  function pickColor(item: Extract<MenuItem, { colors: unknown }>, id: string | null) {
    onclose();
    item.pick(id);
  }

  function run(item: Extract<MenuItem, { action: unknown }>) {
    onclose();
    item.action();
  }
</script>

<svelte:window onmousedown={(e) => !el?.contains(e.target as Node) && onclose()} onblur={onclose} onresize={onclose} />

<div class="ctx" role="menu" tabindex="-1" bind:this={el} style:left="{pos.left}px" style:top="{pos.top}px"
  onkeydown={keys} oncontextmenu={(e) => e.preventDefault()}>
  {#each items as item, i (i)}
    {#if item === "sep"}
      <div class="sep" role="separator"></div>
    {:else if "colors" in item}
      <div class="colors" role="group" aria-label={item.label}>
        <span class="clbl">{item.label}</span>
        <div class="dots">
          <button class="dot none" class:on={!item.value} title="Keine Farbe" aria-label="Keine Farbe" onclick={() => pickColor(item, null)}></button>
          {#each item.colors as c (c.id)}
            <button class="dot" class:on={item.value === c.id} style:--c={c.color} title={c.name} aria-label={c.name}
              onclick={() => pickColor(item, c.id)}></button>
          {/each}
        </div>
      </div>
    {:else}
      <button role="menuitem" class:danger={item.danger} disabled={item.disabled} onclick={() => run(item)}>
        <span class="ic">{#if item.icon}<item.icon size={15} />{/if}</span>
        <span class="lbl">{item.label}</span>
        {#if item.hint}<span class="hint">{item.hint}</span>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .ctx {
    position: fixed; z-index: 30; min-width: 230px; padding: 4px;
    background: var(--pane); color: var(--text); border: 1px solid var(--border); border-radius: 6px;
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.2); display: flex; flex-direction: column; outline: none;
  }
  button {
    display: flex; align-items: center; gap: 10px; padding: 6px 10px; border-radius: 4px; text-align: left; font-size: 13px;
  }
  button:hover:not(:disabled), button:focus-visible { background: var(--hover); outline: none; }
  button:disabled { opacity: 0.45; cursor: default; }
  .ic { display: flex; width: 16px; color: var(--muted); }
  .lbl { flex: 1; }
  .hint { color: var(--muted); font-size: 12px; }
  .danger .lbl, .danger .ic { color: #c50f1f; }
  .colors { padding: 6px 10px 4px; }
  .clbl { display: block; font-size: 12px; color: var(--muted); margin-bottom: 6px; }
  .dots { display: flex; flex-wrap: wrap; gap: 6px; }
  .dot {
    width: 18px; height: 18px; padding: 0; border-radius: 50%; background: var(--c);
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .dot.none { background: var(--pane); box-shadow: inset 0 0 0 1px var(--border); position: relative; }
  .dot.none::after { content: ""; position: absolute; left: 3px; right: 3px; top: 8px; height: 1.5px; background: var(--muted); transform: rotate(-45deg); }
  .dot.on { box-shadow: 0 0 0 2px var(--pane), 0 0 0 3.5px var(--c, var(--muted)); }
  .dot:hover:not(.on), .dot:focus-visible { box-shadow: 0 0 0 2px var(--pane), 0 0 0 3.5px var(--border); background-color: var(--c, var(--pane)); }
  .sep { height: 1px; margin: 4px 6px; background: var(--border); }
</style>
