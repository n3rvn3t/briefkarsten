<script lang="ts">
  // Uhrzeit zum Tippen („9“, „930“ oder „9:30“) oder aus der Liste in halben Stunden.
  import Clock from "@lucide/svelte/icons/clock";
  import { parseTime } from "./dates";
  import { placeNear, portal } from "./portal";

  let { value = $bindable(), label, onchange }: { value: string; label: string; onchange?: () => void } = $props();

  const TIMES = Array.from({ length: 48 }, (_, i) => `${String(i >> 1).padStart(2, "0")}:${i % 2 ? "30" : "00"}`);
  const listId = $props.id();
  let input = $state<HTMLInputElement>();
  let list = $state<HTMLDivElement>();
  let open = $state(false);
  let active = $state(-1);
  let pos = $state<{ left: number; top: number; width: number } | null>(null);
  // svelte-ignore state_referenced_locally
  let text = $state(value);
  $effect(() => { text = value; });

  function show() {
    // Die nächstgelegene Zeit in der Liste, auch bei „09:10“.
    active = Math.max(0, TIMES.filter((t) => t <= value).length - 1);
    open = true;
  }
  $effect(() => {
    if (!open) { pos = null; return; }
    if (!input || !list) return;
    const r = input.getBoundingClientRect();
    pos = { ...placeNear(r, Math.max(r.width, 90), Math.min(list.scrollHeight, 220)), width: Math.max(r.width, 90) };
  });
  $effect(() => { if (open && pos) list?.children[active]?.scrollIntoView({ block: "nearest" }); });

  function set(v: string | null) {
    open = false;
    if (v && v !== value) {
      value = v;
      onchange?.();
    }
    // Unsinn verwerfen, Kurzformen ausschreiben.
    text = value;
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return show();
      active = Math.max(0, Math.min(TIMES.length - 1, active + (e.key === "ArrowDown" ? 1 : -1)));
      text = TIMES[active];
    } else if (e.key === "Enter") {
      if (open) e.preventDefault();
      set(parseTime(text));
    } else if (e.key === "Escape" && open) {
      e.preventDefault();
      e.stopPropagation();
      set(null);
    }
  }
</script>

<svelte:window onresize={() => (open = false)} onscrollcapture={(e) => { if (open && e.target !== list) open = false; }} />

<span class="select timebox">
  <input bind:this={input} bind:value={text} role="combobox" aria-label={label} aria-expanded={open} aria-controls={listId} aria-autocomplete="none"
    inputmode="numeric" maxlength="5" autocomplete="off" onfocus={(e) => e.currentTarget.select()} onclick={show} onkeydown={keys} onblur={() => set(parseTime(text))} />
  <Clock size={15} />
</span>
{#if open}
  <div class="selectlist" id={listId} role="listbox" tabindex="-1" aria-label={label} bind:this={list} use:portal onmousedown={(e) => e.preventDefault()}
    style:left="{pos?.left ?? 0}px" style:top="{pos?.top ?? 0}px" style:width="{pos?.width ?? 90}px" style:max-height="220px" style:visibility={pos ? null : "hidden"}>
    {#each TIMES as t, i (t)}
      <!-- Bedienung mit der Tastatur läuft über das Feld. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div role="option" tabindex="-1" aria-selected={t === value} class:active={i === active} onmousemove={() => (active = i)} onclick={() => set(t)}>{t}</div>
    {/each}
  </div>
{/if}
