<script lang="ts">
  // Liste von Absendern und Domains (Datenschutz). Die neuesten stehen oben. Lange Listen
  // zeigen erst wenige Einträge; aufgeklappt scrollen sie in sich und lassen sich filtern.
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import Search from "@lucide/svelte/icons/search";
  import X from "@lucide/svelte/icons/x";

  let { items, empty, removeTitle = "Entfernen", onremove }: {
    items: string[];
    empty: string;
    removeTitle?: string;
    onremove: (item: string) => void;
  } = $props();

  const FEW = 5;
  let open = $state(false);
  let query = $state("");
  const newest = $derived([...items].reverse());
  const long = $derived(items.length > FEW);
  const found = $derived(newest.filter((t) => t.toLowerCase().includes(query.trim().toLowerCase())));
  const shown = $derived(!long ? newest : open ? found : newest.slice(0, FEW));
</script>

{#if items.length}
  {#if long && open}
    <label class="field"><Search size={16} /><input placeholder="{items.length} Einträge durchsuchen" aria-label="Einträge durchsuchen" bind:value={query} /></label>
  {/if}
  <ul class:scroll={long && open}>
    {#each shown as t (t)}
      <li><span class="el" title={t}>{t}</span>
        <button class="ib" onclick={() => onremove(t)} aria-label="{t} entfernen" title={removeTitle}><X size={16} /></button></li>
    {:else}
      <li class="none">Kein Eintrag passt.</li>
    {/each}
  </ul>
  {#if long}
    <button class="more" aria-expanded={open} onclick={() => { open = !open; query = ""; }}>
      {#if open}<ChevronUp size={15} /> Weniger anzeigen{:else}<ChevronDown size={15} /> Alle {items.length} anzeigen{/if}</button>
  {/if}
{:else}
  <p>{empty}</p>
{/if}

<style>
  ul { list-style: none; margin: 0; padding: 0; }
  ul.scroll { max-height: 288px; margin-top: 8px; overflow-y: auto; }
  li { display: flex; align-items: center; gap: 4px; min-height: 36px; border-bottom: 1px solid var(--border); font-size: var(--fs-md); }
  li .el { flex: 1; }
  li .ib { min-width: 30px; height: 30px; color: var(--muted); }
  li.none { color: var(--muted); }
  .more { display: inline-flex; align-items: center; gap: 5px; margin-top: 8px; padding: 0; color: var(--accent); font-size: var(--fs-md); font-weight: 600; }
  p { margin: 8px 0 0; font-size: var(--fs-sm); color: var(--muted); }
</style>
