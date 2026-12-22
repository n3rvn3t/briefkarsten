<script lang="ts" module>
  import type { Component } from "svelte";
  export type MenuItem =
    | { label: string; icon?: Component<{ size?: number }>; action: () => void; disabled?: boolean; danger?: boolean; hint?: string; color?: string; checked?: boolean }
    | { colors: { id: string; color: string; name: string }[]; value: string | null; label: string; pick: (id: string | null) => void }
    | { label: string; icon?: Component<{ size?: number }>; submenu: { label: string; hint?: string; action: () => void; color?: string; checked?: boolean }[]; disabled?: boolean; swatches?: string[] }
    | "sep";
</script>

<script lang="ts">
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Palette from "@lucide/svelte/icons/palette";
  // Kontextmenü an der Mausposition. Schließt bei Klick daneben, Esc, Scrollen.
  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();
  let el = $state<HTMLDivElement>();
  let pos = $state({ left: 0, top: 0 });
  // Offenes Farb-Untermenü (Index des Eintrags) und ob es nach links aufklappt.
  let sub = $state<number | null>(null);
  let flip = $state(false);
  let flyout = $state<HTMLDivElement>();

  // Verzögert schließen, damit man schräg ins Untermenü fahren kann.
  let closeTimer: ReturnType<typeof setTimeout> | undefined;
  function leaveSub() {
    clearTimeout(closeTimer);
    closeTimer = setTimeout(() => (sub = null), 350);
  }

  function openSub(i: number, focus = false) {
    clearTimeout(closeTimer);
    sub = i;
    flip = pos.left + (el?.offsetWidth ?? 0) + 200 > window.innerWidth;
    if (focus) queueMicrotask(() => flyout?.querySelector<HTMLButtonElement>("button")?.focus());
  }

  $effect(() => {
    if (!el) return;
    const r = el.getBoundingClientRect();
    pos = {
      left: Math.max(4, Math.min(x, window.innerWidth - r.width - 4)),
      top: Math.max(4, Math.min(y, window.innerHeight - r.height - 4)),
    };
    el.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus();
  });

  // Untermenü nach oben schieben, wenn es unten aus dem Fenster ragt.
  let shift = $state(0);
  $effect(() => {
    if (!flyout) return;
    shift = 0;
    const r = flyout.getBoundingClientRect();
    shift = Math.min(0, window.innerHeight - 4 - r.bottom);
  });

  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onclose();
    } else if (e.key === "ArrowLeft" && sub !== null && flyout?.contains(document.activeElement)) {
      e.preventDefault();
      const i = sub;
      sub = null;
      el!.querySelector<HTMLButtonElement>(`[data-sub="${i}"]`)?.focus();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const inSub = !!flyout?.contains(document.activeElement);
      const all = inSub
        ? [...flyout!.querySelectorAll<HTMLButtonElement>("button")]
        : [...el!.querySelectorAll<HTMLButtonElement>(":scope > button:not(:disabled), :scope > .subwrap > button")];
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
      {@const current = item.colors.find((c) => c.id === item.value)}
      <div class="subwrap" role="none" onmouseenter={() => openSub(i)} onmouseleave={leaveSub}>
        <button role="menuitem" aria-haspopup="menu" aria-expanded={sub === i} data-sub={i} class:open={sub === i}
          onclick={() => openSub(i, true)} onkeydown={(e) => e.key === "ArrowRight" && (e.preventDefault(), openSub(i, true))}>
          <span class="ic"><Palette size={15} /></span>
          <span class="lbl">{item.label}</span>
          {#if current}<span class="swatch" style:--c={current.color}></span>{/if}
          <ChevronRight size={14} />
        </button>
        {#if sub === i}
          <div class="flyout" class:flip role="menu" aria-label={item.label} bind:this={flyout} style:translate="0 {shift}px">
            <button role="menuitemradio" aria-checked={!item.value} onclick={() => pickColor(item, null)}>
              <span class="dot none"></span><span class="lbl">Keine Farbe</span>
            </button>
            {#each item.colors as c (c.id)}
              <button role="menuitemradio" aria-checked={item.value === c.id} onclick={() => pickColor(item, c.id)}>
                <span class="dot" class:on={item.value === c.id} style:--c={c.color}></span><span class="lbl">{c.name}</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {:else if "submenu" in item}
      <div class="subwrap" role="none" onmouseenter={() => !item.disabled && openSub(i)} onmouseleave={leaveSub}>
        <button role="menuitem" aria-haspopup="menu" aria-expanded={sub === i} data-sub={i} class:open={sub === i} disabled={item.disabled}
          onclick={() => openSub(i, true)} onkeydown={(e) => e.key === "ArrowRight" && (e.preventDefault(), openSub(i, true))}>
          <span class="ic">{#if item.icon}<item.icon size={15} />{/if}</span>
          <span class="lbl">{item.label}</span>
          {#each item.swatches ?? [] as c, k (k)}<span class="swatch" style:--c={c}></span>{/each}
          <ChevronRight size={14} />
        </button>
        {#if sub === i}
          <div class="flyout" class:flip role="menu" aria-label={item.label} bind:this={flyout} style:translate="0 {shift}px">
            {#each item.submenu as s, j (j)}
              <button role={s.checked === undefined ? "menuitem" : "menuitemcheckbox"} aria-checked={s.checked}
                onclick={() => { onclose(); s.action(); }}>
                {#if s.color}<span class="dot" class:on={s.checked} style:--c={s.color}></span>
                {:else if item.submenu.some((x) => x.color)}<span class="dot blank"></span>{/if}
                <span class="lbl">{s.label}</span>{#if s.hint}<span class="hint">{s.hint}</span>{/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {:else}
      <button role={item.checked === undefined ? "menuitem" : "menuitemcheckbox"} aria-checked={item.checked}
        class:danger={item.danger} disabled={item.disabled} onclick={() => run(item)}>
        <span class="ic">{#if item.color}<span class="dot" class:on={item.checked} style:--c={item.color}></span>{:else if item.icon}<item.icon size={15} />{/if}</span>
        <span class="lbl">{item.label}</span>
        {#if item.hint}<span class="hint">{item.hint}</span>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .ctx {
    position: fixed; z-index: 30; min-width: 230px; width: max-content; max-width: calc(100vw - 8px); padding: 5px; white-space: nowrap;
    background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-pop); display: flex; flex-direction: column; outline: none;
  }
  button {
    display: flex; align-items: center; gap: 10px; padding: 6px 10px; border-radius: var(--r-sm); text-align: left; font-size: var(--fs-md);
  }
  button:hover:not(:disabled), button:focus-visible { background: var(--hover); outline: none; }
  button:disabled { opacity: 0.45; cursor: default; }
  .ic { display: flex; width: 16px; color: var(--muted); }
  .lbl { flex: 1; }
  .hint { color: var(--muted); font-size: var(--fs-sm); }
  .danger .lbl, .danger .ic { color: var(--danger); }
  .subwrap { position: relative; display: flex; flex-direction: column; }
  .subwrap > button.open { background: var(--hover); }
  .subwrap > button :global(svg:last-child) { color: var(--muted); }
  .swatch { width: 10px; height: 10px; border-radius: 50%; background: var(--c); }
  .flyout {
    position: absolute; left: calc(100% + 2px); top: -5px; min-width: 170px; padding: 4px; white-space: nowrap;
    background: var(--pane); border-radius: var(--r-lg);
    box-shadow: var(--shadow-pop); display: flex; flex-direction: column;
  }
  .flyout.flip { left: auto; right: calc(100% + 2px); }
  /* Brücke über den Spalt, damit das Untermenü beim Hinüberfahren offen bleibt. */
  .flyout::before { content: ""; position: absolute; top: 0; bottom: 0; left: -8px; width: 8px; }
  .flyout.flip::before { left: auto; right: -8px; }
  .flyout button[aria-checked="true"] .lbl { font-weight: 600; }
  .flyout .hint { margin-left: 16px; }
  .dot {
    width: 14px; height: 14px; border-radius: 50%; background: var(--c); flex: none;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .dot.none { background: var(--pane); box-shadow: inset 0 0 0 1px var(--border); position: relative; }
  .dot.none::after { content: ""; position: absolute; left: 2px; right: 2px; top: 6px; height: 1.5px; background: var(--muted); transform: rotate(-45deg); }
  .dot.blank { background: none; box-shadow: none; }
  .dot.on { box-shadow: 0 0 0 2px var(--pane), 0 0 0 3px var(--c); }
  .sep { height: 1px; margin: 4px 6px; background: var(--border); }
</style>
