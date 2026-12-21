<script lang="ts">
  // Zeigt eine bereits im Backend bereinigte HTML-Mail in einem iframe ohne
  // Skriptrechte. „allow-same-origin“ ist nötig, damit die App die Höhe messen
  // und Link-Klicks abfangen kann; ohne „allow-scripts“ kann der Inhalt selbst
  // nichts ausführen. Zusätzlich gilt die CSP aus dem Dokument.
  // Beim Überfahren eines Links zeigt eine Leiste unten links im Lesebereich das echte
  // Ziel und eine lokale Einschätzung (siehe linkcheck.ts), ähnlich der Statusleiste
  // eines Browsers. Lange Adressen werden hinten mit „…“ gekürzt.
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import ShieldQuestion from "@lucide/svelte/icons/shield-question-mark";
  import ShieldAlert from "@lucide/svelte/icons/shield-x";
  import Loader from "@lucide/svelte/icons/loader-circle";
  import { cached, checkable, verdict, THREAT_TEXT, type OnlineVerdict } from "./safebrowsing";
  import { checkLink, splitUrl, type LinkCheck } from "./linkcheck";
  import { forwardKey } from "./shortcuts";
  import { settings } from "./settings.svelte";
  import { setDark } from "./darkmail";

  let { html, onlink, oncontext, spam = false, suspicious = false, zoom = 100, light = false }: {
    html: string; onlink: (href: string, text: string) => void; spam?: boolean; suspicious?: boolean;
    /** Diese Mail auch im dunklen Modus hell zeigen (Sonne/Mond über der Mail). */
    light?: boolean;
    /** Rechtsklick in die Mail (ohne Textauswahl), Koordinaten im App-Fenster. */
    oncontext?: (x: number, y: number) => void;
    /** Vergrößerung des Mailtexts in Prozent. */
    zoom?: number;
  } = $props();

  let frame = $state<HTMLIFrameElement | null>(null);
  // Im dunklen Modus bleibt die Mail unsichtbar, bis sie umgefärbt ist: kein weißes Aufblitzen.
  // Dauert das länger als 250 ms (etwa wenn WebKitGTK das Laden spät meldet), erscheint sie trotzdem.
  let shown = $state(false);
  $effect(() => {
    void html;
    shown = false;
    const t = setTimeout(() => (shown = true), 250);
    return () => clearTimeout(t);
  });
  let height = $state(200);
  let wrap = $state<HTMLDivElement | null>(null);
  /** Linkleiste: Prüfergebnis und Lage (fest am unteren Rand des Lesebereichs). */
  let tip = $state<{
    check: LinkCheck; left: number; bottom: number; width: number;
    /** Online-Prüfung: null aus oder nicht prüfbar, "checking" läuft, sonst das Ergebnis. */
    href: string; online: OnlineVerdict | "checking" | null;
    /** Geklickt, während die Prüfung noch lief: öffnet gleich. */
    opening?: boolean;
  } | null>(null);
  const onlineOn = $derived(settings.linkCheck && settings.linkCheckOnline);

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
    shown = true;
    // Bilder laden nach: Höhe nachziehen.
    new ResizeObserver(measure).observe(doc.body);
    doc.addEventListener("click", (e) => {
      const a = (e.target as Element | null)?.closest?.("a");
      if (!a) return;
      e.preventDefault();
      const href = a.getAttribute("href");
      if (!href) return;
      if (tip && tip.href === href && tip.online === "checking") tip.opening = true;
      onlink(href, a.textContent ?? "");
    });
    doc.addEventListener("mouseover", (e) => {
      const a = (e.target as Element | null)?.closest?.("a");
      const href = a?.getAttribute("href");
      if (!a || !href || href.startsWith("#")) return;
      // Unten links im sichtbaren Lesebereich, unabhängig davon, wo der Link steht.
      const box = (wrap?.closest(".reader") ?? wrap)?.getBoundingClientRect();
      if (!box) return;
      const online = onlineOn && checkable(href) ? (cached(href) ?? "checking") : null;
      tip = {
        check: checkLink(href, a.textContent ?? "", { spam, suspicious }),
        left: box.left + 8, bottom: Math.max(8, window.innerHeight - box.bottom + 8), width: Math.max(160, box.width - 16),
        href, online,
      };
      // Schon beim Überfahren abfragen; der Klick danach nutzt das Ergebnis aus dem Zwischenspeicher.
      if (online === "checking") verdict(href).then((r) => { if (tip?.href === href) tip.online = r; });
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

  // Dunkler Modus: Text-, Hintergrund- und Rahmenfarben der Mail bekommen eine dunkle
  // Entsprechung, Bilder und Logos bleiben unverändert (siehe darkmail.ts).
  // Abschaltbar mit „Mails immer mit weißem Hintergrund“ oder je Mail per Sonne/Mond.
  const media = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
  let sysDark = $state(media?.matches ?? false);
  $effect(() => {
    if (!media) return;
    const on = (e: MediaQueryListEvent) => (sysDark = e.matches);
    media.addEventListener("change", on);
    return () => media.removeEventListener("change", on);
  });
  const darkMail = $derived(!light && !settings.mailWhite && (settings.theme === "dark" || (settings.theme === "system" && sysDark)));

  function applyDark(doc: Document) {
    setDark(doc, darkMail);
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
<div class="wrap" bind:this={wrap} onmouseleave={() => (tip = null)}>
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
    class:pending={darkMail && !shown}
    onload={setup}
  ></iframe>
  {#if tip}
    {@const c = tip.check}
    {@const u = splitUrl(c.url)}
    <!-- Ohne Linkprüfung nur das echte Ziel, ohne Bewertung. -->
    {@const o = tip.online}
    {@const threat = o && o !== "checking" && o.state === "threat" ? o : null}
    <!-- Meldet Google eine Bedrohung, gilt Rot, auch wenn die lokale Prüfung nichts fand.
         Während der Online-Prüfung bleibt der Rand neutral. -->
    {@const level = !settings.linkCheck ? "plain" : o === "checking" ? "checking" : threat ? "danger" : c.level}
    <div class="linkbar {level}" style:left="{tip.left}px" style:bottom="{tip.bottom}px" style:max-width="{tip.width}px" role="tooltip">
      <div class="line">
        {#if level === "checking"}
          <span class="lv"><span class="spin"><Loader size={14} /></span>{tip.opening ? "Wird geprüft, öffnet gleich …" : "Wird geprüft …"}</span>
        {:else if level !== "plain"}
          <span class="lv">
            {#if level === "ok"}<ShieldCheck size={14} />{:else if level === "unclear"}<ShieldQuestion size={14} />{:else}<ShieldAlert size={14} />{/if}
            {#if threat}Gemeldet{:else if level !== "ok"}{LABEL[c.level]}{/if}
          </span>
        {/if}
        <span class="url">{u.scheme}<b>{u.host}</b>{u.rest}</span>
        {#if o && o !== "checking" && !threat && level !== "plain"}
          <span class="src" class:off={o.state === "error"}>{o.state === "error" ? "nur lokal geprüft" : "Google: keine Meldung"}</span>
        {/if}
      </div>
      {#if threat}
        <div class="why">{threat.threats.map((t) => THREAT_TEXT[t]).join(" · ")} · Hinweis von Google</div>
      {:else if level === "unclear" || level === "danger"}
        <div class="why">{c.reasons.join(" · ")}</div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .wrap { position: relative; margin-top: 16px; }
  .mail-html { display: block; width: 100%; border: 0; background: #fff; color-scheme: light; border-radius: var(--r-lg); box-shadow: 0 0 0 1px var(--border); }
  /* Bis das Abdunkeln greift, nicht weiß aufblitzen. */
  .mail-html.dark { background: transparent; color-scheme: dark; box-shadow: none; }
  .mail-html.pending { visibility: hidden; }
  .linkbar {
    position: fixed; z-index: 20; box-sizing: border-box; overflow: hidden; pointer-events: none;
    display: flex; flex-direction: column; gap: 2px; padding: 4px 10px 5px 8px;
    background: var(--pane); color: var(--text); border: 1px solid var(--border); border-left: 3px solid var(--lv);
    border-radius: var(--r-md); box-shadow: var(--shadow-pop); font-size: var(--fs-sm);
    animation: bk-fade var(--dur-fast) ease-out;
  }
  .linkbar.ok { --lv: #107c41; }
  .linkbar.unclear { --lv: #9a7b00; }
  .linkbar.danger { --lv: #c50f1f; }
  .linkbar.plain, .linkbar.checking { --lv: var(--border); }
  .linkbar.checking .lv { color: var(--muted); font-weight: 500; }
  .spin { display: inline-flex; animation: bk-spin 0.9s linear infinite; }
  @keyframes bk-spin { to { transform: rotate(360deg); } }
  .src { flex: none; margin-left: 4px; color: var(--muted); font-size: var(--fs-xs); }
  .src.off { font-style: italic; }
  :global(:root[data-theme="dark"]) .linkbar.ok { --lv: #4cc38a; }
  :global(:root[data-theme="dark"]) .linkbar.unclear { --lv: #e0b400; }
  :global(:root[data-theme="dark"]) .linkbar.danger { --lv: #ff6b6b; }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme="light"])) .linkbar.ok { --lv: #4cc38a; }
    :global(:root:not([data-theme="light"])) .linkbar.unclear { --lv: #e0b400; }
    :global(:root:not([data-theme="light"])) .linkbar.danger { --lv: #ff6b6b; }
  }
  .line { display: flex; justify-content: flex-start; align-items: center; gap: 6px; min-width: 0; white-space: nowrap; }
  .lv { display: inline-flex; align-items: center; gap: 4px; flex: none; color: var(--lv); font-weight: 600; }
  .url { overflow: hidden; text-overflow: ellipsis; min-width: 0; color: var(--muted); font-family: ui-monospace, "Cascadia Mono", monospace; font-size: var(--fs-xs); }
  .url b { color: var(--text); font-weight: 600; }
  .why { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-left: 22px; }
</style>
