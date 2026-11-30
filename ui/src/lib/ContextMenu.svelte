<script lang="ts" module>
  import type { Component } from "svelte";
  export type MenuItem =
    | { label: string; icon?: Component<{ size?: number }>; action: () => void; disabled?: boolean; danger?: boolean; hint?: string }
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

  function run(item: Exclude<MenuItem, "sep">) {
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
  .sep { height: 1px; margin: 4px 6px; background: var(--border); }
</style>
