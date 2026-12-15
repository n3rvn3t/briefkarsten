<script lang="ts">
  // Statusanzeige oben rechts neben der Suche: grüner Ring = alles aktuell,
  // gelber Teilring (dreht sich) = Abgleich läuft, grauer Ring = offline (lokaler Stand),
  // roter Ring mit „!“ = Fehler. Ein Klick zeigt den Stand je Konto, auch Fehler einzelner Ordner.
  import type { Account } from "./types";
  import { kindLabel, syncOverall, type AcctSync, type LoadProgress } from "./syncstatus";

  let { accounts, info, loading, folderName, onretry }: {
    accounts: Account[];
    info: Record<string, AcctSync>;
    loading: LoadProgress[];
    folderName: (account: string, folder: string) => string;
    onretry: () => void;
  } = $props();

  let open = $state(false);
  let btn = $state<HTMLButtonElement>();
  let pos = $state({ top: 0, right: 0 });

  const overall = $derived(syncOverall(accounts.map((a) => a.id), info, loading));
  const label = $derived(
    overall === "error" ? "Fehler beim Abgleich"
    : overall === "sync" ? "Synchronisierung läuft"
    : overall === "offline" ? "Offline, lokaler Stand"
    : "Alles aktuell",
  );

  function toggle() {
    if (!open && btn) {
      const r = btn.getBoundingClientRect();
      pos = { top: r.bottom + 6, right: Math.max(8, window.innerWidth - r.right) };
    }
    open = !open;
  }

  const time = (t: number) => new Date(t).toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
  const pct = (p: LoadProgress) => (p.total ? Math.round((p.done / p.total) * 100) : 0);
</script>

<svelte:window onclick={(e) => open && !(e.target as Element).closest(".syncstatus, .syncpop") && (open = false)}
  onkeydown={(e) => open && e.key === "Escape" && (open = false)} />

<button class="syncstatus" bind:this={btn} onclick={toggle} title={label} aria-label="Status: {label}" aria-expanded={open}>
  <span class="ring st-{overall}"></span>
</button>

{#if open}
  <div class="syncpop st-{overall}" role="dialog" aria-label="Status der Konten" style:top="{pos.top}px" style:right="{pos.right}px">
    <h5><i></i>{label}</h5>
    {#each accounts as a (a.id)}
      {@const s = info[a.id]}
      {@const ps = loading.filter((p) => p.account_id === a.id)}
      <div class="sp-acct">
        <b>{a.email}</b>
        {#if s?.error}
          <span class="bad">{kindLabel(s.kind)}</span>
          <div class="muted">{s.error}</div>
        {:else if s?.running || ps.length}
          <span class="muted">läuft …</span>
        {:else if s?.offline}
          <span class="off">offline</span>
          <div class="muted">Server nicht erreichbar. Angezeigt wird der lokale Stand; Briefkarsten gleicht ab, sobald das Netz zurück ist.</div>
        {:else}
          <span class="ok">✓ aktuell</span>
        {/if}
        {#each ps as p (p.folder)}
          <div class="muted">Lade „{folderName(p.account_id, p.folder)}“ · {p.done.toLocaleString("de-DE")} von {p.total.toLocaleString("de-DE")}</div>
          <div class="bar"><span style:width="{pct(p)}%"></span></div>
        {/each}
        {#each Object.entries(s?.folders ?? {}) as [path, msg] (path)}
          <div class="muted fold">⚠ „{folderName(a.id, path)}“: {msg}</div>
        {/each}
        {#if s?.at && !s.running && !ps.length}<div class="muted">Zuletzt abgeglichen um {time(s.at)}</div>{/if}
      </div>
    {:else}
      <div class="muted">Noch kein Konto eingerichtet.</div>
    {/each}
    {#if overall === "error" || overall === "offline"}<button class="retry" onclick={() => { open = false; onretry(); }}>Jetzt erneut versuchen</button>{/if}
  </div>
{/if}

<style>
  .syncstatus { --c: #3fae49; margin-left: 6px; width: 30px; height: 30px; padding: 0; flex: none; display: flex; align-items: center; justify-content: center; border-radius: 50%; }
  .syncstatus:hover { background: var(--hover); }
  .ring { display: block; flex: none; box-sizing: border-box; width: 16px; height: 16px; min-width: 16px; max-width: 16px; border-radius: 50%; border: 2.5px solid var(--c); position: relative; }
  .ring.st-ok { --c: #3fae49; }
  .ring.st-sync { --c: #e3a21a; border-color: color-mix(in srgb, var(--c) 30%, transparent); border-top-color: var(--c); }
  .ring.st-error { --c: #d13438; }
  .ring.st-offline { --c: #8a8886; }
  .ring.st-error::after { content: "!"; position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; font: 800 9px system-ui, sans-serif; color: var(--c); }
  @media (prefers-reduced-motion: no-preference) { .ring.st-sync { animation: bk-spin 1s linear infinite; } }
  .syncpop { --c: #3fae49; position: fixed; z-index: 60; width: 300px; max-height: 70vh; overflow: auto; padding: 12px 14px; background: var(--pane); color: var(--text);
    border: 1px solid var(--border); border-radius: var(--r-xl); box-shadow: 0 10px 30px rgb(0 0 0 / 0.2); font-size: var(--fs-md); }
  .syncpop.st-sync { --c: #e3a21a; }
  .syncpop.st-error { --c: #d13438; }
  .syncpop.st-offline { --c: #8a8886; }
  h5 { margin: 0 0 4px; font-size: var(--fs-md); display: flex; align-items: center; gap: 8px; }
  h5 i { width: 8px; height: 8px; border-radius: 50%; background: var(--c); display: inline-block; }
  .sp-acct { margin-top: 8px; }
  .sp-acct b { font-weight: 600; margin-right: 4px; word-break: break-all; }
  .muted { color: var(--muted); font-size: var(--fs-sm); }
  .ok { color: #107c10; }
  .bad { color: #c42b1c; }
  .off { color: var(--muted); }
  .fold { margin-top: 2px; }
  :global([data-theme="dark"]) .ok { color: #6ccb5f; }
  :global([data-theme="dark"]) .bad { color: #ff99a4; }
  .bar { height: 4px; border-radius: var(--r-xs); background: var(--border); margin-top: 4px; overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--accent); }
  .retry { margin-top: 10px; padding: 5px 10px; border-radius: var(--r-md); border: 1px solid var(--border); background: var(--bg); color: var(--accent); }
</style>
