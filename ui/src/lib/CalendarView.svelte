<script lang="ts">
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import X from "@lucide/svelte/icons/x";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import { deleteEvent, listEvents, saveEvent } from "./api";
  import {
    CAL_MODES, WEEKDAYS, byDay, fromForm, isoDate, layoutDay, moveEvent, newAllDayEvent, newEvent, newEventAt, newEventRange, shiftAnchor, snapMinutes, timeOf, toForm,
    viewDays, viewTitle, type CalMode, type EventForm,
  } from "./calendar";
  import { save, settings } from "./settings.svelte";
  import type { CalEvent } from "./types";

  /** Höhe einer Stunde im Zeitraster (px). */
  const HOUR = 48;
  const HOURS = Array.from({ length: 24 }, (_, h) => h);

  let anchor = $state(new Date());
  let events = $state<CalEvent[]>([]);
  let form = $state<EventForm | null>(null);
  let error = $state<string | null>(null);
  let saving = $state(false);
  let now = $state(new Date());
  let scroller = $state<HTMLElement | null>(null);

  const mode = $derived<CalMode>(settings.calView ?? "month");
  const days = $derived(viewDays(mode, anchor));
  const map = $derived(byDay(events));
  const today = $derived(isoDate(now));
  const title = $derived(viewTitle(mode, anchor));
  const nowMinutes = $derived(now.getHours() * 60 + now.getMinutes());

  // Linie für „jetzt“ jede Minute nachziehen.
  $effect(() => {
    const t = setInterval(() => (now = new Date()), 60_000);
    return () => clearInterval(t);
  });

  async function load() {
    // Ganzer Zeitraum plus einen Tag Rand (Ganztägiges liegt in UTC).
    const from = Math.floor(days[0].getTime() / 1000) - 86400;
    const to = Math.floor(days[days.length - 1].getTime() / 1000) + 2 * 86400;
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

  // Zeitraster beim Wechsel der Ansicht auf den Arbeitstag (ab 7 Uhr) stellen.
  $effect(() => {
    if (scroller && mode !== "month") scroller.scrollTop = 7 * HOUR;
  });

  function setMode(m: CalMode) {
    settings.calView = m;
    save();
  }

  const shift = (n: number) => (anchor = shiftAnchor(mode, anchor, n));

  // Tag im Monat anklicken: in die Tagesansicht springen.
  function openDay(d: Date) {
    anchor = d;
    setMode("day");
  }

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

  // Leere Stelle im Zeitraster: Klick legt einen Termin zur vollen Stunde an,
  // Ziehen mit gedrückter Maustaste genau für den markierten Zeitraum (15-Minuten-Raster).
  let drag = $state<{ day: string; a: number; b: number; y0: number; moved: boolean } | null>(null);

  function slotDown(e: PointerEvent, day: string) {
    if (e.button !== 0 || e.target !== e.currentTarget) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const m = snapMinutes(e.offsetY, HOUR);
    drag = { day, a: Math.min(m, 1425), b: m, y0: e.offsetY, moved: false };
  }

  function slotMove(e: PointerEvent) {
    if (!drag) return;
    const y = e.clientY - (e.currentTarget as HTMLElement).getBoundingClientRect().top;
    if (Math.abs(y - drag.y0) > 4) drag.moved = true;
    drag.b = snapMinutes(y, HOUR);
  }

  function slotUp() {
    if (!drag) return;
    const d = drag;
    drag = null;
    if (!d.moved) open(newEventAt(d.day, Math.min(23, Math.floor(d.y0 / HOUR))));
    else open(newEventRange(d.day, d.a, d.b));
  }

  // Solange ein neuer Termin bearbeitet wird, bleibt sein Zeitraum im Raster markiert
  // (und folgt geänderten Uhrzeiten im Formular).
  const toMin = (t: string) => { const [h, m] = t.split(":").map(Number); return h * 60 + m; };
  const pending = $derived(
    form && !form.id && !form.allDay && form.endDate === form.startDate && /^\d\d:\d\d$/.test(form.startTime) && /^\d\d:\d\d$/.test(form.endTime)
      ? { day: form.startDate, from: toMin(form.startTime), to: Math.max(toMin(form.endTime), toMin(form.startTime) + 15) }
      : null,
  );

  // Termine verschieben: Termin anfassen und auf einen anderen Tag bzw. eine andere Uhrzeit ziehen.
  // Ziele tragen data-day (und data-kind="time" im Zeitraster, dort zählt auch die Uhrzeit).
  // Serientermine bleiben fest, weil sonst unklar wäre, ob nur dieser oder alle gemeint sind.
  let mv = $state<{ ev: CalEvent; x0: number; y0: number; grab: number; moved: boolean; day: string | null; min: number | null } | null>(null);
  let swallowClick = false;

  function evDown(e: PointerEvent, ev: CalEvent) {
    if (e.button !== 0 || ev.recurring) return;
    e.stopPropagation();
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    mv = { ev, x0: e.clientX, y0: e.clientY, grab: e.clientY - el.getBoundingClientRect().top, moved: false, day: null, min: null };
  }

  function evMove(e: PointerEvent) {
    if (!mv) return;
    if (!mv.moved && Math.hypot(e.clientX - mv.x0, e.clientY - mv.y0) < 5) return;
    mv.moved = true;
    const t = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>("[data-day]");
    mv.day = t?.dataset.day ?? null;
    mv.min = t && t.dataset.kind === "time" && !mv.ev.all_day
      ? Math.min(1425, snapMinutes(e.clientY - t.getBoundingClientRect().top - mv.grab, HOUR))
      : null;
  }

  async function evUp() {
    const m = mv;
    mv = null;
    if (!m?.moved) return;
    swallowClick = true;
    setTimeout(() => (swallowClick = false), 50);
    if (!m.day) return;
    const moved = moveEvent(m.ev, m.day, m.min);
    if (moved.start === m.ev.start && moved.end === m.ev.end) return;
    events = events.map((x) => (x.id === moved.id ? moved : x));
    if (form?.id === moved.id) form = toForm(moved);
    try {
      await saveEvent(moved);
    } catch (err) {
      error = String(err);
    }
    await load();
  }

  function evClick(ev: CalEvent) {
    if (swallowClick) { swallowClick = false; return; }
    open(ev);
  }

  /** Handler für alles, was sich ziehen lässt. */
  const draggable = (ev: CalEvent) => ({
    onpointerdown: (e: PointerEvent) => evDown(e, ev),
    onpointermove: evMove,
    onpointerup: evUp,
    onpointercancel: () => (mv = null),
    onclick: () => evClick(ev),
  });
  const dropHere = (key: string) => !!mv?.moved && mv.day === key && mv.min === null;

  // Neuer ganztägiger Termin bleibt im Ganztägig-Feld markiert, solange er bearbeitet wird.
  const pendingAllDay = (key: string) => !!form && !form.id && form.allDay && key >= form.startDate && key <= (form.endDate || form.startDate);

  const fmtMin = (m: number) => `${String(Math.floor(m / 60) % 24).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;

  const weekdayShort = (d: Date) => WEEKDAYS[(d.getDay() + 6) % 7];
</script>

<div class="cal">
  <section class="month" aria-label="Kalender">
    <header>
      <div class="nav">
        <button onclick={() => shift(-1)} aria-label="Zurück"><ChevronLeft size={18} /></button>
        <button class="today" onclick={() => (anchor = new Date())}>Heute</button>
        <button onclick={() => shift(1)} aria-label="Weiter"><ChevronRight size={18} /></button>
      </div>
      <h2>{title}</h2>
      <div class="modes" role="tablist" aria-label="Ansicht">
        {#each CAL_MODES as m (m.id)}
          <button role="tab" aria-selected={mode === m.id} onclick={() => setMode(m.id)}>{m.label}</button>
        {/each}
      </div>
      <button class="new" onclick={() => open(newEvent(mode === "month" ? today : isoDate(days.find((d) => isoDate(d) === today) ?? days[0])))}><Plus size={16} /> Neuer Termin</button>
    </header>

    {#if mode === "month"}
      <div class="grid">
        {#each WEEKDAYS as w (w)}<div class="wd">{w}</div>{/each}
        {#each days as d (d.getTime())}
          {@const key = isoDate(d)}
          {@const list = map.get(key) ?? []}
          <div class="day" class:other={d.getMonth() !== anchor.getMonth()} class:today={key === today} class:drop={dropHere(key)} data-day={key}>
            <button class="num" onclick={() => openDay(d)} ondblclick={() => open(newEvent(key))} title="Tagesansicht für {d.toLocaleDateString('de-DE')} (Doppelklick: neuer Termin)">{d.getDate()}</button>
            {#each list.slice(0, 3) as ev (ev.id)}
              <button class="ev" class:allday={ev.all_day} class:sel={form?.id === ev.id} class:dragging={mv?.moved && mv.ev.id === ev.id}
                class:fixed={ev.recurring} {...draggable(ev)} title={ev.recurring ? `${ev.title} (Serientermin, im Formular ändern)` : ev.title}>
                {#if !ev.all_day}<span class="t">{timeOf(ev.start)}</span>{/if}{ev.title}
              </button>
            {/each}
            {#if list.length > 3}<button class="more" onclick={() => openDay(d)}>+{list.length - 3} weitere</button>{/if}
          </div>
        {/each}
      </div>
    {:else}
      <div class="tg" style:--n={days.length}>
        <div class="tghead">
          <div class="gutter"></div>
          {#each days as d (d.getTime())}
            {@const key = isoDate(d)}
            <div class="colhead" class:today={key === today}>
              <span class="wdn">{weekdayShort(d)}</span>
              <button class="num" onclick={() => openDay(d)} title="Tagesansicht">{d.getDate()}</button>
            </div>
          {/each}
          <div class="gutter allday-label">ganztägig</div>
          {#each days as d (d.getTime())}
            {@const key = isoDate(d)}
            <!-- Klick auf eine freie Stelle legt einen ganztägigen Termin an. -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
            <div class="alldaycol" class:drop={dropHere(key)} class:pending={pendingAllDay(key)} data-day={key} title="Klicken: ganztägiger Termin am {d.toLocaleDateString('de-DE')}"
              onclick={(e) => e.target === e.currentTarget && open(newAllDayEvent(key))}>
              {#each (map.get(key) ?? []).filter((e) => e.all_day) as ev (ev.id)}
                <button class="ev allday" class:sel={form?.id === ev.id} class:dragging={mv?.moved && mv.ev.id === ev.id} class:fixed={ev.recurring}
                  {...draggable(ev)} title={ev.title}>{ev.title}</button>
              {/each}
            </div>
          {/each}
        </div>
        <div class="tgbody" bind:this={scroller}>
          <div class="hours" style:height="{24 * HOUR}px">
            {#each HOURS as h (h)}<div class="hour" style:top="{h * HOUR}px">{h ? `${String(h).padStart(2, "0")}:00` : ""}</div>{/each}
          </div>
          {#each days as d (d.getTime())}
            {@const key = isoDate(d)}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="col" class:today={key === today} class:drop={dropHere(key)} data-day={key} data-kind="time" style:height="{24 * HOUR}px"
              onpointerdown={(e) => slotDown(e, key)} onpointermove={slotMove} onpointerup={slotUp} onpointercancel={() => (drag = null)}>
              {#each layoutDay(events, key) as p (p.ev.id)}
                <button class="tev" class:sel={form?.id === p.ev.id} class:dragging={mv?.moved && mv.ev.id === p.ev.id} class:fixed={p.ev.recurring}
                  {...draggable(p.ev)} title="{timeOf(p.ev.start)}–{timeOf(p.ev.end)} {p.ev.title}"
                  style:top="{(p.top / 60) * HOUR}px" style:height="{Math.max(18, (p.height / 60) * HOUR - 2)}px"
                  style:left="calc({(p.col / p.cols) * 100}% + 2px)" style:width="calc({100 / p.cols}% - 4px)">
                  <span class="tt">{p.ev.title || "(ohne Titel)"}</span>
                  {#if p.height >= 45}<span class="t">{timeOf(p.ev.start)}–{timeOf(p.ev.end)}</span>{/if}
                  {#if p.height >= 75 && p.ev.location}<span class="t">{p.ev.location}</span>{/if}
                </button>
              {/each}
              {#if mv?.moved && mv.day === key && mv.min !== null}
                {@const dur = Math.max(15, Math.round((mv.ev.end - mv.ev.start) / 60))}
                <div class="dragsel" style:top="{(mv.min / 60) * HOUR}px" style:height="{(Math.min(dur, 1440 - mv.min) / 60) * HOUR}px" aria-hidden="true">
                  {fmtMin(mv.min)}–{fmtMin(Math.min(1440, mv.min + dur))} {mv.ev.title}
                </div>
              {/if}
              {#if drag?.moved && drag.day === key}
                {@const from = Math.min(drag.a, drag.b)}
                {@const to = Math.max(Math.max(drag.a, drag.b), from + 15)}
                <div class="dragsel" style:top="{(from / 60) * HOUR}px" style:height="{((to - from) / 60) * HOUR}px" aria-hidden="true">
                  {fmtMin(from)}–{fmtMin(to)}
                </div>
              {:else if !drag && pending?.day === key}
                <div class="dragsel" style:top="{(pending.from / 60) * HOUR}px" style:height="{((pending.to - pending.from) / 60) * HOUR}px" aria-hidden="true">
                  {fmtMin(pending.from)}–{fmtMin(pending.to)}
                </div>
              {/if}
              {#if key === today}<div class="nowline" style:top="{(nowMinutes / 60) * HOUR}px" aria-hidden="true"></div>{/if}
            </div>
          {/each}
        </div>
      </div>
    {/if}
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
  .cal { flex: 1; display: flex; min-width: 0; min-height: 0; position: relative; }
  .month { flex: 1; display: flex; flex-direction: column; min-width: 0; padding: 12px 16px 16px; }
  header { display: flex; align-items: center; gap: 14px; margin-bottom: 10px; flex-wrap: wrap; }
  h2 { margin: 0; font-size: var(--fs-xl); font-weight: 600; min-width: 190px; }
  .modes { display: inline-flex; border: 1px solid var(--border); border-radius: var(--r-lg); overflow: hidden; margin-left: auto; }
  .modes button { padding: 4px 12px; font-size: var(--fs-md); }
  .modes button + button { border-left: 1px solid var(--border); }
  .modes button:hover { background: var(--hover); }
  .modes button[aria-selected="true"] { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .nav { display: inline-flex; align-items: center; gap: 2px; }
  .nav button { display: flex; align-items: center; padding: 5px 8px; border-radius: var(--r-md); }
  .nav button:hover { background: var(--hover); }
  .nav .today { border: 1px solid var(--border); font-size: var(--fs-md); padding: 4px 12px; }
  .new { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: var(--r-lg); background: var(--accent-base); color: #fff; }
  .new:hover { filter: brightness(1.1); }
  .grid { flex: 1; display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); grid-template-rows: auto repeat(6, minmax(0, 1fr)); border-top: 1px solid var(--border); border-left: 1px solid var(--border); min-height: 0; }
  .wd { padding: 6px 8px; font-size: var(--fs-sm); font-weight: 600; color: var(--muted); border-right: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .day { display: flex; flex-direction: column; gap: 2px; padding: 4px; min-height: 0; overflow: hidden; border-right: 1px solid var(--border); border-bottom: 1px solid var(--border); }
  .day.other { background: color-mix(in srgb, var(--bg) 35%, transparent); }
  .day.other .num { color: var(--muted); }
  .num { align-self: flex-start; min-width: 24px; height: 24px; padding: 0 6px; border-radius: var(--r-xl); font-size: var(--fs-md); }
  .num:hover { background: var(--hover); }
  .day.today .num { background: var(--accent-base); color: #fff; font-weight: 600; }
  .ev {
    display: block; width: 100%; padding: 1px 6px; border-radius: var(--r-sm); font-size: var(--fs-sm); text-align: left;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; background: var(--accent-soft); color: var(--text);
    border-left: 3px solid var(--accent);
  }
  .ev.allday { background: var(--accent-base); color: #fff; border-left-color: transparent; }
  .ev.dragging, .tev.dragging { opacity: 0.45; pointer-events: none; }
  .ev:not(.fixed), .tev:not(.fixed) { cursor: grab; }
  .day.drop, .alldaycol.drop, .col.drop { background-color: color-mix(in srgb, var(--accent) 14%, transparent); }
  .alldaycol { cursor: copy; }
  .alldaycol.pending { background-color: color-mix(in srgb, var(--accent) 22%, transparent); box-shadow: inset 0 0 0 1px var(--accent); }
  .ev.sel { outline: 2px solid var(--accent); outline-offset: -1px; }
  .ev .t { color: var(--muted); margin-right: 4px; font-variant-numeric: tabular-nums; }
  .more { align-self: flex-start; font-size: var(--fs-xs); color: var(--muted); padding: 0 6px; border-radius: var(--r-sm); }
  .more:hover { background: var(--hover); color: var(--text); }

  /* Zeitraster (Tag, Woche, Arbeitswoche) */
  .tg { flex: 1; display: flex; flex-direction: column; min-height: 0; border-top: 1px solid var(--border); }
  .tghead { display: grid; grid-template-columns: 64px repeat(var(--n), minmax(0, 1fr)); border-bottom: 1px solid var(--border); padding-right: var(--sbw, 0px); }
  .colhead { display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-left: 1px solid var(--border); }
  .colhead .wdn { font-size: var(--fs-sm); font-weight: 600; color: var(--muted); }
  .colhead.today .num { background: var(--accent-base); color: #fff; font-weight: 600; }
  .gutter { font-size: var(--fs-xs); color: var(--muted); }
  .allday-label { display: flex; align-items: flex-end; justify-content: flex-end; padding: 0 6px 4px 0; border-top: 1px solid var(--border); }
  .alldaycol { display: flex; flex-direction: column; gap: 2px; padding: 3px; min-height: 26px; border-left: 1px solid var(--border); border-top: 1px solid var(--border); }
  .tgbody { flex: 1; overflow-y: auto; display: grid; grid-template-columns: 64px repeat(var(--n), minmax(0, 1fr)); scrollbar-gutter: stable; }
  .tghead { scrollbar-gutter: stable; overflow-y: hidden; }
  .hours { position: relative; }
  .hour { position: absolute; right: 6px; transform: translateY(-50%); font-size: var(--fs-xs); color: var(--muted); font-variant-numeric: tabular-nums; }
  .col {
    position: relative; border-left: 1px solid var(--border); cursor: default;
    background-image: linear-gradient(to bottom, var(--border) 1px, transparent 1px), linear-gradient(to bottom, color-mix(in srgb, var(--border) 50%, transparent) 1px, transparent 1px);
    background-size: 100% 48px, 100% 24px;
  }
  .col.today { background-color: color-mix(in srgb, var(--accent-soft) 35%, transparent); }
  .tev {
    position: absolute; display: flex; flex-direction: column; align-items: flex-start; overflow: hidden; padding: 2px 6px;
    border-radius: var(--r-sm); font-size: var(--fs-sm); text-align: left; background: var(--accent-soft); color: var(--text);
    border-left: 3px solid var(--accent); box-shadow: 0 0 0 1px var(--pane);
  }
  .tev:hover { filter: brightness(0.97); }
  .tev.sel { outline: 2px solid var(--accent); outline-offset: -1px; z-index: 1; }
  .tev .tt { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .tev .t { color: var(--muted); font-size: var(--fs-xs); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .dragsel {
    position: absolute; left: 2px; right: 2px; border-radius: var(--r-md); pointer-events: none;
    background: color-mix(in srgb, var(--accent) 22%, transparent); border: 1px solid var(--accent);
    color: var(--accent); font-size: var(--fs-sm); font-weight: 600; padding: 2px 6px; user-select: none;
  }
  .nowline { position: absolute; left: 0; right: 0; height: 2px; background: var(--danger); pointer-events: none; }
  .nowline::before { content: ""; position: absolute; left: -5px; top: -4px; width: 10px; height: 10px; border-radius: 50%; background: var(--danger); }
  .detail { width: 340px; flex: none; overflow-y: auto; padding: 16px 20px; border-left: 1px solid var(--border); }
  form { display: flex; flex-direction: column; gap: 10px; }
  .head { display: flex; align-items: center; justify-content: space-between; }
  .close { display: flex; padding: 4px; border-radius: var(--r-md); color: var(--muted); }
  .close:hover { background: var(--hover); }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  label.check { flex-direction: row; align-items: center; gap: 8px; color: var(--text); }
  .dt { display: flex; gap: 8px; }
  .dt label { flex: 1; }
  input:not([type="checkbox"]), textarea {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-md); resize: vertical; min-width: 0;
  }
  input:focus, textarea:focus { outline: none; border-color: var(--accent); }
  .actions { display: flex; gap: 8px; }
  .actions button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; border: 1px solid var(--border); border-radius: var(--r-md); }
  .actions .primary { background: var(--accent-base); border-color: var(--accent-base); color: #fff; }
  .actions .danger { color: var(--danger); }
  .hint { display: flex; align-items: center; gap: 4px; margin: 0; font-size: var(--fs-sm); color: var(--muted); }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  .error.float { position: absolute; right: 24px; bottom: 24px; }
</style>
