<script lang="ts">
  // Losgelöster Mail-Editor in einem eigenen Fenster.
  import Composer from "./Composer.svelte";
  import TitleBar from "./TitleBar.svelte";
  import { inTauri, listAccounts, takeComposeInit } from "./api";
  import type { ComposeInit } from "./compose";
  import { applyAppearance } from "./settings.svelte";
  import { answerSaveRequests, saveOpenComposers } from "./quit";
  import type { Account } from "./types";

  let init = $state<ComposeInit | null>(null);
  let accounts = $state<Account[]>([]);
  let note = $state<string | null>(null);
  let failed = $state(false);

  applyAppearance();
  Promise.all([takeComposeInit<ComposeInit>(), listAccounts()])
    .then(([i, a]) => {
      accounts = a;
      if (i) init = i;
      else failed = true;
    })
    .catch(() => (failed = true));

  // Beendet das Hauptfenster die App, speichert dieses Fenster vorher seinen Entwurf.
  $effect(() => {
    const label = new URLSearchParams(location.search).get("compose") ?? "";
    let stop: (() => void) | undefined;
    void answerSaveRequests(label, saveOpenComposers).then((un) => (stop = un));
    return () => stop?.();
  });

  async function closeWindow() {
    if (inTauri) {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().close();
    } else window.close();
  }

  // Betreff als Fenstertitel.
  $effect(() => {
    const t = init?.subject?.trim() || "Neue Nachricht";
    document.title = t;
  });

  function sent(info: { sendAt: number | null; later: boolean }) {
    if (!info.later || !info.sendAt) return closeWindow();
    init = null;
    note = `Geplant für ${new Date(info.sendAt * 1000).toLocaleString("de-DE", { weekday: "short", day: "numeric", month: "numeric", hour: "2-digit", minute: "2-digit" })}. Bis dahin liegt die Nachricht im Postausgang.`;
  }
</script>

<div class="cw">
  <TitleBar title={init?.subject?.trim() || "Neue Nachricht"} />
  {#if init}
    <Composer {init} {accounts} onclose={closeWindow} onsent={sent} ondiscarded={() => {}} />
  {:else if note}
    <div class="msg"><p>{note}</p><button onclick={closeWindow}>Schließen</button></div>
  {:else if failed}
    <div class="msg"><p>Der Inhalt für dieses Fenster ist nicht mehr da.</p><button onclick={closeWindow}>Schließen</button></div>
  {/if}
</div>

<style>
  .cw { height: 100vh; display: flex; flex-direction: column; background: var(--pane); }
  .msg { margin: auto; max-width: 420px; text-align: center; }
  .msg button { padding: 6px 16px; border: 1px solid var(--border); border-radius: var(--r-md); background: var(--pane); }
</style>
