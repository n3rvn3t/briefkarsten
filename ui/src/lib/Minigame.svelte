<script lang="ts">
  // Easteregg: Briefkarsten (oder Briefkerstin) stellt Briefe zu. Ein kleines Jump and Run auf einem Canvas.
  import { onMount } from "svelte";
  import { createGame, toHex, W, H, type Game } from "./minigame";

  let { onclose }: { onclose: () => void } = $props();
  let canvas: HTMLCanvasElement;
  let game: Game | undefined;

  // Die Farben sind teils `color-mix(…)`-Ausdrücke. Über ein Element auflösen
  // und in „#rrggbb“ umwandeln, damit das Spiel hell und dunkel sicher erkennt.
  function resolve(name: string, fallback: string): string {
    const probe = document.createElement("span");
    probe.style.color = `var(${name}, ${fallback})`;
    canvas.parentElement?.appendChild(probe);
    const hex = toHex(getComputedStyle(probe).color);
    probe.remove();
    return hex ?? fallback;
  }
  onMount(() => {
    game = createGame(canvas, {
      accent: resolve("--accent", "#0f6cbd"),
      text: resolve("--text", "#242424"),
      pane: resolve("--pane", "#ffffff"),
      muted: resolve("--muted", "#616161"),
    });
    canvas.focus();
    return () => game?.destroy();
  });

  function keydown(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Escape") { e.preventDefault(); onclose(); return; }
    if (e.key === " " || e.key === "ArrowUp" || e.key === "w" || e.key === "W") {
      e.preventDefault();
      if (!e.repeat) game?.press();
    } else if (e.key === "p" || e.key === "P") game?.togglePause();
    else if (e.key === "ArrowLeft" || e.key === "ArrowRight") { e.preventDefault(); game?.switchHero(e.key === "ArrowLeft" ? -1 : 1); }
  }
  function keyup(e: KeyboardEvent) {
    if (e.key === " " || e.key === "ArrowUp" || e.key === "w" || e.key === "W") game?.release();
  }
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="game" role="dialog" aria-modal="true" aria-label="Briefkarsten, das Postspiel">
    <header>
      <strong>Briefkarsten &amp; Briefkerstin</strong>
      <span class="hint">Leertaste springen (gedrückt halten für höher, in der Luft nochmal für Doppelsprung) · ← → Figur · P Pause · Esc schließen</span>
      <button class="close" onclick={onclose} aria-label="Schließen">×</button>
    </header>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <canvas bind:this={canvas} width="760" height="280" tabindex="0"
      onkeydown={keydown} onkeyup={keyup}
      onpointerdown={(e) => {
        e.preventDefault(); canvas.focus();
        const r = canvas.getBoundingClientRect();
        // Klick auf eine Figur der Auswahl wählt sie, statt das Spiel zu starten.
        if (game?.pick(((e.clientX - r.left) / r.width) * W, ((e.clientY - r.top) / r.height) * H)) return;
        game?.press();
      }}
      onpointerup={() => game?.release()}></canvas>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 200; display: grid; place-items: center;
    background: color-mix(in srgb, #000 45%, transparent);
  }
  .game {
    background: var(--pane); color: var(--text); border-radius: 12px; overflow: hidden;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.35);
    /* So breit wie das Spielfeld, sonst bleibt rechts ein grauer Streifen. */
    width: min(760px, calc(100vw - 32px));
  }
  header { display: flex; align-items: center; gap: 12px; padding: 8px 12px; border-bottom: 1px solid var(--border); }
  .hint { color: var(--muted); font-size: 12px; flex: 1; min-width: 0; }
  .close { border: 0; background: none; color: var(--text); font-size: 20px; cursor: pointer; line-height: 1; }
  canvas { display: block; width: 100%; outline: none; cursor: pointer; touch-action: none; }
</style>
