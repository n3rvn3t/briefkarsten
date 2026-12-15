<script lang="ts">
  // Quelltext einer Mail: Kopfzeilen und Rohdaten, nur lesen und kopieren.
  import X from "@lucide/svelte/icons/x";
  import Copy from "@lucide/svelte/icons/copy";
  import Check from "@lucide/svelte/icons/check";
  import { splitSource } from "./source";

  let { subject, load, onclose }: {
    subject: string;
    /** Liefert den Rohtext der Mail. */
    load: () => Promise<string>;
    onclose: () => void;
  } = $props();

  /** Sehr große Mails (Anhänge) nur bis hierhin anzeigen; Kopieren nimmt trotzdem alles. */
  const SHOW_MAX = 1_000_000;

  let raw = $state<string | null>(null);
  let error = $state<string | null>(null);
  let tab = $state<"headers" | "source">("headers");
  let copied = $state(false);

  // svelte-ignore state_referenced_locally
  load().then((r) => (raw = r)).catch((e) => (error = String(e)));

  const parts = $derived(raw === null ? null : splitSource(raw));
  const shown = $derived(parts === null ? "" : tab === "headers" ? parts.headers : raw!.slice(0, SHOW_MAX));
  const cut = $derived(tab === "source" && raw !== null && raw.length > SHOW_MAX);

  async function copy() {
    if (raw === null || !parts) return;
    await navigator.clipboard.writeText(tab === "headers" ? parts.headers : raw);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="src-title">
    <header>
      <h2 id="src-title">Quelltext: {subject || "(kein Betreff)"}</h2>
      <button class="icon" onclick={onclose} aria-label="Schließen" title="Schließen"><X size={18} /></button>
    </header>
    <div class="bar">
      <div class="tabs" role="tablist">
        <button role="tab" aria-selected={tab === "headers"} onclick={() => (tab = "headers")}>Kopfzeilen</button>
        <button role="tab" aria-selected={tab === "source"} onclick={() => (tab = "source")}>Gesamter Quelltext</button>
      </div>
      <button class="copy" onclick={copy} disabled={raw === null}>
        {#if copied}<Check size={15} /> Kopiert{:else}<Copy size={15} /> Kopieren{/if}
      </button>
    </div>
    <div class="body">
      {#if error}
        <p class="error" role="alert">Quelltext konnte nicht geladen werden: {error}</p>
      {:else if raw === null}
        <p class="hint">Wird geladen …</p>
      {:else}
        <pre>{shown}</pre>
        {#if cut}
          <p class="hint">Angezeigt werden die ersten {SHOW_MAX.toLocaleString("de-DE")} Zeichen. „Kopieren“ übernimmt den vollständigen Quelltext.</p>
        {/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 20;
  }
  .dialog {
    width: min(960px, 94vw); height: min(720px, 88vh); display: flex; flex-direction: column;
    background: var(--pane); color: var(--text); border-radius: var(--r-xl); box-shadow: var(--shadow-dialog); overflow: hidden;
  }
  header { display: flex; align-items: center; gap: 12px; padding: 14px 16px 8px 20px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: var(--fs-base); font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .icon { padding: 6px; border-radius: var(--r-md); display: flex; color: var(--muted); }
  .icon:hover { background: var(--hover); color: var(--text); }
  .bar { display: flex; align-items: center; justify-content: space-between; padding: 0 16px 0 20px; border-bottom: 1px solid var(--border); }
  .tabs { display: flex; gap: 4px; }
  .tabs button { padding: 8px 10px; font-size: var(--fs-md); color: var(--muted); border-bottom: 2px solid transparent; }
  .tabs button[aria-selected="true"] { color: var(--text); font-weight: 600; border-bottom-color: var(--accent); }
  .copy { display: flex; align-items: center; gap: 6px; padding: 5px 10px; border-radius: var(--r-md); font-size: var(--fs-md); }
  .copy:hover:not(:disabled) { background: var(--hover); }
  .body { flex: 1; min-height: 0; overflow: auto; padding: 12px 20px 16px; }
  pre {
    margin: 0; font-family: ui-monospace, "Cascadia Mono", "DejaVu Sans Mono", Menlo, monospace; font-size: var(--fs-md); line-height: 1.5;
    white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; outline: none;
  }
  .hint { color: var(--muted); font-size: var(--fs-md); }
  .error { color: var(--danger, #d13438); font-size: var(--fs-md); }
</style>
