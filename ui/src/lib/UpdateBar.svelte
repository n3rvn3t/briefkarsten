<script lang="ts">
  // Hinweisleiste für Updates und die regelmäßige Prüfung im Hintergrund.
  import { onDestroy } from "svelte";
  import { settings } from "./settings.svelte";
  import { CHECK_EVERY, checkForUpdate, downloadUpdate, restartForUpdate, shouldAutoDownload, showBanner, update } from "./update.svelte";
  import { openLink } from "./api";
  import Download from "@lucide/svelte/icons/download";
  import X from "@lucide/svelte/icons/x";

  /** Wird gerade eine Mail geschrieben? Dann beim Neustart darauf hinweisen. */
  let { busy = false }: { busy?: boolean } = $props();
  let notes = $state(false);

  let timer: ReturnType<typeof setInterval> | undefined;
  $effect(() => {
    clearInterval(timer);
    if (settings.updates === "off") return;
    // Kurz warten, damit der Start nicht mit Konten-Sync und Prüfung gleichzeitig läuft.
    const first = setTimeout(() => checkForUpdate(), 15_000);
    timer = setInterval(() => checkForUpdate(), CHECK_EVERY);
    return () => { clearTimeout(first); clearInterval(timer); };
  });
  onDestroy(() => clearInterval(timer));

  $effect(() => {
    if (shouldAutoDownload(settings.updates, update.info, update.ready) && !update.installing && !update.error) downloadUpdate();
  });

  const readyNow = $derived(!!update.ready && update.ready === update.info?.version && update.dismissed !== update.ready);
  const visible = $derived(update.installing || readyNow || showBanner(settings.updates, update.info, update.dismissed) || (!!update.error && !!update.info));
</script>

{#if visible && update.info}
  {@const info = update.info}
  <div class="update" role="status">
    <Download size={16} />
    <div class="text">
      {#if update.installing}
        <span>Update auf Version {info.version} wird geladen{update.percent !== null ? ` (${update.percent} %)` : ""} …</span>
      {:else if update.error}
        <span>{update.error}</span>
      {:else if readyNow}
        <span>Version {info.version} ist geladen und geprüft. Zum Installieren startet Briefkarsten neu{busy ? " (deine offene Mail geht dabei verloren, speichere sie vorher als Entwurf)" : ""}. Jetzt neu starten?</span>
      {:else if info.canInstall}
        <span>Version {info.version} ist verfügbar (installiert: {info.current}).</span>
      {:else}
        <span>Version {info.version} ist verfügbar (installiert: {info.current}). Diese Installation aktualisiert sich nicht selbst, bitte das neue Paket laden.</span>
      {/if}
      {#if notes && info.notes}<pre class="notes">{info.notes}</pre>{/if}
    </div>
    {#if !update.installing}
      {#if readyNow}
        <button class="primary" onclick={() => restartForUpdate()}>Jetzt neu starten</button>
      {:else if info.canInstall}
        <button class="primary" onclick={() => downloadUpdate()}>{update.error ? "Erneut versuchen" : "Jetzt aktualisieren"}</button>
      {:else}
        <button class="primary" onclick={() => openLink(info.url)}>Zum Download</button>
      {/if}
      {#if info.notes}<button onclick={() => (notes = !notes)}>{notes ? "Weniger" : "Was ist neu?"}</button>{/if}
      <button aria-label="Später" title="Später" onclick={() => { update.dismissed = info.version; update.error = null; }}><X size={14} /></button>
    {/if}
  </div>
{/if}

<style>
  .update {
    display: flex; align-items: flex-start; gap: 10px; padding: 8px 14px;
    background: var(--accent-soft); border-bottom: 1px solid var(--border); font-size: var(--fs-md);
  }
  .update > :global(svg) { margin-top: 3px; flex: none; color: var(--accent); }
  .text { flex: 1; min-width: 0; padding-top: 3px; }
  .notes { margin: 6px 0 0; white-space: pre-wrap; font: inherit; max-height: 160px; overflow: auto; }
  button { padding: 3px 10px; border-radius: var(--r-md); white-space: nowrap; }
  button.primary { background: var(--accent-base); color: var(--on-accent); }
  :global([data-style="modern"]) .update { border-radius: var(--r-xl); margin: 0 8px 8px; border-bottom: 0; }
</style>
