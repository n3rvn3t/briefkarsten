<script lang="ts">
  // Einträge eines Menüs ein-/ausblenden, sortieren und (wo möglich) mit Text anzeigen.
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";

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
  function move(i: number, by: number) {
    const r = [...items];
    [r[i], r[i + by]] = [r[i + by], r[i]];
    onchange(r, t());
  }
  function setText(id: string, on: boolean) {
    const cur = t().filter((x) => x !== id);
    onchange([...items], on ? [...cur, id] : cur);
  }
</script>

<section class="menued" class:open>
  <button class="head" onclick={() => ontoggle?.()} aria-expanded={open}>
    <span class="chev" class:rot={open}><ChevronRight size={16} /></span>
    <span class="txt"><strong>{title}</strong><span class="hint">{hint}</span></span>
    <span class="count">{items.length} von {all.length}</span>
  </button>
  {#if open}
  <div class="body">
  <ul class="items">
    {#each items as id, i (id)}
      <li>
        <label class="check"><input type="checkbox" checked onchange={() => toggle(id)} /> {labelOf(id)}</label>
        {#if text}
          <span class="seg" role="group" aria-label="Darstellung von {labelOf(id)}">
            <button class:on={!text.includes(id)} onclick={() => setText(id, false)} title="Nur Symbol">Symbol</button>
            <button class:on={text.includes(id)} onclick={() => setText(id, true)} title="Symbol und Text">+ Text</button>
          </span>
        {/if}
        <button class="icon" disabled={i === 0} onclick={() => move(i, -1)} aria-label="{labelOf(id)} nach oben"><ChevronUp size={16} /></button>
        <button class="icon" disabled={i === items.length - 1} onclick={() => move(i, 1)} aria-label="{labelOf(id)} nach unten"><ChevronDown size={16} /></button>
      </li>
    {/each}
    {#each hidden as id (id)}
      <li class="off"><label class="check"><input type="checkbox" onchange={() => toggle(id)} /> {labelOf(id)}</label></li>
    {/each}
  </ul>
  <button class="link" onclick={ondefault}>Standard wiederherstellen</button>
  </div>
  {/if}
</section>

<style>
  .menued { border: 1px solid var(--border); border-radius: var(--r-lg); margin-bottom: 8px; }
  .menued.open { border-color: color-mix(in srgb, var(--accent) 45%, var(--border)); }
  .head { width: 100%; display: flex; align-items: center; gap: 8px; padding: 8px 12px 8px 8px; text-align: left; border-radius: var(--r-lg); }
  .head:hover { background: var(--hover); }
  .chev { display: flex; color: var(--muted); transition: transform 0.15s; }
  .chev.rot { transform: rotate(90deg); }
  .txt { flex: 1; min-width: 0; display: flex; flex-direction: column; font-size: var(--fs-md); }
  .txt strong { font-weight: 600; }
  .hint { color: var(--muted); font-size: var(--fs-md); }
  .count { color: var(--muted); font-size: var(--fs-sm); white-space: nowrap; }
  .body { padding: 2px 14px 12px; border-top: 1px solid var(--border); }
  .items { list-style: none; margin: 0 0 6px; padding: 0; }
  .items li { display: flex; align-items: center; gap: 4px; padding: 4px 0; border-bottom: 1px solid var(--border); }
  .items li.off { color: var(--muted); }
  .check { flex: 1; display: flex; flex-direction: row; align-items: center; gap: 8px; color: inherit; font-size: var(--fs-md); }
  .check input { accent-color: var(--accent-base); }
  .seg { display: inline-flex; border: 1px solid var(--border); border-radius: var(--r-sm); overflow: hidden; margin-right: 6px; }
  .seg button { padding: 2px 8px; font-size: var(--fs-sm); color: var(--muted); }
  .seg button + button { border-left: 1px solid var(--border); }
  .seg button.on { background: var(--accent-soft); color: var(--text); font-weight: 600; }
  .icon { padding: 6px; border-radius: var(--r-md); display: flex; color: var(--muted); }
  .icon:disabled { opacity: 0.35; }
  .link { color: var(--accent); font-size: var(--fs-md); }
</style>
