<script lang="ts">
  import type { Avatar } from "./types";
  import { settings } from "./settings.svelte";
  import { favicon, faviconKnown } from "./api";
  import { measureLogo } from "./avatar";

  // `offline`: nie aus dem Internet laden (z. B. bei Junk-Mails, damit kein Abruf
  // beim Absender verrät, dass die Mail angesehen wurde).
  let { avatar, size = 36, offline = false }: { avatar: Avatar; size?: number; offline?: boolean } = $props();

  // Das Backend holt das Website-Symbol einmal und hebt es verschlüsselt auf;
  // ohne Symbol (oder bis es da ist) zeigen wir Initialen.
  let src = $state<string | null>(null);
  // Überwiegend dunkles Logo: bekommt im dunklen Modus einen hellen Kreis (siehe app.css).
  let dark = $state(false);
  // Bild mit eigenem Grund (etwa ein farbiges Quadrat): füllt den Kreis ganz aus.
  let fill = $state(false);
  // Erst sichtbar, wenn das Bild geladen ist: weich einblenden statt aufploppen.
  let shown = $state(false);
  const initials = $derived(avatar.kind === "favicon" ? avatar.fallback : avatar);
  const wanted = $derived(avatar.kind === "favicon" && !offline && settings.avatars !== "initials" ? avatar : null);

  $effect(() => {
    const a = wanted;
    const known = a ? faviconKnown(a.domain) : undefined;
    src = known ?? null;
    shown = known != null;
    if (!a || known !== undefined) return;
    let alive = true;
    void favicon(a.domain).then((url) => { if (alive) src = url; });
    return () => { alive = false; };
  });
</script>

{#if src}
  <span class="avatar favicon" class:dark-logo={dark} class:fill class:shown style:width="{size}px" style:height="{size}px">
    <img {src} alt="" width={fill ? size : size * 0.62} height={fill ? size : size * 0.62} onerror={() => (src = null)}
      onload={(e) => { ({ dark, fill } = measureLogo(e.currentTarget as HTMLImageElement)); shown = true; }} />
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
  .favicon.fill { overflow: hidden; box-shadow: none; }
  .favicon.fill img { object-fit: cover; border-radius: 50%; }
  .favicon img { opacity: 0; transition: opacity var(--dur-slow, 200ms) ease; }
  .favicon.shown img { opacity: 1; }
</style>
