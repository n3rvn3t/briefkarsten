<script lang="ts">
  // Kopf der Tabelle: Klick sortiert, Ziehen verschiebt die Spalte, Ziehen an der Kante ändert die
  // Breite, Rechtsklick öffnet die Spaltenauswahl. Tastatur: Alt+Pfeil links/rechts verschiebt.
  import Mail from "@lucide/svelte/icons/mail";
  import Flag from "@lucide/svelte/icons/flag";
  import Paperclip from "@lucide/svelte/icons/paperclip";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
  import { columnDef, moveColumn, resizeColumns, stepColumn, type ColumnId, type ColumnState } from "./columns";
  import { save, settings } from "./settings.svelte";
  import type { SortBy } from "./sort";

  let { cols, recipients = false, onsort, onmenu }: {
    /** Sichtbare Spalten in ihrer Reihenfolge. */
    cols: ColumnState[];
    /** Gesendet, Entwürfe, Postausgang: die Spalte „Von“ zeigt Empfänger. */
    recipients?: boolean;
    onsort: (by: SortBy) => void;
    onmenu: (e: MouseEvent) => void;
  } = $props();

  const ICONS: Partial<Record<ColumnId, typeof Mail>> = { unread: Mail, flag: Flag, attachment: Paperclip, importance: CircleAlert };
  const labelOf = (id: ColumnId) => (id === "from" && recipients ? "An" : columnDef(id).label);
  const sortOf = (id: ColumnId): SortBy | undefined => (id === "from" && recipients ? "to" : columnDef(id).sort);

  let el = $state<HTMLDivElement>();
  let drag = $state<{ id: ColumnId; x: number; y: number; before: ColumnId | null } | null>(null);
  // Nach dem Ziehen kommt noch ein Klick; der soll nicht sortieren.
  let moved = false;

  const cells = () => [...(el?.querySelectorAll<HTMLElement>(".th") ?? [])];

  function track(move: (e: PointerEvent) => void, end: (ok: boolean) => void) {
    const stop = (ok: boolean) => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", up);
      removeEventListener("pointercancel", cancel);
      removeEventListener("keydown", esc, true);
      document.documentElement.classList.remove("dragging-column");
      end(ok);
    };
    const up = () => stop(true), cancel = () => stop(false);
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.stopPropagation(); stop(false); } };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
    addEventListener("pointercancel", cancel);
    addEventListener("keydown", esc, true);
  }

  function startMove(e: PointerEvent, id: ColumnId) {
    moved = false;
    if (e.button !== 0) return;
    const sx = e.clientX;
    track((m) => {
      if (!drag && Math.abs(m.clientX - sx) < 5) return;
      moved = true;
      document.documentElement.classList.add("dragging-column");
      const hit = cells().find((c) => { const b = c.getBoundingClientRect(); return m.clientX < b.left + b.width / 2; });
      drag = { id, x: m.clientX, y: m.clientY, before: (hit?.dataset.id as ColumnId | undefined) ?? null };
    }, (ok) => {
      if (ok && drag) {
        const last = cols[cols.length - 1].id;
        // Ganz hinten heißt: hinter die letzte sichtbare Spalte.
        const rest = settings.columns.filter((c) => c.id !== id);
        const before = drag.before ?? (last === id ? undefined : rest[rest.findIndex((c) => c.id === last) + 1]?.id ?? null);
        if (before !== undefined) settings.columns = moveColumn(settings.columns, id, before);
        save();
      }
      drag = null;
    });
  }

  function startResize(e: PointerEvent, i: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const before = settings.columns;
    const px: Partial<Record<ColumnId, number>> = {};
    for (const c of cells()) px[c.dataset.id as ColumnId] = c.getBoundingClientRect().width;
    const sx = e.clientX;
    track((m) => (settings.columns = resizeColumns(before, px, cols[i].id, cols[i + 1].id, m.clientX - sx)),
      (ok) => { if (ok) save(); else settings.columns = before; });
  }

  function keys(e: KeyboardEvent, id: ColumnId) {
    if (!e.altKey || (e.key !== "ArrowLeft" && e.key !== "ArrowRight")) return;
    e.preventDefault();
    e.stopPropagation();
    settings.columns = stepColumn(settings.columns, cols, id, e.key === "ArrowLeft" ? -1 : 1);
    save();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="thead" bind:this={el} oncontextmenu={(e) => { e.preventDefault(); onmenu(e); }}>
  <span></span>
  {#each cols as c, i (c.id)}
    {@const Icon = ICONS[c.id]}
    {@const by = sortOf(c.id)}
    {@const on = !!by && settings.sortBy === by}
    <div class="th" data-id={c.id} class:icon={columnDef(c.id).icon} class:right={c.id === "date"} class:moving={drag?.id === c.id}
      class:before={drag && drag.before === c.id && drag.id !== c.id}
      class:after={drag && drag.before === null && i === cols.length - 1 && drag.id !== c.id}>
      <button class:sorted={on} aria-label="{labelOf(c.id)}{on ? (settings.sortAsc ? ', aufsteigend sortiert' : ', absteigend sortiert') : ''}"
        title="{labelOf(c.id)}{by ? ': Klick sortiert' : ''}, Ziehen verschiebt, Rechtsklick zeigt alle Spalten"
        onpointerdown={(e) => startMove(e, c.id)} onkeydown={(e) => keys(e, c.id)}
        onclick={() => { if (!moved && by) onsort(by); moved = false; }}>
        {#if Icon}<Icon size={14} />{:else}<span class="el">{labelOf(c.id)}</span>{/if}
        {#if on}{#if settings.sortAsc}<ArrowUp size={13} />{:else}<ArrowDown size={13} />{/if}{/if}
      </button>
      {#if i < cols.length - 1}<span class="grip" title="Breite ändern" onpointerdown={(e) => startResize(e, i)}></span>{/if}
    </div>
  {/each}
</div>
{#if drag}<div class="thghost" style:left="{drag.x}px" style:top="{drag.y}px" aria-hidden="true">{labelOf(drag.id)}</div>{/if}
