<script lang="ts">
  // Weitere Absenderadressen eines Kontos. Gespeichert wird, sobald ein Feld verlassen wird
  // und die Adresse vollständig ist.
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import { isEmail } from "./accounts";
  import type { Account, Address } from "./types";

  let { account, onsave }: { account: Account; onsave: (aliases: Address[]) => void } = $props();

  // svelte-ignore state_referenced_locally
  let rows = $state((account.aliases ?? []).map((a) => ({ name: a.name ?? "", email: a.email })));
  const clean = (e: string) => e.trim().toLowerCase();
  const twice = (i: number) => clean(rows[i].email) === clean(account.email) || rows.some((r, k) => k < i && clean(r.email) === clean(rows[i].email));
  const problem = (i: number) => !rows[i].email.trim() ? null : !isEmail(rows[i].email) ? "Diese Adresse ist unvollständig." : twice(i) ? "Diese Adresse gibt es schon." : null;

  function store() {
    const list = rows.filter((r, i) => r.email.trim() && !problem(i)).map((r) => ({ name: r.name.trim() || null, email: r.email.trim() }));
    if (JSON.stringify(list) !== JSON.stringify(account.aliases ?? [])) onsave(list);
  }
</script>

<div class="aliases" role="group" aria-label="Weitere Absenderadressen">
  <span class="head">Weitere Absenderadressen</span>
  {#each rows as r, i (r)}
    <div class="row">
      <input bind:value={r.email} type="email" placeholder="info@firma.de" aria-label="Absenderadresse {i + 1}" aria-invalid={!!problem(i)} onchange={store} />
      <input bind:value={r.name} placeholder={account.display_name === account.email ? "Name (optional)" : account.display_name} aria-label="Name zu Absenderadresse {i + 1}" onchange={store} />
      <button type="button" class="ib" title="Entfernen" aria-label="{r.email || 'Leere Zeile'} entfernen" onclick={() => { rows.splice(i, 1); store(); }}><X size={16} /></button>
    </div>
    {#if problem(i)}<p class="bad">{problem(i)}</p>{/if}
  {/each}
  <button type="button" class="add" onclick={() => rows.push({ name: "", email: "" })}><Plus size={15} />Adresse hinzufügen</button>
  <p>Beim Schreiben wählst du den Absender im Feld „Von“. Antworten gehen von der Adresse raus, an die die Mail kam. Dein Mailserver muss das Senden mit der Adresse erlauben.</p>
</div>

<style>
  .aliases { margin-top: 14px; }
  .head { display: block; margin-bottom: 4px; font-size: var(--fs-md); color: var(--muted); }
  .row { display: grid; grid-template-columns: minmax(0, 3fr) minmax(0, 2fr) 32px; gap: 8px; margin-top: 6px; }
  input { font: inherit; min-width: 0; padding: 7px 10px; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: var(--r-md); }
  input[aria-invalid="true"] { border-color: var(--danger); }
  .ib { min-width: 32px; height: 34px; color: var(--muted); }
  .add { display: inline-flex; align-items: center; gap: 5px; margin-top: 8px; color: var(--accent); font-size: var(--fs-md); font-weight: 600; }
  p { margin: 6px 0 0; font-size: var(--fs-sm); color: var(--muted); }
  .bad { color: var(--danger); }
</style>
