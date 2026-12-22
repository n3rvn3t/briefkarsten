<script lang="ts">
  // Zeitpunkt für „Später senden“: Vorschläge oder eigenes Datum mit Uhrzeit. Für den Editor und
  // für wartende Mails im Postausgang.
  import { isoDate } from "./calendar";
  import DatePicker from "./DatePicker.svelte";
  import { sendLaterOptions } from "./snooze";
  import TimePicker from "./TimePicker.svelte";

  let { start, hint, onpick }: {
    /** Vorbelegter Zeitpunkt. */
    start: Date;
    hint?: string;
    onpick: (d: Date) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let date = $state(isoDate(start));
  // svelte-ignore state_referenced_locally
  let time = $state(start.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" }));
</script>

<div class="schedule">
  {#each sendLaterOptions() as o (o.label)}
    <button type="button" class="opt" onclick={() => onpick(o.at)}><span>{o.label}</span><span class="when">{o.hint}</span></button>
  {/each}
  <form onsubmit={(e) => { e.preventDefault(); onpick(new Date(`${date}T${time}`)); }}>
    <DatePicker bind:value={date} min={isoDate(new Date())} label="Datum" />
    <TimePicker bind:value={time} label="Uhrzeit" />
    <button type="submit" class="btn primary">Planen</button>
  </form>
  {#if hint}<p>{hint}</p>{/if}
</div>

<style>
  .schedule { display: flex; flex-direction: column; gap: 2px; }
  .opt { display: flex; justify-content: space-between; gap: 12px; padding: 7px 8px; border-radius: var(--r-sm); }
  .opt:hover { background: var(--hover); }
  .when, p { color: var(--muted); font-size: var(--fs-sm); }
  form { display: grid; grid-template-columns: minmax(0, 1fr) 88px; gap: 6px; margin-top: 6px; padding-top: 10px; border-top: 1px solid var(--border); }
  form .btn { grid-column: 1 / -1; justify-content: center; }
  p { margin: 8px 0 0; }
</style>
