<script lang="ts">
  // PST-Import: Datei wählen (Rust-Seite), Ordner ansehen, Zielkonto wählen.
  // Der Import selbst läuft danach im Hintergrund; Fortschritt in der Statusleiste.
  import FileUp from "@lucide/svelte/icons/file-up";
  import FolderIcon from "@lucide/svelte/icons/folder";
  import { choosePstFile, type PstChosen } from "./api";
  import type { Account } from "./types";

  let {
    accounts, account, onstart, onclose,
  }: {
    accounts: Account[];
    /** Vorauswahl, etwa aus dem Kontextmenü eines Kontos. */
    account?: string;
    onstart: (accountId: string, file: PstChosen) => void;
    onclose: () => void;
  } = $props();

  const imap = $derived(accounts.filter((a) => a.incoming.protocol === "imap"));
  // svelte-ignore state_referenced_locally
  let target = $state(account && accounts.some((a) => a.id === account && a.incoming.protocol === "imap") ? account : "");
  let chosen = $state<PstChosen | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    if (!target && imap.length) target = imap[0].id;
  });

  const total = $derived(chosen ? chosen.folders.reduce((n, f) => n + f.count, 0) : 0);
  const fmtSize = (b: number) =>
    b >= 1e9 ? `${(b / 1e9).toLocaleString("de-DE", { maximumFractionDigits: 1 })} GB`
    : b >= 1e6 ? `${(b / 1e6).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB`
    : `${Math.max(1, Math.round(b / 1e3)).toLocaleString("de-DE")} KB`;

  async function pick() {
    busy = true;
    error = null;
    try {
      const c = await choosePstFile();
      if (c) chosen = c;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  function start(e: Event) {
    e.preventDefault();
    if (!chosen || !target || !total) return;
    onstart(target, chosen);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !busy && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !busy && onclose()}>
  <form class="dialog" aria-labelledby="pst-title" onsubmit={start}>
    <h2 id="pst-title">Outlook-Datendatei importieren</h2>
    <p class="text">Die Mails aus der .pst-Datei werden in einen neuen Ordner „PST-Import …“ des gewählten Kontos
      hochgeladen. Die Ordnerstruktur bleibt erhalten, bestehende Ordner werden nicht verändert. Kontakte, Termine und
      Aufgaben werden übersprungen.</p>

    {#if !imap.length}
      <div class="error" role="alert">Für den Import wird ein IMAP-Konto gebraucht, weil die Mails auf dem Server landen.</div>
    {:else}
      <div class="file">
        <button type="button" class="secondary" onclick={pick} disabled={busy}><FileUp size={15} />
          {busy ? "Datei wird gelesen …" : chosen ? "Andere Datei …" : "Datei wählen …"}</button>
        {#if chosen}<span class="name" title={chosen.name}>{chosen.name} · {fmtSize(chosen.size)}</span>{/if}
      </div>

      {#if chosen}
        <div class="tree" aria-label="Ordner in der Datei">
          {#each chosen.folders as f, i (i)}
            <div class="pf-row" class:pf-zero={!f.count} style="padding-left: {8 + f.depth * 16}px">
              <FolderIcon size={14} /><span class="fname">{f.name}</span>
              <span class="count">{f.count.toLocaleString("de-DE")}</span>
            </div>
          {/each}
        </div>
        <p class="sum">{total ? `${total.toLocaleString("de-DE")} Mails in ${chosen.folders.filter((f) => f.count).length} Ordnern` : "Diese Datei enthält keine Mails."}</p>
      {/if}

      <label>Zielkonto
        <select bind:value={target}>
          {#each imap as a (a.id)}<option value={a.id}>{a.display_name ? `${a.display_name} (${a.email})` : a.email}</option>{/each}
        </select></label>
    {/if}

    {#if error}<div class="error" role="alert">{error}</div>{/if}
    <div class="actions">
      <button type="button" class="secondary" onclick={onclose} disabled={busy}>Abbrechen</button>
      <button type="submit" class="primary" disabled={busy || !chosen || !target || !total}>Importieren</button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 20;
  }
  .dialog {
    width: 480px; max-height: 86vh; padding: 18px 20px; background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0; font-size: var(--fs-lg); font-weight: 600; }
  .text { margin: 0; font-size: var(--fs-md); line-height: 1.45; color: var(--muted); }
  .file { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .file button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: var(--r-sm); border: 1px solid var(--border); flex: none; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-md); }
  .tree {
    border: 1px solid var(--border); border-radius: var(--r-md); background: var(--bg);
    max-height: 240px; overflow: auto; padding: 4px 0; font-size: var(--fs-md);
  }
  .pf-row { display: flex; align-items: center; gap: 6px; padding: 3px 10px 3px 8px; color: var(--text); }
  .pf-row.pf-zero { color: var(--muted); }
  .fname { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .count { font-variant-numeric: tabular-nums; color: var(--muted); }
  .sum { margin: 0; font-size: var(--fs-md); }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  select {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm);
  }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--border); }
  .actions .primary { border-color: var(--primary); background: var(--primary); color: var(--on-primary); }
  .actions button:disabled { opacity: 0.6; cursor: default; }
</style>
