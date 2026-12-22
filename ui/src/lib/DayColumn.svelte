<script lang="ts">
  // Tagesspalte rechts: Absender der offenen Mail, kleiner Monatskalender und die nächsten Termine.
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import MailPlus from "@lucide/svelte/icons/mail-plus";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import Avatar from "./Avatar.svelte";
  import { listContacts, listEvents, saveContact } from "./api";
  import { byDay, isoDate, monthGrid, timeOf, WEEKDAYS } from "./calendar";
  import type { Avatar as AvatarT, CalEvent } from "./types";

  let { person, refresh, onwrite, oncalendar, onerror }: {
    person: { name: string | null; email: string; avatar: AvatarT } | null;
    /** Ändert sich der Wert, werden die Termine neu gelesen (etwa beim Verlassen des Kalenders). */
    refresh: unknown;
    onwrite: (to: string) => void;
    oncalendar: () => void;
    onerror: (e: unknown) => void;
  } = $props();

  let today = $state(new Date());
  let month = $state(new Date());
  let picked = $state<string | null>(null);
  let events = $state<CalEvent[]>([]);
  let known = $state<Set<string>>(new Set());

  // Nach Mitternacht stimmt „Heute“ sonst nicht mehr.
  $effect(() => {
    const t = setInterval(() => { if (isoDate(new Date()) !== isoDate(today)) today = new Date(); }, 60_000);
    return () => clearInterval(t);
  });

  const days = $derived(monthGrid(month));
  const sec = (d: Date) => Math.floor(d.getTime() / 1000);
  const tomorrow = $derived(new Date(today.getFullYear(), today.getMonth(), today.getDate() + 1));
  let seq = 0;
  $effect(() => {
    void refresh;
    const n = ++seq;
    // Raster des Monats, dazu immer Heute und Morgen; ein Tag Reserve für ganztägige Termine (UTC).
    const from = Math.min(sec(days[0]), sec(today)) - 86_400;
    const to = Math.max(sec(days[41]), sec(tomorrow)) + 2 * 86_400;
    listEvents(from, to).then((l) => { if (n === seq) events = l; }).catch(() => {});
  });
  function loadContacts() {
    return listContacts().then((l) => (known = new Set(l.map((c) => c.email.toLowerCase())))).catch(() => {});
  }
  $effect(() => { void refresh; void loadContacts(); });

  const perDay = $derived(byDay(events));
  const agenda = $derived([
    ...(picked && picked !== isoDate(today) && picked !== isoDate(tomorrow)
      ? [{ key: picked, title: new Date(`${picked}T12:00`).toLocaleDateString("de-DE", { weekday: "long", day: "numeric", month: "long" }) }] : []),
    { key: isoDate(today), title: "Heute" },
    { key: isoDate(tomorrow), title: "Morgen" },
  ]);
  const shift = (n: number) => (month = new Date(month.getFullYear(), month.getMonth() + n, 1));

  async function add() {
    if (!person) return;
    try {
      await saveContact({ id: 0, name: person.name ?? "", email: person.email, phone: "", note: "" });
      await loadContacts();
    } catch (e) {
      onerror(e);
    }
  }
</script>

<aside class="panel day-column" aria-label="Tagesspalte">
  {#if person}
    {@const p = person}
    <div class="person">
      <Avatar avatar={p.avatar} size={40} />
      <div class="who"><strong class="el" title={p.name ?? p.email}>{p.name ?? p.email}</strong><span class="el" title={p.email}>{p.email}</span></div>
    </div>
    <div class="acts">
      <button class="chip" onclick={() => onwrite(p.name ? `${p.name} <${p.email}>` : p.email)}><MailPlus size={15} /> Schreiben</button>
      {#if !known.has(p.email.toLowerCase())}<button class="chip" onclick={add} title="Als Kontakt speichern"><UserPlus size={15} /> Speichern</button>{/if}
    </div>
  {/if}
  <div class="mhead">
    <button class="title" onclick={oncalendar} title="Kalender öffnen">{month.toLocaleDateString("de-DE", { month: "long", year: "numeric" })}</button>
    <button class="ib" onclick={() => shift(-1)} aria-label="Voriger Monat"><ChevronLeft size={16} /></button>
    <button class="ib" onclick={() => shift(1)} aria-label="Nächster Monat"><ChevronRight size={16} /></button>
  </div>
  <div class="mini">
    {#each WEEKDAYS as w (w)}<span class="wd">{w}</span>{/each}
    {#each days as d (d.getTime())}
      {@const key = isoDate(d)}
      <button class:other={d.getMonth() !== month.getMonth()} class:today={key === isoDate(today)} class:picked={key === picked} class:busy={perDay.has(key)}
        aria-label="{d.toLocaleDateString('de-DE', { day: 'numeric', month: 'long' })}{perDay.has(key) ? ', mit Terminen' : ''}" aria-pressed={key === picked}
        onclick={() => (picked = picked === key ? null : key)}>{d.getDate()}</button>
    {/each}
  </div>
  {#each agenda as a (a.key)}
    <h2>{a.title}</h2>
    {#each perDay.get(a.key) ?? [] as e (e.id)}
      <button class="ev" onclick={oncalendar} title={e.location ? `${e.title}, ${e.location}` : e.title}><i></i><span class="el">{e.title || "(ohne Titel)"}</span><span class="t">{e.all_day ? "ganztägig" : timeOf(e.start)}</span></button>
    {:else}<p>Keine Termine</p>{/each}
  {/each}
</aside>

<style>
  .day-column { flex: none; width: 256px; overflow-y: auto; padding: 16px; }
  .person { display: flex; align-items: center; gap: 11px; }
  .who { flex: 1; min-width: 0; line-height: 1.35; }
  .who strong { display: block; font-weight: 700; }
  .who span { display: block; font-size: var(--fs-sm); color: var(--muted); }
  .acts { display: flex; gap: 4px; margin: 8px -6px 14px; }
  .mhead { display: flex; align-items: center; margin-right: -8px; }
  .mhead .title { flex: 1; padding: 4px 0; font-weight: 700; }
  .mhead .title:hover { color: var(--accent); }
  .mhead .ib { min-width: 30px; height: 30px; }
  .mini { display: grid; grid-template-columns: repeat(7, 1fr); margin: 0 -4px; text-align: center; font-size: var(--fs-sm); }
  .wd { color: var(--muted); line-height: 24px; }
  .mini button { position: relative; padding: 0; text-align: center; line-height: 29px; border-radius: 9px; font-variant-numeric: tabular-nums; }
  .mini button:hover { background: var(--hover); }
  /* Tage der Nachbarmonate bleiben lesbar, nur ruhiger. */
  .mini .other { color: var(--muted); }
  .mini .picked { background: var(--accent-soft); font-weight: 700; }
  .mini .today { background: var(--primary); color: var(--on-primary); font-weight: 700; }
  .mini .busy::after { content: ""; position: absolute; left: 50%; bottom: 2px; width: 4px; height: 4px; margin-left: -2px; border-radius: 50%; background: currentColor; }
  h2 { margin: 18px 0 4px; font-size: var(--fs-base); font-weight: 700; }
  p { margin: 0; font-size: var(--fs-md); color: var(--muted); }
  .ev { display: flex; align-items: center; gap: 9px; width: calc(100% + 12px); margin: 0 -6px; padding: 5px 6px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  .ev:hover { background: var(--hover); }
  .ev i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .ev .el { flex: 1; }
  .ev .t { flex: none; color: var(--muted); font-size: var(--fs-sm); }
</style>
