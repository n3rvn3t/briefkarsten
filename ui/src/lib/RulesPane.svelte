<script lang="ts">
  import { settings } from "./settings.svelte";
  // Regeln je Konto: Bedingungen (Absender, Empfänger, Betreff, Anhang) und Aktionen.
  // Sie laufen beim Abgleich im Rust-Teil auf neue Mails im Posteingang.
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import { getRules, runRules, setRules, type Rule } from "./api";
  import { decodeUtf7 } from "./folders";
  import type { Account, Folder } from "./types";

  let { accounts, folders }: { accounts: Account[]; folders: Record<string, Folder[]> } = $props();

  const imap = $derived(accounts.filter((a) => a.incoming.protocol === "imap"));
  // svelte-ignore state_referenced_locally
  let account = $state(imap[0]?.id ?? "");
  let rules = $state<Rule[]>([]);
  let dirty = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let note = $state<string | null>(null);

  $effect(() => {
    const id = account;
    if (!id) return;
    dirty = false;
    note = error = null;
    getRules(id).then((r) => { if (account === id) rules = r; }).catch((e) => (error = String(e)));
  });

  const targets = $derived((folders[account] ?? []).filter((f) => f.role !== "inbox").map((f) => {
    const parts = f.delimiter ? decodeUtf7(f.path).split(f.delimiter) : [decodeUtf7(f.path)];
    if (parts[0].toUpperCase() === "INBOX") parts[0] = "Posteingang";
    return { path: f.path, label: parts.join(" › ") };
  }));

  const blank = (): Rule => ({ id: "", name: "", enabled: true, from: "", to: "", subject: "", has_attachment: false, move_to: "", mark_read: false, flag: false, stop: false, category: "" });
  const hasCondition = (r: Rule) => !!(r.from.trim() || r.to.trim() || r.subject.trim() || r.has_attachment);
  const hasAction = (r: Rule) => !!(r.move_to || r.mark_read || r.flag || r.category);
  const changed = () => { dirty = true; note = null; };

  function add() {
    rules = [...rules, blank()];
    changed();
  }
  function move(i: number, d: -1 | 1) {
    const next = [...rules];
    [next[i], next[i + d]] = [next[i + d], next[i]];
    rules = next;
    changed();
  }
  function remove(i: number) {
    rules = rules.filter((_, j) => j !== i);
    changed();
  }

  async function saveRules() {
    busy = true;
    error = note = null;
    try {
      await setRules(account, rules.map((r, i) => ({ ...r, name: r.name.trim() || `Regel ${i + 1}` })));
      rules = await getRules(account);
      dirty = false;
      note = "Gespeichert. Die Regeln gelten ab jetzt für neue Mails im Posteingang.";
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function runNow() {
    busy = true;
    error = note = null;
    try {
      if (dirty) await saveRules();
      const n = await runRules(account);
      note = n ? `Regeln auf ${n} ${n === 1 ? "Mail" : "Mails"} im Posteingang angewendet.` : "Keine Mail im Posteingang passt zu den Regeln.";
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if !imap.length}
  <p class="hint">Regeln gibt es für IMAP-Konten. Lege zuerst ein Konto an.</p>
{:else}
  <section>
    <p class="hint top">Regeln sortieren neue Mails im Posteingang automatisch, auch wenn das Fenster geschlossen ist.
      Sie werden von oben nach unten geprüft; die erste passende Regel mit Zielordner verschiebt die Mail.</p>
    {#if imap.length > 1}
      <label class="rl-acc">Konto
        <select bind:value={account}>
          {#each imap as a (a.id)}<option value={a.id}>{a.display_name ? `${a.display_name} (${a.email})` : a.email}</option>{/each}
        </select></label>
    {/if}
  </section>

  {#each rules as r, i (i)}
    <section class="rl-card" class:off={!r.enabled}>
      <div class="rl-head">
        <input class="rl-name" bind:value={r.name} oninput={changed} placeholder="Regel {i + 1}" aria-label="Name der Regel" />
        <label class="rl-on"><input type="checkbox" bind:checked={r.enabled} onchange={changed} /> aktiv</label>
        <button class="icon" disabled={i === 0} onclick={() => move(i, -1)} aria-label="Nach oben" title="Nach oben"><ChevronUp size={16} /></button>
        <button class="icon" disabled={i === rules.length - 1} onclick={() => move(i, 1)} aria-label="Nach unten" title="Nach unten"><ChevronDown size={16} /></button>
        <button class="icon" onclick={() => remove(i)} aria-label="Regel löschen" title="Regel löschen"><Trash2 size={16} /></button>
      </div>
      <div class="rl-grid">
        <span class="rl-label">Wenn</span>
        <div class="rl-fields">
          <label>Absender enthält<input bind:value={r.from} oninput={changed} placeholder="z. B. @amazon.de" /></label>
          <label>Empfänger enthält<input bind:value={r.to} oninput={changed} placeholder="z. B. info@" /></label>
          <label>Betreff enthält<input bind:value={r.subject} oninput={changed} placeholder="z. B. Rechnung" /></label>
          <label class="rl-check"><input type="checkbox" bind:checked={r.has_attachment} onchange={changed} /> mit Anhang</label>
        </div>
        <span class="rl-label">Dann</span>
        <div class="rl-fields">
          <label>Verschieben nach
            <select bind:value={r.move_to} onchange={changed}>
              <option value="">Nicht verschieben</option>
              {#each targets as t (t.path)}<option value={t.path}>{t.label}</option>{/each}
            </select></label>
          <label>Kategorie
            <select bind:value={r.category} onchange={changed}>
              <option value="">Keine</option>
              {#each settings.categories as c (c.keyword)}<option value={c.keyword}>{c.name}</option>{/each}
              {#if r.category && !settings.categories.some((c) => c.keyword === r.category)}<option value={r.category}>{r.category}</option>{/if}
            </select></label>
          <label class="rl-check"><input type="checkbox" bind:checked={r.mark_read} onchange={changed} /> als gelesen markieren</label>
          <label class="rl-check"><input type="checkbox" bind:checked={r.flag} onchange={changed} /> kennzeichnen</label>
          <label class="rl-check"><input type="checkbox" bind:checked={r.stop} onchange={changed} /> danach keine weiteren Regeln</label>
        </div>
      </div>
      {#if !hasCondition(r)}<p class="rl-warn">Ohne Bedingung greift die Regel nie.</p>
      {:else if !hasAction(r)}<p class="rl-warn">Wähle mindestens eine Aktion.</p>{/if}
    </section>
  {/each}

  <section class="rl-actions">
    <button onclick={add}><Plus size={15} /> Regel hinzufügen</button>
    <span class="rl-spacer"></span>
    <button onclick={runNow} disabled={busy || !rules.length} title="Auch auf Mails anwenden, die schon im Posteingang liegen">Jetzt auf Posteingang anwenden</button>
    <button class="primary" onclick={saveRules} disabled={busy || !dirty}>Speichern</button>
  </section>
  {#if note}<p class="rl-note" role="status">{note}</p>{/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
{/if}

<style>
  .rl-acc { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--muted); max-width: 360px; }
  .rl-card { border: 1px solid var(--border); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 10px; }
  .rl-card.off { opacity: 0.65; }
  .rl-head { display: flex; align-items: center; gap: 4px; }
  .rl-name { flex: 1; min-width: 0; font: inherit; font-weight: 600; padding: 4px 6px; border: 1px solid transparent; border-radius: 4px; background: transparent; color: var(--text); }
  .rl-name:hover, .rl-name:focus { border-color: var(--border); background: var(--bg); }
  .rl-on { display: inline-flex; align-items: center; gap: 5px; margin: 0 8px; font-size: 13px; color: var(--muted); }
  .rl-grid { display: grid; grid-template-columns: 44px 1fr; gap: 8px 10px; align-items: start; }
  .rl-label { font-size: 12px; font-weight: 600; color: var(--muted); padding-top: 4px; text-transform: uppercase; letter-spacing: 0.04em; }
  .rl-fields { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 12px; }
  .rl-fields label { display: flex; flex-direction: column; gap: 3px; font-size: 12px; color: var(--muted); min-width: 0; }
  .rl-fields input:not([type="checkbox"]), .rl-fields select, .rl-acc select {
    font: inherit; font-size: 13px; color: var(--text); background: var(--bg); padding: 5px 7px; border: 1px solid var(--border); border-radius: 4px; min-width: 0;
  }
  .rl-fields .rl-check { flex-direction: row; align-items: center; gap: 6px; font-size: 13px; color: var(--text); }
  .rl-warn { margin: 0; font-size: 12px; color: #a4262c; }
  .rl-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .rl-actions button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 4px; border: 1px solid var(--border); }
  .rl-actions .primary { border-color: var(--accent-base); background: var(--accent-base); color: #fff; }
  .rl-actions button:disabled { opacity: 0.55; cursor: default; }
  .rl-spacer { flex: 1; }
  .rl-note { margin: 0; font-size: 13px; color: var(--muted); }
</style>
