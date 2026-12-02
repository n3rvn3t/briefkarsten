<script lang="ts">
  // Postausgang: Mails, die mangels Verbindung noch nicht gesendet wurden.
  import Send from "@lucide/svelte/icons/send";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import { removeOutbox, sendOutbox, type OutboxEntry } from "./api";
  import type { Account } from "./types";

  let { items, accounts, account, onclose, onchanged }: {
    items: OutboxEntry[];
    accounts: Account[];
    /** Name des Kontos, wenn nur dessen Postausgang gezeigt wird. */
    account?: string;
    onclose: () => void;
    /** Nach Senden oder Löschen: Liste neu laden. */
    onchanged: () => Promise<void>;
  } = $props();

  let busy = $state(false);
  let error = $state<string | null>(null);
  let note = $state<string | null>(null);

  const when = (s: number) => new Date(s * 1000).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "short" });
  const acct = (id: string) => accounts.find((a) => a.id === id);

  async function sendAll() {
    busy = true;
    error = note = null;
    try {
      const n = await sendOutbox();
      await onchanged();
      note = n ? `${n} ${n === 1 ? "Nachricht" : "Nachrichten"} gesendet.` : "Noch keine Verbindung, die Nachrichten warten weiter.";
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function remove(it: OutboxEntry) {
    busy = true;
    error = null;
    try {
      await removeOutbox(it.account_id, it.id);
      await onchanged();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !busy && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !busy && onclose()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="ob-title">
    <h2 id="ob-title">Postausgang{account && accounts.length > 1 ? ` · ${account}` : ""}</h2>
    <p class="text">Diese Nachrichten konnten mangels Verbindung noch nicht gesendet werden. Briefkarsten versucht es bei jedem
      Abgleich erneut; sie liegen bis dahin verschlüsselt auf diesem Gerät.</p>
    {#if items.length}
      <ul class="ob-list">
        {#each items as it (`${it.account_id}:${it.id}`)}
          <li>
            <div class="ob-main">
              <strong>{it.subject || "(kein Betreff)"}</strong>
              <span class="ob-meta">An {it.recipients.join(", ")} · {when(it.created)}{accounts.length > 1 && !account ? ` · ${acct(it.account_id)?.display_name ?? ""}` : ""}</span>
              {#if it.last_error}<span class="ob-err"><TriangleAlert size={13} /> {it.last_error}</span>{/if}
            </div>
            <button class="icon" onclick={() => remove(it)} disabled={busy} title="Aus dem Postausgang löschen (wird nicht gesendet)"
              aria-label="Löschen"><Trash2 size={15} /></button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="text">Der Postausgang ist leer.</p>
    {/if}
    {#if note}<div class="note" role="status">{note}</div>{/if}
    {#if error}<div class="error" role="alert">{error}</div>{/if}
    <div class="actions">
      <button class="secondary" onclick={onclose} disabled={busy}>Schließen</button>
      <button class="primary" onclick={sendAll} disabled={busy || !items.length}><Send size={14} /> {busy ? "Bitte warten …" : "Jetzt senden"}</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 20;
  }
  .dialog {
    width: 480px; max-height: 86vh; padding: 18px 20px; background: var(--pane); color: var(--text); border-radius: 8px;
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.3); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .text { margin: 0; font-size: 13px; line-height: 1.45; color: var(--muted); }
  .ob-list { list-style: none; margin: 0; padding: 0; border: 1px solid var(--border); border-radius: 6px; overflow: auto; max-height: 300px; }
  .ob-list li { display: flex; align-items: flex-start; gap: 8px; padding: 8px 10px; border-bottom: 1px solid var(--border); }
  .ob-list li:last-child { border-bottom: 0; }
  .ob-main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; font-size: 13px; }
  .ob-main strong { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ob-meta { color: var(--muted); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ob-err { display: inline-flex; align-items: center; gap: 4px; color: #a4262c; font-size: 12px; }
  .icon { padding: 4px; border-radius: 4px; color: var(--muted); }
  .icon:hover:not(:disabled) { background: var(--hover); color: var(--text); }
  .note { background: color-mix(in srgb, var(--accent-base) 10%, var(--pane)); padding: 8px 10px; border-radius: 4px; font-size: 13px; }
  .error { background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 4px; font-size: 13px; }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
  .actions button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; border-radius: 4px; border: 1px solid var(--border); }
  .actions .primary { border-color: var(--accent-base); background: var(--accent-base); color: #fff; }
  .actions button:disabled { opacity: 0.6; cursor: default; }
</style>
