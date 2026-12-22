<script lang="ts">
  // Rückfrage beim Beenden (wie in Outlook): „Trotzdem beenden“ oder „Nicht beenden“.
  // Mit Mails im Postausgang zählt „Trotzdem beenden“ herunter und beendet dann von selbst.
  import { QUIT_COUNTDOWN } from "./quit";

  let { lines, countdown, onquit, oncancel }: {
    lines: string[];
    countdown: boolean;
    onquit: () => void;
    oncancel: () => void;
  } = $props();

  let left = $state(QUIT_COUNTDOWN);
  $effect(() => {
    if (!countdown) return;
    const t = setInterval(() => {
      left -= 1;
      if (left <= 0) { clearInterval(t); onquit(); }
    }, 1000);
    return () => clearInterval(t);
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); oncancel(); } }} />

<div class="backdrop" role="presentation">
  <div class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="quit-title" aria-describedby="quit-text">
    <h2 id="quit-title">Briefkarsten beenden?</h2>
    <div id="quit-text">
      {#each lines as l (l)}<p>{l}</p>{/each}
      {#if countdown}<p class="hint">Ohne Antwort beendet sich Briefkarsten in {left} Sekunden. Die Mails bleiben im Postausgang und werden beim nächsten Start gesendet.</p>{/if}
    </div>
    <div class="actions">
      <!-- svelte-ignore a11y_autofocus -->
      <button class="primary" onclick={oncancel} autofocus>Nicht beenden</button>
      <button onclick={onquit}>Trotzdem beenden{#if countdown}{` (${left})`}{/if}</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 30;
  }
  .dialog {
    width: 440px; padding: 18px 20px; background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0; font-size: var(--fs-lg); font-weight: 600; }
  p { margin: 0 0 6px; font-size: var(--fs-md); line-height: 1.45; }
  .hint { color: var(--muted); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--border); font-variant-numeric: tabular-nums; }
  .actions .primary { border-color: var(--primary); background: var(--primary); color: var(--on-primary); }
</style>
