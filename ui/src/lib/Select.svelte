<script lang="ts" module>
  export interface SelectOption<T> {
    value: T;
    label: string;
    /** Zusatz in schwächerer Schrift, z. B. der Anbieter eines Kontos. */
    hint?: string;
    /** Schriftart, in der die Zeile erscheint (Schriftauswahl im Editor). */
    font?: string;
  }
</script>

<script lang="ts" generics="T extends string | number">
  // Auswahlliste im Aussehen der App. Die Liste eines <select> zeichnet sonst das Betriebssystem.
  // Der Fokus bleibt immer auf dem Knopf; die Liste hängt am Ende der Seite, damit kein
  // Bereich mit eigenem Bezugsrahmen (Lesebereich, Dialog) sie abschneidet.
  import Check from "@lucide/svelte/icons/check";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import { portal } from "./portal";

  let { value = $bindable(), options, onchange, label, id, title, placeholder, action = false, class: cls = "" }: {
    value?: T;
    options: SelectOption<T>[];
    onchange?: (value: T) => void;
    /** Name für Bildschirmleser, wenn kein <label> dazugehört. */
    label?: string;
    id?: string;
    title?: string;
    /** Steht im Knopf, wenn kein Wert gewählt ist. */
    placeholder?: string;
    /** Führt nur `onchange` aus und merkt sich keinen Wert (z. B. Schriftgröße auf die Auswahl anwenden). */
    action?: boolean;
    class?: string;
  } = $props();

  const listId = $props.id();
  let btn = $state<HTMLButtonElement>();
  let list = $state<HTMLDivElement>();
  let open = $state(false);
  let active = $state(0);
  let pos = $state<{ left: number; top: number; min: number; max: number } | null>(null);
  const current = $derived(options.find((o) => o.value === (value ?? "")));

  function show() {
    active = Math.max(0, options.findIndex((o) => o.value === (value ?? "")));
    pos = null;
    open = true;
  }
  function hide() {
    open = false;
  }
  function pick(o: SelectOption<T> | undefined) {
    hide();
    if (!o || o.value === (value ?? "")) return;
    if (!action) value = o.value;
    onchange?.(o.value);
  }

  // Unter dem Knopf, bei wenig Platz darüber.
  $effect(() => {
    if (!open || !list || !btn) return;
    const r = btn.getBoundingClientRect();
    const h = Math.min(list.scrollHeight, 320);
    const below = window.innerHeight - r.bottom - 12;
    const above = r.top - 12;
    const up = h > below && above > below;
    const max = Math.min(320, up ? above : below);
    pos = {
      left: Math.max(8, Math.min(r.left, window.innerWidth - Math.max(list.offsetWidth, r.width) - 8)),
      top: up ? r.top - 4 - Math.min(h, max) : r.bottom + 4,
      min: r.width,
      max,
    };
  });
  $effect(() => {
    if (open && pos) list?.children[active]?.scrollIntoView({ block: "nearest" });
  });

  // Tippen springt zum nächsten Eintrag mit diesen Anfangsbuchstaben.
  let typed = "";
  let typedAt = 0;
  function type(c: string) {
    const now = Date.now();
    typed = now - typedAt > 800 ? c : typed + c;
    typedAt = now;
    const from = typed.length > 1 ? active : active + 1;
    for (let k = 0; k < options.length; k++) {
      const i = (from + k) % options.length;
      if (options[i].label.toLowerCase().startsWith(typed.toLowerCase())) { active = i; return; }
    }
  }

  function keys(e: KeyboardEvent) {
    const n = options.length;
    if (!open) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) { e.preventDefault(); e.stopPropagation(); show(); }
      return;
    }
    if (e.key === "Tab") return hide();
    if (e.key === "Escape") hide();
    else if (e.key === "Enter" || (e.key === " " && Date.now() - typedAt > 800)) pick(options[active]);
    else if (e.key === "ArrowDown") active = Math.min(n - 1, active + 1);
    else if (e.key === "ArrowUp") active = Math.max(0, active - 1);
    else if (e.key === "Home") active = 0;
    else if (e.key === "End") active = n - 1;
    else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) type(e.key);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onresize={hide} onblur={hide}
  onmousedown={(e) => { if (open && !btn?.contains(e.target as Node) && !list?.contains(e.target as Node)) hide(); }}
  onscrollcapture={(e) => { if (open && e.target !== list) hide(); }} />

<button type="button" class="select {cls}" {id} {title} bind:this={btn} role="combobox" aria-haspopup="listbox" aria-expanded={open}
  aria-controls={listId} aria-label={label} aria-activedescendant={open ? `${listId}-${active}` : undefined}
  onclick={() => (open ? hide() : show())} onkeydown={keys} onblur={hide}>
  <span class="el" class:unset={!current}>{current?.label ?? placeholder ?? ""}{#if current?.hint}<span class="selhint">{current.hint}</span>{/if}</span>
  <ChevronDown size={14} />
</button>

{#if open}
  <div class="selectlist" id={listId} role="listbox" tabindex="-1" aria-label={label} bind:this={list} use:portal
    onmousedown={(e) => e.preventDefault()}
    style:left="{pos?.left ?? 0}px" style:top="{pos?.top ?? 0}px" style:min-width="{pos?.min ?? 0}px" style:max-height="{pos?.max ?? 320}px"
    style:visibility={pos ? null : "hidden"}>
    {#each options as o, i (o.value)}
      <!-- Bedienung mit der Tastatur läuft über den Knopf. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div role="option" id="{listId}-{i}" tabindex="-1" aria-selected={o.value === value} class:active={i === active}
        onmousemove={() => (active = i)} onclick={(e) => { e.stopPropagation(); pick(o); }}>
        <span class="tick">{#if o.value === value}<Check size={15} />{/if}</span>
        <span class="el" style:font-family={o.font}>{o.label}</span>
        {#if o.hint}<span class="selhint">{o.hint}</span>{/if}
      </div>
    {/each}
  </div>
{/if}
