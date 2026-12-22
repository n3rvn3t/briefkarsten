<script lang="ts">
  // Spalten der Tabelle ein- und ausschalten und in die gewünschte Reihenfolge bringen: am Griff
  // ziehen oder mit Pfeil hoch/runter auf dem Griff. Steht im Ansicht-Menü und in den Einstellungen.
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import { columnDef, defaultColumns, moveColumn, toggleColumn, type ColumnId } from "./columns";
  import { arrowTarget, dragRow } from "./reorder";
  import { save, settings } from "./settings.svelte";

  let { hints = false }: { hints?: boolean } = $props();

  let list = $state<HTMLUListElement>();
  let drag = $state<{ id: ColumnId; before: ColumnId | null } | null>(null);

  function set(next: typeof settings.columns) {
    settings.columns = next;
    save();
  }

  function down(e: PointerEvent, id: ColumnId) {
    if (e.button !== 0) return;
    drag = { id, before: id };
    dragRow(e, list, (before) => (drag = { id, before: before as ColumnId | null }), (before) => {
      drag = null;
      if (before !== undefined) set(moveColumn(settings.columns, id, before as ColumnId | null));
    });
  }

  function keys(e: KeyboardEvent, i: number) {
    const ids = settings.columns.map((c) => c.id);
    const to = arrowTarget(e.key, ids, i);
    if (to === undefined) return;
    set(moveColumn(settings.columns, ids[i], to as ColumnId | null));
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<ul class="cols" bind:this={list}>
  {#each settings.columns as c, i (c.id)}
    {@const def = columnDef(c.id)}
    <li data-id={c.id} class:moving={drag?.id === c.id} class:before={drag && drag.before === c.id && drag.id !== c.id}
      class:after={drag && drag.before === null && i === settings.columns.length - 1 && drag.id !== c.id}>
      <button type="button" class="grab" aria-label="{def.label} verschieben, Platz {i + 1} von {settings.columns.length} (Pfeil hoch und runter)" title="Ziehen zum Verschieben"
        onpointerdown={(e) => down(e, c.id)} onkeydown={(e) => keys(e, i)}><GripVertical size={16} /></button>
      <label title={def.hint}><span class="name">{def.label}{#if def.hint && hints}<small>{def.hint}</small>{/if}</span>
        <input type="checkbox" class="switch" checked={c.on} disabled={c.on && settings.columns.filter((x) => x.on).length === 1}
          onchange={() => set(toggleColumn(settings.columns, c.id))} /></label>
    </li>
  {/each}
</ul>
<button type="button" class="reset" onclick={() => set(defaultColumns())}>Standard wiederherstellen</button>

<style>
  .cols { list-style: none; margin: 0; padding: 0; }
  li { position: relative; display: flex; align-items: center; min-height: 34px; border-radius: var(--r-md); }
  li:hover { background: var(--hover); }
  li.moving { opacity: 0.45; }
  li.before::before, li.after::after { content: ""; position: absolute; left: 6px; right: 6px; height: 2px; border-radius: 1px; background: var(--accent); }
  li.before::before { top: -1px; }
  li.after::after { bottom: -1px; }
  .grab { flex: none; display: flex; align-items: center; justify-content: center; width: 30px; height: 32px; padding: 0; border-radius: var(--r-sm); color: var(--muted); cursor: grab; touch-action: none; }
  label { flex: 1; display: flex; flex-direction: row; align-items: center; gap: 12px; min-width: 0; padding: 4px 10px 4px 2px; font-size: var(--fs-base); font-weight: 500; color: var(--text); cursor: pointer; }
  .name { flex: 1; min-width: 0; }
  small { display: block; font-size: var(--fs-sm); font-weight: 400; color: var(--muted); }
  .reset { margin: 4px 0 0; padding: 7px 10px; border-radius: var(--r-md); color: var(--accent); font-size: var(--fs-md); font-weight: 600; }
  .reset:hover { background: var(--hover); }
</style>
