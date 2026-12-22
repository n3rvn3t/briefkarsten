<script lang="ts">
  // Aufklappbarer Abschnitt in den Einstellungen (Menüs, Spalten).
  import type { Snippet } from "svelte";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";

  let { title, hint, count, open, ontoggle, children }: {
    title: string; hint: string; count: string; open: boolean; ontoggle?: () => void; children: Snippet;
  } = $props();
</script>

<section class="fold" class:open>
  <button class="head" onclick={() => ontoggle?.()} aria-expanded={open}>
    <span class="chev" class:rot={open}><ChevronRight size={16} /></span>
    <span class="txt"><strong>{title}</strong><span class="hint">{hint}</span></span>
    <span class="count">{count}</span>
  </button>
  {#if open}<div class="body">{@render children()}</div>{/if}
</section>

<style>
  .fold { border-radius: var(--r-lg); margin-bottom: 8px; background: var(--soft); }
  .head { width: 100%; display: flex; align-items: center; gap: 8px; padding: 11px 14px 11px 10px; text-align: left; border-radius: var(--r-lg); }
  .head:hover { background: var(--hover); }
  .chev { display: flex; color: var(--muted); transition: transform 0.15s; }
  .chev.rot { transform: rotate(90deg); }
  .txt { flex: 1; min-width: 0; display: flex; flex-direction: column; font-size: var(--fs-md); }
  .txt strong { font-weight: 600; }
  .hint { color: var(--muted); font-size: var(--fs-md); }
  .count { color: var(--muted); font-size: var(--fs-sm); white-space: nowrap; }
  .body { padding: 2px 14px 12px; }
</style>
