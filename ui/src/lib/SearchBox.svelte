<script lang="ts">
  // Ein Feld für Suche und Befehle (Strg+F, Strg+K). Beim Tippen filtert die Mailliste sofort;
  // darunter stehen die Mailsuche (Eingabe) und passende Befehle, Ordner und Verschiebeziele.
  import { tick, type Snippet } from "svelte";
  import Search from "@lucide/svelte/icons/search";
  import { searchEntries, type Command, type Entry } from "./palette";
  import { addOperator, OPERATORS } from "./search";

  let {
    value = $bindable(""),
    field = $bindable(),
    commands,
    where,
    keep,
    onsearch,
    oninput,
    onescape,
    extra,
  }: {
    value: string;
    field?: HTMLInputElement;
    /** Wird beim Öffnen frisch gebaut, damit die Befehle zum aktuellen Zustand passen. */
    commands: () => Command[];
    /** Name des aktuellen Ordners für die Serversuche, null ohne Ordner. */
    where: string | null;
    /** Text, der nach einem Befehl im Feld bleibt (die laufende Suche), sonst leer. */
    keep: string;
    onsearch: (server: boolean) => void;
    oninput: () => void;
    /** Esc bei laufender Suche: Suche beenden. Gibt true zurück, wenn es etwas zu beenden gab. */
    onescape: () => boolean;
    /** Knöpfe am Ende des Felds (Filter). */
    extra?: Snippet;
  } = $props();

  let open = $state<{ top: number; left: number; width: number } | null>(null);
  let cmds = $state<Command[]>([]);
  let active = $state(-1);
  let list: HTMLElement | undefined = $state();

  const entries = $derived(open ? searchEntries(value, cmds, where) : []);

  $effect(() => {
    value;
    active = value.trim() ? 0 : -1;
  });

  const groupOf = (e: Entry) => (e.kind === "cmd" ? e.cmd.group : "Mails");

  function show() {
    const r = field?.closest(".searchbox")?.getBoundingClientRect();
    if (!r) return;
    cmds = commands();
    const width = Math.min(Math.max(440, r.width), window.innerWidth - 16);
    open = { top: r.bottom + 6, left: Math.max(8, Math.min(r.left, window.innerWidth - width - 8)), width };
  }

  function run(e: Entry, shift = false) {
    if (e.kind === "search") {
      open = null;
      onsearch(shift ? false : e.server);
      return;
    }
    open = null;
    value = keep;
    oninput();
    field?.blur();
    e.cmd.run();
  }

  async function keydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      if (!open) show();
      e.preventDefault();
      const n = entries.length;
      if (!n) return;
      active = e.key === "ArrowDown" ? Math.min(n - 1, active + 1) : Math.max(0, active - 1);
      await tick();
      list?.querySelector(".on")?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (!value.trim() && active < 0) return;
      const pick = entries[active];
      if (e.shiftKey && value.trim()) run({ kind: "search", server: false, label: "", hint: "" }, true);
      else if (pick) run(pick);
    } else if (e.key === "Escape") {
      e.preventDefault();
      if (onescape()) return;
      if (value) { value = ""; oninput(); }
      else { open = null; field?.blur(); }
    }
  }
</script>

<label class="searchbox field"><Search size={18} />
  <input class="search" type="search" bind:this={field} bind:value placeholder="Suche und Befehle" title="Mails durchsuchen oder einen Befehl eingeben (Strg+F)" aria-label="Suche und Befehle"
    role="combobox" aria-expanded={!!open} aria-controls="search-list" aria-activedescendant={active >= 0 ? `search-${active}` : undefined}
    oninput={() => { if (!open) show(); oninput(); }} onfocus={show} onblur={() => (open = null)} onkeydown={keydown} />
  {#if open}
    <div class="searchmenu" style="top: {open.top}px; left: {open.left}px; width: {open.width}px">
      <div class="ops" role="group" aria-label="Suchoperatoren">
        {#each OPERATORS as o (o.insert)}
          <button type="button" tabindex="-1" title={o.label} onmousedown={(e) => e.preventDefault()}
            onclick={() => { value = addOperator(value, o.insert); oninput(); field?.focus(); }}><code>{o.insert}</code></button>
        {/each}
      </div>
      <div class="items" id="search-list" role="listbox" bind:this={list}>
        {#each entries as e, i (e.kind === "cmd" ? e.cmd.id : `search:${e.server}`)}
          {#if i === 0 || groupOf(e) !== groupOf(entries[i - 1])}<div class="group">{groupOf(e)}</div>{/if}
          <button type="button" id="search-{i}" role="option" tabindex="-1" aria-selected={i === active} class:on={i === active}
            onmousedown={(ev) => ev.preventDefault()} onmousemove={() => (active = i)} onclick={(ev) => run(e, ev.shiftKey)}>
            {#if e.kind === "search"}
              <Search size={14} /><span class="label">{e.label}: <b>{value.trim()}</b></span><kbd>{e.hint}</kbd>
            {:else}
              <span class="label">{e.cmd.label}</span>
              {#if e.cmd.shortcut}<kbd>{e.cmd.shortcut}</kbd>{/if}
            {/if}
          </button>
        {:else}
          <div class="none">Nichts gefunden.</div>
        {/each}
      </div>
      <p>Tippen filtert die Liste sofort · <code>-wort</code> schließt aus · Datum als 31.03.2024</p>
    </div>
  {/if}
  {@render extra?.()}
</label>

<style>
  .searchmenu {
    position: fixed; z-index: 15; max-height: 65vh;
    display: flex; flex-direction: column; border-radius: var(--r-xl); overflow: hidden;
    background: var(--pane); box-shadow: var(--shadow-pop); color: var(--text);
  }
  .ops { display: flex; flex-wrap: wrap; gap: 4px; padding: 8px; border-bottom: 1px solid var(--border); }
  .ops button {
    padding: 2px 8px; border: 0; border-radius: 7px; background: var(--soft);
    font: inherit; cursor: pointer;
  }
  .ops button:hover { background: var(--hover); }
  code { font-size: var(--fs-sm); color: var(--accent); }
  .items { overflow-y: auto; padding: 4px 6px; min-height: 0; }
  .group {
    padding: 8px 8px 3px; font-size: var(--fs-sm); font-weight: 600; color: var(--muted);
  }
  .items button {
    display: flex; align-items: center; gap: 8px; width: 100%; padding: 7px 8px; border: 0; border-radius: var(--r-md);
    background: none; color: inherit; font: inherit; font-size: var(--fs-md); text-align: left; cursor: pointer;
  }
  .items button :global(svg) { position: static; color: var(--muted); flex: none; }
  .items button.on { background: var(--accent-soft); }
  .label { flex: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  kbd {
    font: inherit; font-size: var(--fs-xs); color: var(--muted); padding: 1px 6px; flex: none;
    border-radius: 6px; background: var(--soft);
  }
  .none { padding: 12px; color: var(--muted); text-align: center; }
  p { margin: 0; padding: 6px 12px; border-top: 1px solid var(--border); font-size: var(--fs-sm); color: var(--muted); }
</style>
