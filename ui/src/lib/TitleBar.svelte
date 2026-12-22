<script lang="ts">
  // Eigene Fensterleiste in der Farbe der App: zum Verschieben anfassen, Doppelklick
  // maximiert. Bei „System“ (Einstellungen › Darstellung) zeichnet sie das Betriebssystem.
  import Minus from "@lucide/svelte/icons/minus";
  import Square from "@lucide/svelte/icons/square";
  import Copy from "@lucide/svelte/icons/copy";
  import X from "@lucide/svelte/icons/x";
  import { inTauri } from "./api";
  import { settings } from "./settings.svelte";

  let { title }: { title: string } = $props();
  let maximized = $state(false);

  const win = async () => (await import("@tauri-apps/api/window")).getCurrentWindow();
  async function act(what: "minimize" | "toggleMaximize" | "close") {
    if (inTauri) await (await win())[what]();
  }

  $effect(() => {
    if (!inTauri) return;
    let stop: (() => void) | undefined;
    let gone = false;
    void win().then(async (w) => {
      const read = async () => { maximized = await w.isMaximized(); };
      await read();
      const off = await w.onResized(read);
      if (gone) off();
      else stop = off;
    });
    return () => { gone = true; stop?.(); };
  });
</script>

{#if settings.titlebar !== "system"}
  <div class="titlebar" data-tauri-drag-region>
    <span class="el">{title}</span>
    <button onclick={() => act("minimize")} title="Minimieren" aria-label="Minimieren"><Minus size={16} /></button>
    <button onclick={() => act("toggleMaximize")} title={maximized ? "Verkleinern" : "Maximieren"} aria-label={maximized ? "Verkleinern" : "Maximieren"}>
      {#if maximized}<Copy size={14} style="transform: scaleX(-1)" />{:else}<Square size={13} />{/if}</button>
    <button class="x" onclick={() => act("close")} title="Schließen" aria-label="Schließen"><X size={17} /></button>
  </div>
{/if}

<style>
  /* Über den Dialogen, damit sich das Fenster auch dann verschieben und schließen lässt. */
  .titlebar { flex: none; position: relative; z-index: 150; display: flex; align-items: stretch; height: 34px; padding-left: 20px; background: var(--bg); user-select: none; -webkit-user-select: none; cursor: default; }
  .titlebar > span { flex: 1; align-self: center; font-size: var(--fs-sm); font-weight: 600; color: var(--muted); pointer-events: none; }
  button { flex: none; display: flex; align-items: center; justify-content: center; width: 46px; color: var(--muted); }
  button:hover { background: var(--hover); color: var(--text); }
  .x:hover { background: #c42b1c; color: #fff; }
</style>
