<script lang="ts">
  // Zeigt eine bereits im Backend bereinigte HTML-Mail in einem iframe ohne
  // Skriptrechte. „allow-same-origin“ ist nötig, damit die App die Höhe messen
  // und Link-Klicks abfangen kann; ohne „allow-scripts“ kann der Inhalt selbst
  // nichts ausführen. Zusätzlich gilt die CSP aus dem Dokument.
  // Beim Überfahren eines Links zeigt eine Einblendung das echte Ziel und eine
  // lokale Einschätzung (siehe linkcheck.ts).
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import ShieldQuestion from "@lucide/svelte/icons/shield-question-mark";
  import ShieldAlert from "@lucide/svelte/icons/shield-x";
  import Link2 from "@lucide/svelte/icons/link-2";
  import { checkLink, type LinkCheck } from "./linkcheck";
  import { forwardKey } from "./shortcuts";
  import { settings } from "./settings.svelte";

  let { html, onlink, oncontext, spam = false, zoom = 100, light = false }: {
    html: string; onlink: (href: string, text: string) => void; spam?: boolean;
    /** Diese Mail auch im dunklen Modus hell zeigen (Sonne/Mond über der Mail). */
    light?: boolean;
    /** Rechtsklick in die Mail (ohne Textauswahl), Koordinaten im App-Fenster. */
    oncontext?: (x: number, y: number) => void;
    /** Vergrößerung des Mailtexts in Prozent. */
    zoom?: number;
  } = $props();

  let frame = $state<HTMLIFrameElement | null>(null);
  let height = $state(200);
  let tip = $state<{ check: LinkCheck; x: number; y: number; above: boolean } | null>(null);

  // Dokumente, an denen die Handler schon hängen (setup kann doppelt kommen).
  const ready = new WeakSet<Document>();

  function setup() {
    const doc = frame?.contentDocument;
    // Vor dem eigentlichen Inhalt steht kurz ein leeres about:blank-Dokument.
    if (!doc || !doc.body || ready.has(doc) || doc.URL !== "about:srcdoc") return;
    ready.add(doc);
    // Höhe des Inhalts messen. Dafür den Rahmen kurz auf 0 setzen: Sonst ist scrollHeight nie
    // kleiner als die aktuelle Rahmenhöhe (die Mail kann nicht mehr schrumpfen, z. B. nach dem
    // Verbreitern), und Mails mit „height: 100%“ oder „100vh“ wachsen mit dem Rahmen mit.
    // Passiert synchron vor dem nächsten Zeichnen, daher ohne Flackern.
    const measure = () => {
      const f = frame;
      if (!f) return;
      const prev = f.style.height;
      f.style.height = "0px";
      const h = Math.max(Math.ceil(doc.documentElement.getBoundingClientRect().height), doc.documentElement.scrollHeight, doc.body?.scrollHeight ?? 0);
      f.style.height = prev;
      height = Math.max(60, h);
    };
    measureNow = measure;
    applyZoom(doc);
    applyDark(doc);
    measure();
    // Bilder laden nach: Höhe nachziehen.
    new ResizeObserver(measure).observe(doc.body);
    doc.addEventListener("click", (e) => {
      const a = (e.target as Element | null)?.closest?.("a");
      if (!a) return;
      e.preventDefault();
      const href = a.getAttribute("href");
      if (href) onlink(href, a.textContent ?? "");
    });
    doc.addEventListener("mouseover", (e) => {
      const a = (e.target as Element | null)?.closest?.("a");
      const href = a?.getAttribute("href");
      if (!a || !href || href.startsWith("#")) return;
      const r = a.getBoundingClientRect();
      // Unten am Rahmen: Einblendung über dem Link.
      const above = r.bottom + 90 > height;
      tip = { check: checkLink(href, a.textContent ?? "", { spam }), x: Math.max(0, r.left), y: above ? r.top - 6 : r.bottom + 6, above };
    });
    doc.addEventListener("mouseout", (e) => {
      const to = (e as MouseEvent).relatedTarget as Element | null;
      if (!to?.closest?.("a")) tip = null;
    });
    doc.addEventListener("scroll", () => (tip = null));
    // Tastendrücke im Rahmen erreichen das App-Fenster sonst nicht: Hat die Mail den Fokus
    // (z. B. nach einem Klick in den Text), gingen Strg+K, Strg+P, Strg+U und Esc verloren.
    // Deshalb Kürzel mit Strg/Cmd sowie Esc an den Rahmen weiterreichen, wo sie zum Fenster
    // aufsteigen. Verhindert die App die Standardaktion, gilt das auch im Rahmen.
    doc.addEventListener("keydown", (e) => {
      if (!forwardKey(e) || !frame) return;
      const copy = new KeyboardEvent("keydown", {
        key: e.key, code: e.code, ctrlKey: e.ctrlKey, metaKey: e.metaKey, altKey: e.altKey,
        shiftKey: e.shiftKey, repeat: e.repeat, bubbles: true, cancelable: true,
      });
      frame.dispatchEvent(copy);
      if (copy.defaultPrevented) e.preventDefault();
    });
    // Rechtsklick: Mailmenü der App (u. a. Quellcode). Mit markiertem Text oder auf einem Link
    // bleibt das normale Menü (Kopieren).
    doc.addEventListener("contextmenu", (e) => {
      if (!oncontext || doc.getSelection()?.toString() || (e.target as Element | null)?.closest?.("a")) return;
      e.preventDefault();
      const r = frame!.getBoundingClientRect();
      oncontext(r.left + e.clientX, r.top + e.clientY);
    });
  }

  // Dunkler Modus: Mail abdunkeln (Farben umkehren, Farbtöne erhalten), Bilder zurückdrehen,
  // damit Fotos und Logos echt aussehen. Abschaltbar mit „Mails immer mit weißem Hintergrund“.
  const media = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
  let sysDark = $state(media?.matches ?? false);
  $effect(() => {
    if (!media) return;
    const on = (e: MediaQueryListEvent) => (sysDark = e.matches);
    media.addEventListener("change", on);
    return () => media.removeEventListener("change", on);
  });
  const darkMail = $derived(!light && !settings.mailWhite && (settings.theme === "dark" || (settings.theme === "system" && sysDark)));

  const DARK_CSS = `html.bk-dark { filter: invert(1) hue-rotate(180deg) contrast(0.9); background: transparent; }
html.bk-dark img, html.bk-dark video, html.bk-dark picture, html.bk-dark svg image, html.bk-dark [style*="background-image"] { filter: invert(1) hue-rotate(180deg); }`;
  function applyDark(doc: Document) {
    if (!doc.getElementById("bk-dark")) {
      const st = doc.createElement("style");
      st.id = "bk-dark";
      st.textContent = DARK_CSS;
      doc.head?.appendChild(st);
    }
    doc.documentElement.classList.toggle("bk-dark", darkMail);
  }
  $effect(() => {
    void darkMail;
    const doc = frame?.contentDocument;
    if (doc && ready.has(doc)) applyDark(doc);
  });

  let measureNow: (() => void) | null = null;
  function applyZoom(doc: Document) {
    doc.documentElement.style.zoom = zoom === 100 ? "" : String(zoom / 100);
  }
  // Zoom geändert: im Dokument setzen und die Höhe neu messen.
  $effect(() => {
    void zoom;
    const doc = frame?.contentDocument;
    if (!doc || !ready.has(doc)) return;
    applyZoom(doc);
    measureNow?.();
  });

  // WebKitGTK (Linux) lädt srcdoc-Inhalte teils, bevor der load-Handler hängt.
  // Dann käme setup nie an: Linkprüfung und Höhenmessung fehlten. Deshalb nach dem
  // Einhängen nachsehen und notfalls kurz nachfassen.
  $effect(() => {
    if (!frame) return;
    const f = frame;
    let tries = 0;
    const poll = () => {
      setup();
      const doc = f.contentDocument;
      if ((!doc || !ready.has(doc)) && tries++ < 40) timer = setTimeout(poll, 50);
    };
    let timer = setTimeout(poll, 0);
    return () => clearTimeout(timer);
  });

  const LABEL = { ok: "Unauffällig", unclear: "Unklar", danger: "Vorsicht" } as const;
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="wrap" onmouseleave={() => (tip = null)}>
  <!-- WebKit (Linux/WebKitGTK) ruft ohne allow-scripts auch die Maus-Handler der Oberfläche im
       Rahmen nicht auf; dann gäbe es keine Linkprüfung. Skripte aus der Mail laufen trotzdem nicht:
       der Bereiniger entfernt sie, und die CSP im Dokument (default-src 'none') sowie die der App
       blockieren jedes Skript, auch eingeschleuste Inline-Handler und javascript:-Links. -->
  <iframe
    bind:this={frame}
    class="mail-html"
    title="Nachrichteninhalt"
    sandbox="allow-same-origin allow-scripts"
    referrerpolicy="no-referrer"
    srcdoc={html}
    style:height="{height}px"
    class:dark={darkMail}
    onload={setup}
  ></iframe>
  {#if tip}
    {@const c = tip.check}
    {#if !settings.linkCheck}
      <!-- Linkprüfung aus: nur das echte Ziel zeigen, ohne Bewertung. -->
      <div class="linktip plain" class:above={tip.above} style:left="{tip.x}px" style:top="{tip.y}px" role="tooltip">
        <div class="head"><Link2 size={16} /><strong>Ziel</strong></div>
        <div class="url">{c.url}</div>
      </div>
    {:else}
    <div class="linktip {c.level}" class:above={tip.above} style:left="{tip.x}px" style:top="{tip.y}px" role="tooltip">
      <div class="head">
        {#if c.level === "ok"}<ShieldCheck size={16} />{:else if c.level === "unclear"}<ShieldQuestion size={16} />{:else}<ShieldAlert size={16} />{/if}
        <strong>{LABEL[c.level]}</strong>
        {#if c.domain}<span class="dom">{c.domain}</span>{/if}
      </div>
      <div class="url">{c.url}</div>
      {#if c.level !== "ok"}
        <ul>{#each c.reasons as r (r)}<li>{r}</li>{/each}</ul>
      {/if}
    </div>
    {/if}
  {/if}
</div>

<style>
  .wrap { position: relative; margin-top: 16px; }
  .mail-html { display: block; width: 100%; border: 0; background: #fff; color-scheme: light; border-radius: 6px; }
  /* Bis das Abdunkeln greift, nicht weiß aufblitzen. */
  .mail-html.dark { background: transparent; }
  .linktip {
    position: absolute; z-index: 5; max-width: min(480px, 90%); padding: 8px 10px; border-radius: 8px; pointer-events: none;
    background: var(--pane); color: var(--text); font-size: 12px; box-shadow: 0 6px 20px rgb(0 0 0 / 0.18); border: 1px solid var(--border);
    border-left: 4px solid var(--lt);
  }
  .linktip.above { transform: translateY(-100%); }
  .linktip.ok { --lt: #107c41; }
  .linktip.unclear { --lt: #c19c00; }
  .linktip.danger { --lt: #c50f1f; }
  .linktip.plain { --lt: var(--muted); }
  .head { display: flex; align-items: center; gap: 6px; color: var(--lt); }
  .head strong { font-size: 12px; }
  .dom { margin-left: auto; color: var(--text); font-weight: 600; }
  .url { margin-top: 4px; word-break: break-all; color: var(--muted); font-family: ui-monospace, monospace; font-size: 11px; max-height: 4.5em; overflow: hidden; }
  ul { margin: 6px 0 0; padding-left: 16px; }
  li { margin: 1px 0; }
</style>
