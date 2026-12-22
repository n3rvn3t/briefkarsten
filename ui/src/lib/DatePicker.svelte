<script lang="ts">
  // Datumsauswahl im Aussehen der App, statt des Kalenders aus dem Betriebssystem.
  import CalendarIcon from "@lucide/svelte/icons/calendar";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import { tick } from "svelte";
  import { isoDate, monthGrid, WEEKDAYS } from "./calendar";
  import Float from "./Float.svelte";

  let { value = $bindable(), min, label, onchange }: {
    /** „2026-12-24“ */
    value: string;
    /** Frühester wählbarer Tag. */
    min?: string;
    label: string;
    onchange?: () => void;
  } = $props();

  let open = $state(false);
  let grid = $state<HTMLDivElement>();
  const parse = (v: string) => { const d = new Date(`${v}T12:00`); return Number.isNaN(d.getTime()) ? new Date() : d; };
  /** Tag, auf dem die Tastatur steht; bestimmt auch den gezeigten Monat. */
  let at = $state(new Date());
  $effect(() => { if (open) { at = parse(value); void focusDay(); } });
  const today = $derived(open ? isoDate(new Date()) : "");
  const text = $derived(parse(value).toLocaleDateString("de-DE", { weekday: "short", day: "2-digit", month: "2-digit", year: "numeric" }));

  async function focusDay() {
    await tick();
    grid?.querySelector<HTMLButtonElement>('[tabindex="0"]')?.focus({ preventScroll: true });
  }
  /** Um Monate springen, ohne über kurze Monate hinauszuschießen (31. Januar → 28. Februar). */
  function month(n: number) {
    const last = new Date(at.getFullYear(), at.getMonth() + n + 1, 0).getDate();
    at = new Date(at.getFullYear(), at.getMonth() + n, Math.min(at.getDate(), last), 12);
  }
  function pick(d: Date) {
    value = isoDate(d);
    open = false;
    onchange?.();
  }
  function keys(e: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
    if (by) at = new Date(at.getFullYear(), at.getMonth(), at.getDate() + by, 12);
    else if (e.key === "PageUp") month(-1);
    else if (e.key === "PageDown") month(1);
    else return;
    e.preventDefault();
    void focusDay();
  }
</script>

<Float bind:open label="{label}: {text}" class="select datebtn">
  {#snippet button()}<span class="el">{text}</span><CalendarIcon size={15} />{/snippet}
  <div class="datebox">
    <div class="datehead">
      <strong>{at.toLocaleDateString("de-DE", { month: "long", year: "numeric" })}</strong>
      <button type="button" class="ib" onclick={() => month(-1)} aria-label="Voriger Monat"><ChevronLeft size={16} /></button>
      <button type="button" class="ib" onclick={() => month(1)} aria-label="Nächster Monat"><ChevronRight size={16} /></button>
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="dategrid" bind:this={grid} onkeydown={keys}>
      {#each WEEKDAYS as w (w)}<span class="wd">{w}</span>{/each}
      {#each monthGrid(at) as d (d.getTime())}
        {@const key = isoDate(d)}
        <button type="button" class:other={d.getMonth() !== at.getMonth()} class:today={key === today} class:picked={key === value}
          disabled={!!min && key < min} tabindex={key === isoDate(at) ? 0 : -1} aria-pressed={key === value}
          aria-label={d.toLocaleDateString("de-DE", { weekday: "long", day: "numeric", month: "long" })} onclick={() => pick(d)}>{d.getDate()}</button>
      {/each}
    </div>
  </div>
</Float>
