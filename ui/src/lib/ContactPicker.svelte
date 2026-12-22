<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import Search from "@lucide/svelte/icons/search";
  import { frequentAddresses, listContacts, type Contact, type FrequentAddress } from "./api";
  import { formatAddress, parseAddresses } from "./compose";

  type Field = "to" | "cc" | "bcc";
  let { field, current, onpick, onclose }: {
    /** Feld, aus dem der Dialog geöffnet wurde (vorausgewählt). */
    field: Field;
    /** Bereits eingetragene Adressen je Feld, damit sie nicht doppelt kommen. */
    current: Record<Field, string>;
    onpick: (added: Record<Field, string[]>) => void;
    onclose: () => void;
  } = $props();

  const labels: Record<Field, string> = { to: "An", cc: "Cc", bcc: "Bcc" };
  let contacts = $state<Contact[]>([]);
  let frequent = $state<FrequentAddress[]>([]);
  let query = $state("");
  // Auswahl: Adresse (klein) -> Ziel-Feld.
  let chosen = $state<Record<string, Field>>({});
  let error = $state<string | null>(null);

  Promise.all([listContacts(), frequentAddresses(60)])
    .then(([c, f]) => {
      contacts = c;
      const known = new Set(c.map((x) => x.email.toLowerCase()));
      frequent = f.filter((x) => !known.has(x.email.toLowerCase()));
    })
    .catch((e) => (error = String(e)));

  const present = $derived(new Set(
    (["to", "cc", "bcc"] as Field[]).flatMap((f) => parseAddresses(current[f]).ok.map((a) => a.email.toLowerCase())),
  ));

  type Entry = { name: string | null; email: string; hint: string };
  const entries = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const all: { group: string; items: Entry[] }[] = [
      { group: "Kontakte", items: contacts.map((c) => ({ name: c.name || null, email: c.email, hint: c.phone })) },
      { group: "Häufig verwendet", items: frequent.map((f) => ({ name: f.name, email: f.email, hint: "" })) },
    ];
    return all
      .map((g) => ({ ...g, items: g.items.filter((e) => !q || `${e.name ?? ""} ${e.email}`.toLowerCase().includes(q)) }))
      .filter((g) => g.items.length);
  });

  function toggle(e: Entry, target: Field = field) {
    const k = e.email.toLowerCase();
    if (chosen[k] === target) delete chosen[k];
    else chosen[k] = target;
  }

  const count = $derived(Object.keys(chosen).length);

  function apply() {
    const out: Record<Field, string[]> = { to: [], cc: [], bcc: [] };
    const all = [...contacts.map((c) => ({ name: c.name || null, email: c.email })), ...frequent];
    for (const e of all) {
      const t = chosen[e.email.toLowerCase()];
      if (t) out[t].push(formatAddress({ name: e.name, email: e.email }));
    }
    onpick(out);
  }

  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") { e.stopPropagation(); onclose(); }
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey) && count) apply();
  }
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()} onkeydown={keys}>
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Kontakte auswählen">
    <header>
      <h2>Empfänger auswählen</h2>
      <button class="close" onclick={onclose} aria-label="Schließen"><X size={18} /></button>
    </header>
    <label class="search"><Search size={15} />
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={query} placeholder="Name oder Adresse suchen" autofocus aria-label="Suchen" /></label>
    <div class="list">
      {#each entries as g (g.group)}
        <div class="group">{g.group}</div>
        {#each g.items as e (e.email)}
          {@const k = e.email.toLowerCase()}
          {@const already = present.has(k)}
          <div class="entry" class:on={chosen[k]} class:already>
            <button class="pick" onclick={() => toggle(e)} disabled={already}>
              <input type="checkbox" checked={!!chosen[k] || already} disabled={already} tabindex="-1" aria-hidden="true" />
              <span class="who">
                <span class="name">{e.name ?? e.email}</span>
                {#if e.name}<span class="mail">{e.email}</span>{/if}
              </span>
              {#if already}<span class="tag">schon eingetragen</span>{/if}
            </button>
            {#if !already}
              <span class="seg" role="group" aria-label="Feld für {e.email}">
                {#each ["to", "cc", "bcc"] as const as f (f)}
                  <button class:sel={chosen[k] === f} onclick={() => toggle(e, f)}>{labels[f]}</button>
                {/each}
              </span>
            {/if}
          </div>
        {/each}
      {:else}
        <div class="empty">{query ? "Keine Treffer." : "Noch keine Kontakte. Adressen aus deinen Mails erscheinen hier automatisch."}</div>
      {/each}
    </div>
    {#if error}<div class="error" role="alert">{error}</div>{/if}
    <footer>
      <span class="count">{count ? `${count} ausgewählt` : `Klick wählt für „${labels[field]}“`}</span>
      <button onclick={onclose}>Abbrechen</button>
      <button class="primary" onclick={apply} disabled={!count}>Übernehmen</button>
    </footer>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgb(0 0 0 / 0.35); display: flex; align-items: center; justify-content: center; z-index: 20; }
  .dialog {
    width: 520px; max-height: 80vh; display: flex; flex-direction: column; background: var(--pane); color: var(--text);
    border-radius: var(--r-xl); box-shadow: var(--shadow-dialog); overflow: hidden;
  }
  header { display: flex; align-items: center; justify-content: space-between; padding: 14px 18px 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); font-weight: 600; }
  .close { display: flex; padding: 4px; border-radius: var(--r-md); color: var(--muted); }
  .close:hover { background: var(--hover); }
  .search { display: flex; align-items: center; gap: 8px; margin: 6px 18px 8px; padding: 6px 10px; border: 1px solid var(--border); border-radius: var(--r-lg); color: var(--muted); }
  .search input { flex: 1; font: inherit; color: var(--text); background: transparent; border: 0; outline: none; }
  .list { flex: 1; overflow-y: auto; padding: 0 10px 8px; min-height: 160px; }
  .group { padding: 10px 8px 4px; font-size: var(--fs-sm); font-weight: 600; color: var(--muted); }
  .entry { display: flex; align-items: center; gap: 8px; border-radius: var(--r-md); padding-right: 6px; }
  .entry:hover { background: var(--hover); }
  .entry.on { background: var(--accent-soft); }
  .entry.already { opacity: 0.6; }
  .pick { flex: 1; display: flex; align-items: center; gap: 10px; padding: 6px 8px; text-align: left; min-width: 0; }
  .pick input { pointer-events: none; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .name, .mail { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mail { font-size: var(--fs-sm); color: var(--muted); }
  .tag { margin-left: auto; font-size: var(--fs-sm); color: var(--muted); }
  .seg { display: inline-flex; border: 1px solid var(--border); border-radius: var(--r-md); overflow: hidden; flex: none; }
  .seg button { padding: 2px 8px; font-size: var(--fs-sm); color: var(--muted); }
  .seg button + button { border-left: 1px solid var(--border); }
  .seg button.sel { background: var(--sel-bg); color: var(--accent); font-weight: 600; }
  .empty { padding: 24px; text-align: center; color: var(--muted); font-size: var(--fs-md); }
  .error { margin: 0 18px 8px; background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  footer { display: flex; align-items: center; gap: 8px; padding: 10px 18px; border-top: 1px solid var(--border); }
  .count { flex: 1; font-size: var(--fs-md); color: var(--muted); }
  footer button { padding: 6px 14px; border: 1px solid var(--border); border-radius: var(--r-md); }
  footer .primary { background: var(--primary); border-color: var(--primary); color: var(--on-primary); }
  footer button:disabled { opacity: 0.5; cursor: default; }
</style>
