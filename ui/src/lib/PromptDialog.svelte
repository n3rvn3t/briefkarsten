<script lang="ts">
  // Kleiner Dialog: Name eingeben (mit `value`) oder nur bestätigen (ohne).
  let {
    title, text = "", label = "Name", value, action, danger = false, secret = false, onsubmit, onclose, alt, note,
  }: {
    /** Kleine Zeile mit Link unter dem Text, etwa eine Quellenangabe. */
    note?: { text: string; onclick: () => void };
    /** Zweite Aktion neben der Hauptaktion (z. B. „Öffnen“ neben „Speichern“). */
    alt?: { label: string; onclick: () => Promise<void> };
    title: string;
    text?: string;
    label?: string;
    value?: string;
    action: string;
    danger?: boolean;
    /** Passwortfeld: verdeckte Eingabe, Leerzeichen bleiben erhalten. */
    secret?: boolean;
    /** Darf werfen; die Meldung erscheint dann im Dialog. */
    onsubmit: (value: string) => Promise<void>;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let input = $state(value ?? "");
  let busy = $state(false);
  let error = $state<string | null>(null);
  // svelte-ignore state_referenced_locally
  const withInput = value !== undefined;

  async function runAlt() {
    if (!alt) return;
    busy = true;
    error = null;
    try {
      await alt.onclick();
      onclose();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }

  async function submit(e: Event) {
    e.preventDefault();
    if (withInput && !input.trim()) return;
    busy = true;
    error = null;
    try {
      await onsubmit(secret ? input : input.trim());
      onclose();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !busy && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !busy && onclose()}>
  <form class="dialog" onsubmit={submit} aria-labelledby="prompt-title">
    <h2 id="prompt-title">{title}</h2>
    {#if text}<p class="text">{text}</p>{/if}
    {#if note}<button type="button" class="note" onclick={note.onclick}>{note.text}</button>{/if}
    {#if withInput}
      <label>{label}
        <!-- svelte-ignore a11y_autofocus -->
        <input type={secret ? "password" : "text"} bind:value={input} autofocus onfocus={(e) => e.currentTarget.select()} /></label>
    {/if}
    {#if error}<div class="error" role="alert">{error}</div>{/if}
    <div class="actions">
      <!-- Bei gefährlichen Aktionen steht der Fokus auf „Abbrechen“, damit Enter nichts löscht. -->
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" class="secondary" onclick={onclose} disabled={busy} autofocus={!withInput && danger}>Abbrechen</button>
      {#if alt}<button type="button" class="secondary" onclick={runAlt} disabled={busy}>{alt.label}</button>{/if}
      <!-- svelte-ignore a11y_autofocus -->
      <button type="submit" class="primary" class:danger disabled={busy || (withInput && !input.trim())} autofocus={!withInput && !danger}>
        {busy ? "Bitte warten …" : action}</button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 20;
  }
  .dialog {
    width: 420px; padding: 18px 20px; background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0; font-size: var(--fs-lg); font-weight: 600; }
  .text { white-space: pre-line; overflow-wrap: anywhere; margin: 0; font-size: var(--fs-md); line-height: 1.45; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  input {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm);
  }
  input:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  .note { align-self: flex-start; padding: 0; border: 0; background: none; color: var(--accent); font-size: var(--fs-sm); cursor: pointer; }
  .note:hover { text-decoration: underline; }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--border); }
  .actions .primary { border-color: var(--primary); background: var(--primary); color: var(--on-primary); }
  .actions .primary.danger { border-color: #c50f1f; background: #c50f1f; }
  .actions button:disabled { opacity: 0.6; cursor: default; }
</style>
