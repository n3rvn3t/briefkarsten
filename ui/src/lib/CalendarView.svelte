<script lang="ts">
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import X from "@lucide/svelte/icons/x";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import { deleteEvent, listEvents, saveEvent } from "./api";
  import { WEEKDAYS, byDay, fromForm, isoDate, monthGrid, newEvent, timeOf, toForm, type EventForm } from "./calendar";
  import type { CalEvent } from "./types";

  let month = $state(new Date(new Date().getFullYear(), new Date().getMonth(), 1));
  let events = $state<CalEvent[]>([]);
  let form = $state<EventForm | null>(null);
  let error = $state<string | null>(null);
  let saving = $state(false);

  const days = $derived(monthGrid(month));
  const map = $derived(byDay(events));
  const today = isoDate(new Date());
  const title = $derived(month.toLocaleDateString("de-DE", { month: "long", year: "numeric" }));

  async function load() {
    // Ganzes Raster plus einen Tag Rand (Ganztägiges liegt in UTC).
    const from = Math.floor(days[0].getTime() / 1000) - 86400;
    const to = Math.floor(days[41].getTime() / 1000) + 2 * 86400;
    try {
      events = await listEvents(from, to);
    } catch (e) {
      error = String(e);
    }
  }
  $effect(() => {
    void days;
    load();
  });

  const shift = (n: number) => (month = new Date(month.getFullYear(), month.getMonth() + n, 1));

  function open(ev: CalEvent) {
    error = null;
    form = toForm(ev);
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!form) return;
    saving = true;
    error = null;
    try {
      await saveEvent(fromForm($state.snapshot(form)));
      form = null;
      await load();
    } catch (err) {
      error = String(err);
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!form?.id) return;
    try {
      await deleteEvent(form.id);
      form = null;
      await load();
    } catch (err) {
      error = String(err);
    }
  }

  // Beginn verschoben: Ende mitziehen, wenn es sonst davor läge.
  function startChanged() {
    if (form && form.endDate < form.startDate) form.endDate = form.startDate;
    if (form && !form.allDay && form.endDate === form.startDate && form.endTime <= form.startTime) {
      const [h, m] = form.startTime.split(":").map(Number);
      form.endTime = `${String(Math.min(23, h + 1)).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
    }
  }
</script>

<div class="cal">
  <section class="month" aria-label="Kalender">
    <header>
      <h2>{title}</h2>
      <div class="nav">
        <button onclick={() => shift(-1)} aria-label="Vorheriger Monat"><ChevronLeft size={18} /></button>
        <button class="today" onclick={() => (month = new Date(new Date().getFullYear(), new Date().getMonth(), 1))}>Heute</button>
        <button onclick={() => shift(1)} aria-label="Nächster Monat"><ChevronRight size={18} /></button>
      </div>
      <button class="new" onclick={() => open(newEvent(today))}><Plus size={16} /> Neuer Termin</button>
    </header>
    <div class="grid">
      {#each WEEKDAYS as w (w)}<div class="wd">{w}</div>{/each}
      {#each days as d (d.getTime())}
        {@const key = isoDate(d)}
        {@const list = map.get(key) ?? []}
        <div class="day" class:other={d.getMonth() !== month.getMonth()} class:today={key === today}>
          <button class="num" onclick={() => open(newEvent(key))} title="Neuer Termin am {d.toLocaleDateString('de-DE')}">{d.getDate()}</button>
          {#each list.slice(0, 3) as ev (ev.id)}
            <button class="ev" class:allday={ev.all_day} class:sel={form?.id === ev.id} onclick={() => open(ev)} title={ev.title}>
              {#if !ev.all_day}<span class="t">{timeOf(ev.start)}</span>{/if}{ev.title}
            </button>
          {/each}
          {#if list.length > 3}<span class="more">+{list.length - 3} weitere</span>{/if}
        </div>
      {/each}
    </div>
  </section>

  {#if form}
    <section class="detail" aria-label="Termin">
      {#key form.id}
        <form class="enter" onsubmit={submit}>
          <div class="head">
            <h2>{form.id ? "Termin" : "Neuer Termin"}</h2>
            <button type="button" class="close" onclick={() => (form = null)} aria-label="Schließen"><X size={18} /></button>
          </div>
          <!-- svelte-ignore a11y_autofocus -->
          <label>Titel<input bind:value={form.title} autofocus={!form.id} /></label>
          <label class="check"><input type="checkbox" bind:checked={form.allDay} /> Ganztägig</label>
          <div class="dt">
            <label>Beginn<input type="date" bind:value={form.startDate} onchange={startChanged} required /></label>
            {#if !form.allDay}<label>&nbsp;<input type="time" bind:value={form.startTime} onchange={startChanged} required /></label>{/if}
          </div>
          <div class="dt">
            <label>Ende<input type="date" bind:value={form.endDate} min={form.startDate} required /></label>
            {#if !form.allDay}<label>&nbsp;<input type="time" bind:value={form.endTime} required /></label>{/if}
          </div>
          <label>Ort<input bind:value={form.location} /></label>
          <label>Beschreibung<textarea bind:value={form.description} rows="5"></textarea></label>
          {#if form.organizer}<p class="hint">Einladung von {form.organizer}</p>{/if}
          {#if error}<div class="error" role="alert">{error}</div>{/if}
          <div class="actions">
            <button type="submit" class="primary" disabled={saving}>{saving ? "Wird gespeichert …" : "Speichern"}</button>
            {#if form.id}<button type="button" class="danger" onclick={remove}><Trash2 size={15} /> Löschen</button>{/if}
          </div>
          {#if form.location}<p class="hint"><MapPin size={12} /> {form.location}</p>{/if}
        </form>
      {/key}
    </section>
  {:else if error}
    <div class="error float" role="alert">{error}</div>
  {/if}
</div>

<style>
  .cal { flex: 1; display: flex; min-width: 0; min-height: 0; background: var(--pane); }
  .month { flex: 1; display: flex; flex-direction: column; min-width: 0; padding: 12px 16px 16px; }
  header { display: flex; align-items: center; gap: 14px; margin-bottom: 10px; }
  h2 { margin: 0; font-size: 20px; font-weight: 600; min-width: 190px; }
  .nav { display: inline-flex; align-items: center; gap: 2px; }
  .nav button { display: flex; align-items: center; padding: 5px 8px; border-radius: 6px; }
  .nav button:hover { background: var(--hover); }
  .nav .today { border: 1px solid var(--border); font-size: 13px; padding: 4px 12px; }
  .new { margin-left: auto; display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 8px; background: var(--accent-base); color: #fff; }
  .new:hover { filter: brightness(1.1); }
  .grid { flex: 1; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-template-rows: auto repeat(6, minmax(0, 1fr)); border-top: 1px solid var(--border); border-left: 1px solid var(--border); min-height: 0; }
  .wd { padding: 6px 8px; font-size: 12px; font-weight: 600; color: var(--muted); border-right: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .day { display: flex; flex-direction: column; gap: 2px; padding: 4px; min-height: 0; overflow: hidden; border-right: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .day.other { background: color-mix(in srgb, var(--bg) 60%, transparent); }
  .day.other .num { color: var(--muted); }
  .num { align-self: flex-start; min-width: 24px; height: 24px; padding: 0 6px; border-radius: 12px; font-size: 13px; }
  .num:hover { background: var(--hover); }
  .day.today .num { background: var(--accent-base); color: #fff; font-weight: 600; }
  .ev {
    display: block; width: 100%; padding: 1px 6px; border-radius: 4px; font-size: 12px; text-align: left;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; background: var(--accent-soft); color: var(--text);
    border-left: 3px solid var(--accent);
  }
  .ev.allday { background: var(--accent-base); color: #fff; border-left-color: transparent; }
  .ev.sel { outline: 2px solid var(--accent); outline-offset: -1px; }
  .ev .t { color: var(--muted); margin-right: 4px; font-variant-numeric: tabular-nums; }
  .more { font-size: 11px; color: var(--muted); padding-left: 6px; }
  .detail { width: 340px; flex: none; overflow-y: auto; padding: 16px 20px; border-left: 1px solid var(--border); }
  form { display: flex; flex-direction: column; gap: 10px; }
  .head { display: flex; align-items: center; justify-content: space-between; }
  .close { display: flex; padding: 4px; border-radius: 6px; color: var(--muted); }
  .close:hover { background: var(--hover); }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--muted); }
  label.check { flex-direction: row; align-items: center; gap: 8px; color: var(--text); }
  .dt { display: flex; gap: 8px; }
  .dt label { flex: 1; }
  input:not([type="checkbox"]), textarea {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: 6px; resize: vertical; min-width: 0;
  }
  input:focus, textarea:focus { outline: none; border-color: var(--accent); }
  .actions { display: flex; gap: 8px; }
  .actions button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; border: 1px solid var(--border); border-radius: 6px; }
  .actions .primary { background: var(--accent-base); border-color: var(--accent-base); color: #fff; }
  .actions .danger { color: #c50f1f; }
  .hint { display: flex; align-items: center; gap: 4px; margin: 0; font-size: 12px; color: var(--muted); }
  .error { background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 4px; font-size: 13px; }
  .error.float { position: absolute; right: 24px; bottom: 24px; }
</style>
