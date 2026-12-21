<script lang="ts">
  // Empfängerfeld mit Adress-Chips: Komma, Semikolon, Enter oder Tab machen aus dem
  // Getippten einen Chip, das x entfernt ihn. Vorschläge kommen aus Kontakten und
  // bisher genutzten Adressen; ohne Eingabe zeigt die Liste den Empfänger-Verlauf des Kontos.
  // Die Liste öffnet sich erst beim Tippen, beim Klick ins Feld oder mit Pfeil nach unten,
  // nicht schon, wenn eine neue Mail den Fokus ins Feld setzt. Nach außen bleibt der Wert ein Text „a; b; c“.
  import X from "@lucide/svelte/icons/x";
  import History from "@lucide/svelte/icons/history";
  import { parseAddresses, splitAddresses, suggestAddresses, type Suggestion } from "./compose";
  import Avatar from "./Avatar.svelte";
  import { avatarFor } from "./avatar";
  import { settings } from "./settings.svelte";

  let { value = $bindable(""), id, label, pool, placeholder = "", onchange }: {
    value: string;
    id: string;
    label: string;
    pool: Suggestion[];
    placeholder?: string;
    onchange?: () => void;
  } = $props();

  let items = $state<string[]>(splitAddresses(value));
  let text = $state("");
  let emitted = value;
  let input = $state<HTMLInputElement>();
  let active = $state(0);
  let open = $state(false);

  // Von außen geändert (Kontaktauswahl): neu einlesen.
  $effect(() => {
    if (value !== emitted) {
      items = splitAddresses(value);
      text = "";
      emitted = value;
    }
  });

  function emit() {
    const all = [...items, ...(text.trim() ? [text.trim()] : [])];
    emitted = all.join("; ");
    value = emitted;
    onchange?.();
  }

  const emailOf = (raw: string) => parseAddresses(raw).ok[0]?.email ?? null;
  const chipLabel = (raw: string) => {
    const a = parseAddresses(raw).ok[0];
    return a ? a.name || a.email : raw;
  };

  const suggestions = $derived(
    open ? suggestAddresses(text, pool, items.map(emailOf).filter((e): e is string => !!e)) : [],
  );

  function commit(raw = text) {
    const parts = splitAddresses(raw);
    if (!parts.length) return false;
    items = [...items, ...parts];
    text = "";
    active = 0;
    emit();
    return true;
  }

  function take(s: Suggestion) {
    items = [...items, s.name ? `${s.name.includes(",") ? `"${s.name}"` : s.name} <${s.email}>` : s.email];
    text = "";
    active = 0;
    emit();
    input?.focus();
  }

  function remove(i: number) {
    items = items.filter((_, j) => j !== i);
    emit();
    input?.focus();
  }

  function edit(i: number) {
    if (text.trim()) commit();
    text = items[i];
    items = items.filter((_, j) => j !== i);
    emit();
    input?.focus();
  }

  function keydown(e: KeyboardEvent) {
    const list = suggestions;
    if (e.key === "ArrowDown" && !open) {
      // Liste ist zu (Feld nur fokussiert): Pfeil nach unten klappt sie auf.
      e.preventDefault();
      open = true;
      active = 0;
    } else if (e.key === "ArrowDown" && list.length) {
      e.preventDefault();
      active = (active + 1) % list.length;
    } else if (e.key === "ArrowUp" && list.length) {
      e.preventDefault();
      active = (active + list.length - 1) % list.length;
    } else if ((e.key === "Enter" || e.key === "Tab") && list.length && text.trim()) {
      e.preventDefault();
      take(list[active] ?? list[0]);
    } else if (e.key === "Enter" || e.key === "," || e.key === ";") {
      if (commit()) e.preventDefault();
      else if (e.key !== "Enter") e.preventDefault();
    } else if (e.key === "Backspace" && !text && items.length) {
      e.preventDefault();
      edit(items.length - 1);
    } else if (e.key === "Escape" && open && list.length) {
      e.preventDefault();
      e.stopPropagation();
      open = false;
    }
  }

  function oninput() {
    open = true;
    active = 0;
    // Eingefügte Listen („a@b.de, c@d.de“) direkt aufteilen.
    if (/[,;]/.test(text)) {
      const parts = splitAddresses(text);
      const last = /[,;]\s*$/.test(text) ? "" : (parts.pop() ?? "");
      if (parts.length) commit(parts.join(";"));
      text = last;
    }
    emit();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="field" onclick={() => { open = true; input?.focus(); }}>
  {#each items as raw, i (i + raw)}
    {@const ok = !!emailOf(raw)}
    <span class="chip" class:bad={!ok} title={ok ? raw : `Keine gültige Adresse: ${raw}`} ondblclick={() => edit(i)}>
      {chipLabel(raw)}
      <button type="button" tabindex="-1" onclick={(e) => { e.stopPropagation(); remove(i); }} aria-label="{chipLabel(raw)} entfernen"><X size={12} /></button>
    </span>
  {/each}
  <div class="wrap">
    <input {id} bind:this={input} bind:value={text} autocomplete="off" aria-label={label}
      placeholder={items.length ? "" : placeholder} role="combobox" aria-expanded={suggestions.length > 0}
      aria-controls="{id}-list" aria-autocomplete="list"
      onkeydown={keydown} {oninput}
      onblur={() => { open = false; commit(); }} />
    {#if suggestions.length}
      <ul class="list" id="{id}-list" role="listbox">
        {#each suggestions as s, i (s.email)}
          <li role="option" aria-selected={i === active}>
            <button type="button" tabindex="-1" class:on={i === active} onmousedown={(e) => { e.preventDefault(); take(s); }} onmouseenter={() => (active = i)}>
              {#if settings.recipientAvatars}<Avatar avatar={avatarFor(s.name, s.email)} size={28} />{/if}
              <span class="txt">
                <span class="n">{s.name ?? s.email}{#if s.sent}<span class="h" title="Von diesem Konto {s.sent}× angeschrieben"><History size={11} /></span>{/if}</span>{#if s.name}<span class="e">{s.email}</span>{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .field {
    display: flex; flex-wrap: wrap; align-items: center; gap: 4px; min-width: 0; width: 100%;
    padding: 3px 0; border-bottom: 1px solid var(--border); cursor: text;
  }
  .field:focus-within { border-bottom-color: var(--accent); }
  .chip {
    display: inline-flex; align-items: center; gap: 2px; max-width: 100%; padding: 1px 2px 1px 8px;
    border-radius: var(--r-pill); font-size: var(--fs-md); line-height: 20px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    background: var(--accent-soft); color: var(--text); border: 1px solid color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .chip.bad { background: var(--error-bg); color: var(--error-text); border-color: #f1aeb5; }
  .chip button { display: flex; padding: 2px; border-radius: 50%; color: var(--muted); }
  .chip button:hover { background: color-mix(in srgb, var(--text) 12%, transparent); color: var(--text); }
  .chip.bad button { color: var(--danger); }
  .wrap { position: relative; flex: 1; min-width: 80px; }
  input { font: inherit; color: var(--text); background: transparent; padding: 3px 2px; border: 0; width: 100%; outline: none; }
  .list {
    position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; min-width: 280px; max-width: 420px; margin: 0; padding: 4px; list-style: none;
    background: var(--pane); border: 1px solid var(--border); border-radius: var(--r-lg); box-shadow: var(--shadow-pop);
  }
  .list button { display: flex; align-items: center; gap: 10px; width: 100%; padding: 6px 10px; border-radius: var(--r-md); text-align: left; }
  .txt { display: flex; flex-direction: column; min-width: 0; }
  .list button.on { background: var(--hover); }
  .n { font-size: var(--fs-md); display: flex; align-items: center; gap: 6px; }
  .h { display: inline-flex; color: var(--muted); }
  .e { font-size: var(--fs-sm); color: var(--muted); }
</style>
