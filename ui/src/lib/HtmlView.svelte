<script lang="ts">
  // Zeigt eine bereits im Backend bereinigte HTML-Mail in einem iframe ohne
  // Skriptrechte. „allow-same-origin“ ist nötig, damit die App die Höhe messen
  // und Link-Klicks abfangen kann; ohne „allow-scripts“ kann der Inhalt selbst
  // nichts ausführen. Zusätzlich gilt die CSP aus dem Dokument.
  let { html, onlink }: { html: string; onlink: (href: string) => void } = $props();

  let frame = $state<HTMLIFrameElement | null>(null);
  let height = $state(200);

  function setup() {
    const doc = frame?.contentDocument;
    if (!doc) return;
    const measure = () => (height = Math.max(60, doc.documentElement.scrollHeight));
    measure();
    // Bilder laden nach: Höhe nachziehen.
    new ResizeObserver(measure).observe(doc.body);
    doc.addEventListener("click", (e) => {
      const a = (e.target as Element | null)?.closest?.("a");
      if (!a) return;
      e.preventDefault();
      const href = a.getAttribute("href");
      if (href) onlink(href);
    });
  }
</script>

<iframe
  bind:this={frame}
  class="mail-html"
  title="Nachrichteninhalt"
  sandbox="allow-same-origin"
  referrerpolicy="no-referrer"
  srcdoc={html}
  style:height="{height}px"
  onload={setup}
></iframe>

<style>
  .mail-html { display: block; width: 100%; border: 0; background: #fff; color-scheme: light; border-radius: 6px; margin-top: 16px; }
</style>
