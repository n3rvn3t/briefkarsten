<script lang="ts">
  import type { Avatar } from "./types";
  import { settings } from "./settings.svelte";

  // `offline`: nie aus dem Internet laden (z. B. bei Junk-Mails, damit kein Abruf
  // beim Absender verrät, dass die Mail angesehen wurde).
  let { avatar, size = 36, offline = false }: { avatar: Avatar; size?: number; offline?: boolean } = $props();

  // Favicon-Kandidaten der Reihe nach probieren, danach Initialen zeigen.
  let index = $state(0);
  let failed = $state(false);

  const initials = $derived(avatar.kind === "favicon" ? avatar.fallback : avatar);
  const src = $derived(avatar.kind === "favicon" && !failed && !offline && settings.avatars !== "initials" ? avatar.candidates[index] : null);

  function next() {
    if (avatar.kind === "favicon" && index + 1 < avatar.candidates.length) index += 1;
    else failed = true;
  }
</script>

{#if src}
  <span class="avatar favicon" style:width="{size}px" style:height="{size}px">
    <img {src} alt="" width={size * 0.6} height={size * 0.6} onerror={next} referrerpolicy="no-referrer" />
  </span>
{:else}
  <span class="avatar" style:width="{size}px" style:height="{size}px" style:background={initials.color}
    style:font-size="{size * 0.4}px">{initials.text}</span>
{/if}

<style>
  .avatar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    border-radius: 50%;
    color: #fff;
    font-weight: 600;
    user-select: none;
  }
  .favicon {
    background: #fff;
    box-shadow: inset 0 0 0 1px var(--border);
  }
  img { object-fit: contain; }
</style>
