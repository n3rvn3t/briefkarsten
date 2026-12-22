<script lang="ts">
  import { clampOffset, resizeBox, settingsBox, type Edge } from "./dialogbox";
  import Rows2 from "@lucide/svelte/icons/rows-2";
  import Rows4 from "@lucide/svelte/icons/rows-4";
  import LayoutDashboard from "@lucide/svelte/icons/layout-dashboard";
  import Rows3 from "@lucide/svelte/icons/rows-3";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import PanelRight from "@lucide/svelte/icons/panel-right";
  import PanelBottom from "@lucide/svelte/icons/panel-bottom";
  import Square from "@lucide/svelte/icons/square";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import Globe from "@lucide/svelte/icons/globe";
  import CaseUpper from "@lucide/svelte/icons/case-upper";
  import X from "@lucide/svelte/icons/x";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Settings2 from "@lucide/svelte/icons/settings-2";
  import Palette from "@lucide/svelte/icons/palette";
  import PanelTop from "@lucide/svelte/icons/panel-top";
  import Users from "@lucide/svelte/icons/users";
  import Shield from "@lucide/svelte/icons/shield";
  import Cog from "@lucide/svelte/icons/settings";
  import ListFilter from "@lucide/svelte/icons/list-filter";
  import Tag from "@lucide/svelte/icons/tag";
  import CategoriesPane from "./CategoriesPane.svelte";
  import { checkForUpdate, update as updater, UPDATE_MODES } from "./update.svelte";
  import RulesPane from "./RulesPane.svelte";
  import MenuEditor from "./MenuEditor.svelte";
  import { MENUS, menuConf, menuIds } from "./menus";
  import {
    ACCENTS, DEFAULT_RIBBON, accentColor, accountTint, isHexColor, DEFAULT_RIBBON_TEXT, RIBBON_ITEMS, TEXT_SCALES, applyAppearance, save, settings, signsReplies, trustImages, UNDO_SEND,
    type ReadingPane, type RibbonId, type Style, type Theme,
  } from "./settings.svelte";
  import { autoRoot, rootCandidates } from "./folders";
  import { chooseDataDir, dataLocation, setDataDir, type DataLocation } from "./api";
  import { cacheInfo, clearCache, compactCache, type CacheInfo } from "./api";
  import { hardwareAcceleration, setHardwareAcceleration } from "./api";
  import { blockedSenders, setBlockedSenders } from "./api";
  import { formatBytes } from "./format";
  import { clearSafeBrowsingKey, openLink, safeBrowsingKeySet, testSafeBrowsingKey } from "./api";
  import { getMicrosoftApp, removeAccount, setDisplayName, reorderAccounts, setMicrosoftApp, setOfflineMonths, setNotifications, setBackground, testNotification } from "./api";
  import type { Account, Folder } from "./types";

  let {
    tab = $bindable("general"),
    accounts,
    folders,
    onclose,
    onremoved,
    onedit,
    onchanged,
    onadd,
  }: {
    tab?: "general" | "appearance" | "ribbon" | "privacy" | "accounts" | "rules" | "categories";
    accounts: Account[];
    folders: Record<string, Folder[]>;
    onclose: () => void;
    onremoved: () => void;
    /** Neues Konto anlegen (öffnet den Kontodialog). */
    onadd: () => void;
    /** Konto bearbeiten (öffnet den Kontodialog). */
    onedit: (a: Account) => void;
    /** Reihenfolge geändert. */
    onchanged: () => void;
  } = $props();

  async function moveAccount(i: number, dir: -1 | 1) {
    const ids = accounts.map((a) => a.id);
    [ids[i], ids[i + dir]] = [ids[i + dir], ids[i]];
    try {
      await reorderAccounts(ids);
      onchanged();
    } catch (e) {
      error = String(e);
    }
  }

  const themes: { id: Theme; label: string; icon: typeof Sun }[] = [
    { id: "system", label: "Wie System", icon: Monitor },
    { id: "light", label: "Hell", icon: Sun },
    { id: "dark", label: "Dunkel", icon: Moon },
  ];
  const styles: { id: Style; label: string; icon: typeof Sun }[] = [
    { id: "modern", label: "Modern", icon: LayoutDashboard },
    { id: "classic", label: "Klassisch", icon: Rows3 },
  ];
  const fonts: { id: "inter" | "system"; label: string }[] = [
    { id: "inter", label: "Inter" },
    { id: "system", label: "Systemschrift" },
  ];
  const densities: { id: "compact" | "normal" | "wide"; label: string; icon: typeof Sun }[] = [
    { id: "compact", label: "Kompakt", icon: Rows4 },
    { id: "normal", label: "Normal", icon: Rows3 },
    { id: "wide", label: "Weit", icon: Rows2 },
  ];
  const panes: { id: ReadingPane; label: string; icon: typeof Sun }[] = [
    { id: "right", label: "Rechts", icon: PanelRight },
    { id: "bottom", label: "Unten", icon: PanelBottom },
    { id: "off", label: "Aus", icon: Square },
  ];

  const OFFLINE = [
    { v: 1, label: "1 Monat" }, { v: 3, label: "3 Monate" }, { v: 6, label: "6 Monate" },
    { v: 12, label: "12 Monate" }, { v: 0, label: "Alles" },
  ];
  /** Anzeigename speichern; ist er gleich der Adresse, bleibt das Feld leer. */
  async function saveName(a: Account, name: string) {
    if (name.trim() === (a.display_name === a.email ? "" : a.display_name)) return;
    try {
      await setDisplayName(a.id, name);
      onchanged();
    } catch (e) {
      error = String(e);
    }
  }

  async function setOffline(a: Account, months: number) {
    try {
      await setOfflineMonths(a.id, months);
      onchanged();
    } catch (e) {
      error = String(e);
    }
  }

  function update() {
    applyAppearance();
    save();
  }

  function rootValue(id: string): string {
    const v = settings.rootFolder[id];
    return v === undefined ? "\u0000auto" : v;
  }
  function setRoot(id: string, v: string) {
    if (v === "\u0000auto") delete settings.rootFolder[id];
    else settings.rootFolder[id] = v;
    save();
  }

  let confirmRemove = $state<string | null>(null);

  // Lokaler Cache je Konto: Größe anzeigen, leeren, komprimieren.
  let caches = $state<Record<string, CacheInfo | null>>({});
  let cacheBusy = $state<string | null>(null);
  let confirmClear = $state<string | null>(null);
  let cacheMsg = $state<Record<string, string>>({});
  function loadCache(id: string) {
    cacheInfo(id).then((c) => (caches[id] = c)).catch(() => (caches[id] = null));
  }
  async function cacheAction(id: string, kind: "clear" | "compact") {
    cacheBusy = id;
    confirmClear = null;
    const before = caches[id]?.file_bytes ?? 0;
    try {
      const c = await (kind === "clear" ? clearCache(id) : compactCache(id));
      caches[id] = c;
      const saved = Math.max(0, before - c.file_bytes);
      cacheMsg[id] = kind === "clear"
        ? "Cache geleert. Die Mails werden jetzt neu vom Server geladen."
        : saved > 0 ? `Komprimiert, ${formatBytes(saved)} frei geworden.` : "Komprimiert, es war nichts zu gewinnen.";
    } catch (e) {
      cacheMsg[id] = `Fehler: ${e}`;
    } finally {
      cacheBusy = null;
    }
  }
  $effect(() => {
    if (openAcc && caches[openAcc] === undefined) loadCache(openAcc);
  });
  // Aufgeklapptes Konto in der Kontenliste.
  let openAcc = $state<string | null>(null);
  // Aufgeklapptes Menü im Reiter „Menüs“.
  let openMenu = $state<string | null>(null);
  const toggleMenu = (id: string) => (openMenu = openMenu === id ? null : id);

  const TABS = [
    { id: "general", label: "Allgemein", icon: Settings2 },
    { id: "appearance", label: "Darstellung", icon: Palette },
    { id: "ribbon", label: "Menüs", icon: PanelTop },
    { id: "accounts", label: "Konten", icon: Users },
    { id: "rules", label: "Regeln", icon: ListFilter },
    { id: "categories", label: "Tags", icon: Tag },
    { id: "privacy", label: "Datenschutz", icon: Shield },
  ] as const;
  let newTrusted = $state("");
  // Blockierte Absender (für alle Konten, im Backend gespeichert).
  let blocked = $state<string[]>([]);
  let newBlocked = $state("");
  void blockedSenders().then((l) => (blocked = l)).catch(() => {});
  async function saveBlocked(list: string[]) {
    blocked = await setBlockedSenders(list);
  }
  let testResult = $state<string | null>(null);
  /** Hardwarebeschleunigung; `null` = gibt es auf diesem System nicht. */
  let gpu = $state<boolean | null>(null);
  hardwareAcceleration().then((v) => (gpu = v)).catch(() => {});


  let error = $state<string | null>(null);
  async function remove(id: string) {
    try {
      await removeAccount(id);
      delete settings.rootFolder[id];
      save();
      confirmRemove = null;
      onremoved();
    } catch (e) {
      error = String(e);
    }
  }

  // Eigene Microsoft-App (nur Client-ID und Mandant, kein Geheimnis).
  // API-Schlüssel für Safe Browsing: wird nur geschrieben (Schlüsselbund), nie zurückgelesen.
  let sbKey = $state("");
  let keyTest = $state<"busy" | "ok" | string | null>(null);
  let keySaved = $state(false);
  safeBrowsingKeySet().then((v) => (keySaved = v)).catch(() => {});
  let msApp = $state({ client_id: "", tenant: "" });

  // Datenordner (nur portabel änderbar). Der Umzug passiert beim Neustart.
  let location = $state<DataLocation | null>(null);
  let newLocation = $state<string | null | undefined>(undefined);
  dataLocation().then((l) => (location = l)).catch(() => {});
  async function pickLocation() {
    error = null;
    const dir = await chooseDataDir().catch((e) => { error = String(e); return null; });
    if (dir) newLocation = dir;
  }
  async function moveLocation() {
    error = null;
    try {
      await setDataDir(newLocation ?? null);
    } catch (e) {
      error = String(e);
    }
  }
  let msSaved = $state(false);
  getMicrosoftApp().then((a) => (msApp = a)).catch(() => {});
  async function saveMsApp() {
    error = null;
    msSaved = false;
    try {
      await setMicrosoftApp({ client_id: msApp.client_id.trim(), tenant: msApp.tenant.trim() });
      msSaved = true;
    } catch (e) {
      error = String(e);
    }
  }

  // Fenster verschieben (an der Kopfzeile ziehen) und in der Größe ändern (jeder Rand, jede Ecke).
  // Lage und Größe bleiben bis zum Neustart erhalten (siehe dialogbox.ts).
  let box = $state<HTMLDivElement>();
  let pos = $state(settingsBox.pos);
  let size = $state(settingsBox.size);
  function clampPos(p: { x: number; y: number }) {
    if (!box) return p;
    const r = box.getBoundingClientRect();
    return clampOffset(p, { w: r.width, h: r.height }, { w: innerWidth, h: innerHeight });
  }
  function startDrag(e: PointerEvent) {
    if (e.button !== 0 || (e.target as Element).closest("button")) return;
    e.preventDefault();
    const sx = e.clientX - pos.x, sy = e.clientY - pos.y;
    const move = (m: PointerEvent) => { pos = clampPos({ x: m.clientX - sx, y: m.clientY - sy }); };
    const up = () => { removeEventListener("pointermove", move); removeEventListener("pointerup", up); settingsBox.pos = pos; };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
  }
  // Größe ändern an jedem Rand und jeder Ecke wie bei einem normalen Fenster: Nur die gezogene
  // Seite bewegt sich (siehe resizeBox).
  const HANDLES: { edge: Edge; cls: string }[] = [
    { edge: { x: 0, y: -1 }, cls: "n" }, { edge: { x: 0, y: 1 }, cls: "s" }, { edge: { x: -1, y: 0 }, cls: "w" }, { edge: { x: 1, y: 0 }, cls: "e" },
    { edge: { x: -1, y: -1 }, cls: "nw" }, { edge: { x: 1, y: -1 }, cls: "ne" }, { edge: { x: -1, y: 1 }, cls: "sw" }, { edge: { x: 1, y: 1 }, cls: "se" },
  ];
  function startResize(e: PointerEvent, edge: Edge) {
    if (e.button !== 0 || !box) return;
    e.preventDefault();
    e.stopPropagation();
    const r = box.getBoundingClientRect();
    const start = { pos, size: { w: r.width, h: r.height } };
    const sx = e.clientX, sy = e.clientY;
    const move = (m: PointerEvent) => {
      const next = resizeBox(start, edge, m.clientX - sx, m.clientY - sy, { w: 560, h: 360 },
        { w: Math.floor(innerWidth * 0.98), h: Math.floor(innerHeight * 0.96) });
      size = next.size;
      pos = next.pos;
    };
    const up = () => {
      removeEventListener("pointermove", move);
      removeEventListener("pointerup", up);
      settingsBox.size = size;
      settingsBox.pos = pos = clampPos(pos);
    };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
  }
</script>

<svelte:window onresize={() => (pos = clampPos(pos))} onkeydown={(e) => e.key === "Escape" && onclose()} />

<!-- Ein Klick daneben schließt das Fenster nicht mehr; nur das X oder Esc. -->
<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title" bind:this={box}
    style:transform="translate({pos.x}px, {pos.y}px)" style:width={size ? `${size.w}px` : null} style:height={size ? `${size.h}px` : null}>
    {#each HANDLES as h (h.cls)}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="rs {h.cls}" onpointerdown={(e) => startResize(e, h.edge)}></div>
    {/each}
    <nav class="side">
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <h2 id="settings-title" class="grab" onpointerdown={startDrag}>Einstellungen</h2>
      <div role="tablist" aria-orientation="vertical">
        {#each TABS as t (t.id)}
          <button role="tab" aria-selected={tab === t.id} onclick={() => (tab = t.id)}><t.icon size={16} /> {t.label}</button>
        {/each}
      </div>
    </nav>
    <div class="pane">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <header class="grab" onpointerdown={startDrag}>
        <h3 class="title">{TABS.find((t) => t.id === tab)?.label}</h3>
        <button class="icon" onclick={onclose} aria-label="Schließen"><X size={18} /></button>
      </header>
      <div class="content">
    {#if tab === "general"}
      <section>
        <h4>Lesebereich</h4>
        <div class="seg-lg" role="group" aria-label="Lesebereich">
          {#each panes as p (p.id)}
            <button aria-pressed={settings.readingPane === p.id} onclick={() => { settings.readingPane = p.id; save(); }}>
              <p.icon size={16} strokeWidth={1.75} />{p.label}
            </button>
          {/each}
        </div>
        <p class="hint">Bei „Aus“ öffnet ein Klick die Mail in der Vollansicht. Mit einem Doppelklick wird sie immer in der Vollansicht geöffnet.</p>
      </section>
      <section>
        <label class="toggle"><span><strong>Unterhaltungen</strong>
          <small>Mails mit gleichem Betreff im selben Ordner werden zu einer aufklappbaren Zeile zusammengefasst. Vorsätze wie „AW:“ oder „WG:“ zählen dabei nicht mit. Gilt nur bei Sortierung nach Datum.</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.conversations} onchange={save} /></label>
      </section>
      <section>
        <h4>Senden rückgängig</h4>
        <div class="seg-lg" role="group" aria-label="Senden rückgängig">
          {#each UNDO_SEND as sec (sec)}
            <button aria-pressed={settings.undoSend === sec} onclick={() => { settings.undoSend = sec; save(); }}>{sec ? `${sec} Sekunden` : "Aus"}</button>
          {/each}
        </div>
        <p class="hint">So lange bleibt eine Mail nach „Senden“ im Postausgang. In dieser Zeit holt „Rückgängig“ sie zurück in den Editor.</p>
      </section>
      <section>
        <label class="toggle"><span><strong>Desktop-Benachrichtigungen</strong>
          <small>Bei neuen Mails, solange Briefkarsten im Hintergrund ist. Die Meldung zeigt Absender und Betreff, bei einer einzelnen Mail auch das Absenderbild (Logo oder Initialen, wie unter „Darstellung“ bei „Avatare“ eingestellt).</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.notifications}
            onchange={() => { save(); setNotifications(settings.notifications, settings.avatars !== "initials").catch(() => {}); }} /></label>
        <button class="link" onclick={() => testNotification().then(() => (testResult = "Gesendet. Wird nichts angezeigt, sind Benachrichtigungen für Briefkarsten in den Systemeinstellungen vermutlich deaktiviert.")).catch((e) => (testResult = `Fehler: ${e}`))}>
          Probe-Benachrichtigung senden</button>
        {#if testResult}<p class="hint">{testResult}</p>{/if}
      </section>
      <section>
        <label class="toggle"><span><strong>Im Hintergrund weiterlaufen</strong>
          <small>Briefkarsten bleibt als Symbol im Infobereich der Taskleiste. Nach dem Schließen ruft es neue Mails weiter ab, meldet sie und zeigt am Symbol einen roten Punkt. Das Fenster gibt dabei seinen Arbeitsspeicher frei und ist nach einem Klick auf das Symbol in etwa einer Sekunde wieder da. Ganz beenden lässt sich Briefkarsten über „Beenden“ im Menü des Symbols.</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.background}
            onchange={() => { save(); setBackground(settings.background).catch(() => {}); }} /></label>
      </section>
      <section>
        <h4>Updates</h4>
        <p class="version">Installierte Version: <strong>{__APP_VERSION__}</strong></p>
        <div class="seg-lg" role="group" aria-label="Updates">
          {#each UPDATE_MODES as m (m.id)}
            <button aria-pressed={settings.updates === m.id} onclick={() => { settings.updates = m.id; save(); }}>{m.label}</button>
          {/each}
        </div>
        <p class="hint">{settings.updates === "off" ? "Briefkarsten sucht nicht nach neuen Versionen."
          : settings.updates === "notify" ? "Briefkarsten sucht beim Start und alle 12 Stunden auf GitHub nach einer neuen Version und zeigt einen Hinweis, wenn es eine gibt."
          : "Neue Versionen werden im Hintergrund geladen und auf ihre Signatur geprüft. Danach fragt Briefkarsten, ob es zum Installieren neu starten soll."}
          Automatisch installieren lassen sich nur das Windows-Setup und das AppImage. Bei der portablen Version sowie beim .deb- und Arch-Paket erscheint nur ein Hinweis.</p>
        <button class="link" disabled={updater.checking} onclick={() => checkForUpdate(true)}>
          {updater.checking ? "Suche läuft …" : "Jetzt nach Updates suchen"}</button>
        {#if updater.lastResult}<p class="hint">{updater.lastResult}</p>{/if}
      </section>
    {:else if tab === "appearance"}
      <section class="grid">
        <span class="rowlbl">Modus</span>
        <div class="seg-lg" role="group" aria-label="Modus">
          {#each themes as t (t.id)}
            <button aria-pressed={settings.theme === t.id} onclick={() => { settings.theme = t.id; update(); }}><t.icon size={16} strokeWidth={1.75} />{t.label}</button>
          {/each}
        </div>
        <span class="rowlbl">Mails</span>
        <div>
          <label class="check"><input type="checkbox" bind:checked={settings.mailWhite} onchange={save} /> Mails immer mit weißem Hintergrund darstellen</label>
          <p class="hint">Ist die Option aus, erscheinen HTML-Mails im dunklen Modus dunkel mit heller Schrift. Bilder bleiben dabei unverändert.</p>
        </div>
        <span class="rowlbl">Stil</span>
        <div class="seg-lg" role="group" aria-label="Stil">
          {#each styles as t (t.id)}
            <button aria-pressed={settings.style === t.id} onclick={() => { settings.style = t.id; update(); }}><t.icon size={16} strokeWidth={1.75} />{t.label}</button>
          {/each}
        </div>
        <span class="rowlbl">Schrift</span>
        <div class="seg-lg" role="group" aria-label="Schrift">
          {#each fonts as f (f.id)}
            <button aria-pressed={settings.font === f.id} onclick={() => { settings.font = f.id; update(); }}><span class="font-sample" data-font={f.id}>Ag</span>{f.label}</button>
          {/each}
        </div>
        <span class="rowlbl">Layoutgröße</span>
        <div>
          <div class="seg-lg" role="group" aria-label="Layoutgröße">
            {#each densities as d (d.id)}
              <button aria-pressed={(settings.density ?? "normal") === d.id} onclick={() => { settings.density = d.id; update(); }}><d.icon size={16} strokeWidth={1.75} />{d.label}</button>
            {/each}
          </div>
          <p class="hint">„Kompakt“ blendet die Vorschauzeile in der Mailliste aus.</p>
        </div>
        <span class="rowlbl">Textgröße</span>
        <div>
          <select class="textscale" aria-label="Textgröße" value={settings.textScale} onchange={(e) => { settings.textScale = Number(e.currentTarget.value); update(); }}>
            {#each TEXT_SCALES as p (p)}<option value={p}>{p} %{p === 100 ? " (Standard)" : ""}</option>{/each}
          </select>
          <p class="hint">Vergrößert oder verkleinert die gesamte Oberfläche. Den Text einer einzelnen Mail vergrößerst du über die Lupe unten rechts im Lesebereich.</p>
        </div>
      </section>
      <section>
        <h4>Akzentfarbe</h4>
        <div class="swatches">
          {#each ACCENTS as a (a.id)}
            <button class="swatch" style:--c={a.color} aria-pressed={settings.accent === a.id} title={a.name} aria-label={a.name}
              onclick={() => { settings.accent = a.id; update(); }}>
              {#if settings.accent === a.id}<Check size={14} strokeWidth={2.5} />{/if}
            </button>
          {/each}
          <label class="swatch custom" style:--c={isHexColor(settings.accent) ? settings.accent : null} class:on={isHexColor(settings.accent)}
            title="Eigene Farbe wählen">
            <input type="color" aria-label="Eigene Akzentfarbe" value={isHexColor(settings.accent) ? settings.accent : accentColor(settings, null)}
              oninput={(e) => { settings.accent = e.currentTarget.value as `#${string}`; update(); }} />
            {#if isHexColor(settings.accent)}<Check size={14} strokeWidth={2.5} />{:else}<Plus size={14} strokeWidth={2.5} />{/if}
          </label>
        </div>
        <label class="toggle"><span>Akzentfarbe wechselt mit dem angezeigten Konto
          <small>Die Farbe je Konto legst du unter „Konten“ fest.</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.accountAccent} onchange={update} /></label>
      </section>
      <section>
        <h4>Avatare</h4>
        <div class="seg-lg" role="group" aria-label="Avatare">
          <button aria-pressed={settings.avatars !== "initials"} onclick={() => { settings.avatars = "logos"; save(); setNotifications(settings.notifications, true).catch(() => {}); }}><Globe size={16} strokeWidth={1.75} />Logos der Absender</button>
          <button aria-pressed={settings.avatars === "initials"} onclick={() => { settings.avatars = "initials"; save(); setNotifications(settings.notifications, false).catch(() => {}); }}><CaseUpper size={16} strokeWidth={1.75} />Initialen</button>
        </div>
        <p class="hint">Logos sind die Website-Symbole (Favicons) der Absender-Domain. Dafür ruft Briefkarsten die Website der Domain ab, bei Freemail-Anbietern wie Gmail oder GMX nicht. „Initialen“ lädt nichts aus dem Internet.</p>
        <label class="toggle"><span>Avatare in den Empfänger-Vorschlägen
          <small>Beim Schreiben zeigen die Vorschläge aus Verlauf und Kontakten das Logo oder die Initialen.</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.recipientAvatars} onchange={save} /></label>
      </section>
      <section>
        <h4>Animationen</h4>
        <label class="toggle"><span>Beim Öffnen und Schreiben von Mails</span>
          <input type="checkbox" class="switch" bind:checked={settings.animMail} onchange={update} /></label>
        <label class="toggle"><span>Beim Ordnerwechsel</span>
          <input type="checkbox" class="switch" bind:checked={settings.animFolders} onchange={update} /></label>
        <p class="hint">Ist im Betriebssystem „Bewegung reduzieren“ aktiviert, bleiben Animationen immer ausgeschaltet.</p>
      </section>
      {#if gpu !== null}
      <section>
        <label class="toggle"><span><strong>Hardwarebeschleunigung</strong>
          <small>Die Grafikkarte zeichnet die Oberfläche (Standard). Ohne sie braucht Briefkarsten weniger Arbeitsspeicher, reagiert aber träger und zeigt keine Animationen. Die Änderung gilt nach einem Neustart.</small></span>
          <input type="checkbox" class="switch" checked={gpu}
            onchange={(e) => { const on = e.currentTarget.checked; gpu = on; setHardwareAcceleration(on).catch(() => {}); }} /></label>
      </section>
      {/if}
    {:else if tab === "ribbon"}
      <p class="hint top">Lege für jedes Menü fest, welche Einträge in welcher Reihenfolge erscheinen und ob sie zusätzlich zum Symbol beschriftet sind.</p>
      <MenuEditor title="Obere Menüleiste" hint="Die Schaltflächen in der oberen Menüleiste." all={RIBBON_ITEMS} items={settings.ribbon} text={settings.ribbonText}
        open={openMenu === "ribbon"} ontoggle={() => toggleMenu("ribbon")}
        onchange={(items, text) => { settings.ribbon = items as RibbonId[]; settings.ribbonText = text as RibbonId[]; save(); }}
        ondefault={() => { settings.ribbon = [...DEFAULT_RIBBON]; settings.ribbonText = [...DEFAULT_RIBBON_TEXT]; save(); }} />
      {#each MENUS as m (m.id)}
        {@const conf = menuConf(settings.menus, m.id)}
        <MenuEditor title={m.title} hint={m.hint} all={m.items} items={conf.items} text={m.defaultText ? conf.text : null}
          open={openMenu === m.id} ontoggle={() => toggleMenu(m.id)}
          onchange={(items, text) => { settings.menus = { ...settings.menus, [m.id]: { items, text, seen: menuIds(m.id) } }; save(); }}
          ondefault={() => { const { [m.id]: _, ...rest } = settings.menus; settings.menus = rest; save(); }} />
      {/each}
    {:else if tab === "rules"}
      <RulesPane {accounts} {folders} />
    {:else if tab === "categories"}
      <CategoriesPane />
    {:else if tab === "privacy"}
      <section>
        <h4>Externe Bilder</h4>
        <p class="hint top">Bilder aus dem Internet werden nur geladen, wenn du es erlaubst. Andernfalls können Absender erkennen, wann und wo du ihre Mail geöffnet hast.
          Für diese Absender und Domains werden sie immer geladen:</p>
        {#if settings.trustedImages.length}
          <ul class="items">
            {#each settings.trustedImages as t (t)}
              <li><span class="check">{t}</span>
                <button class="icon" onclick={() => { settings.trustedImages = settings.trustedImages.filter((x) => x !== t); save(); }}
                  aria-label="{t} entfernen" title="Entfernen"><X size={16} /></button></li>
            {/each}
          </ul>
        {:else}
          <p class="hint">Noch keine Einträge. Bei einer Mail mit blockierten Bildern kannst du „Immer für …“ wählen.</p>
        {/if}
        <form class="addform" onsubmit={(e) => { e.preventDefault(); trustImages(newTrusted); newTrusted = ""; }}>
          <input placeholder="name@firma.de oder @firma.de" aria-label="Absender oder Domain" bind:value={newTrusted} />
          <button type="submit" disabled={!/^[^\s@]*@[^\s@]+\.[^\s@]+$/.test(newTrusted.trim())}>Hinzufügen</button>
        </form>
      </section>
      <section>
        <label class="toggle"><span><strong>Links prüfen</strong>
          <small>Beim Zeigen auf einen Link zeigt Briefkarsten das echte Ziel mit einer Bewertung in Grün, Gelb oder Rot und fragt bei auffälligen Links vor dem Öffnen nach. Diese Prüfung läuft lokal, ohne Online-Abfrage. Ist die Option aus, wird nur das Ziel angezeigt.</small></span>
          <input type="checkbox" class="switch" bind:checked={settings.linkCheck} onchange={save} /></label>
        {#if settings.linkCheck}
          <!-- Online-Prüfung über Google Safe Browsing, standardmäßig aus (siehe safebrowsing.ts). -->
          <div class="sub">
            <label class="toggle"><span><strong>Zusätzlich online prüfen (Google Safe Browsing)</strong>
              <small>Beim Zeigen auf einen Link und vor dem Öffnen fragt Briefkarsten bei Google nach, ob die Adresse als Phishing oder Schadsoftware gemeldet ist.
                Dabei geht nur der Anfang einer Prüfsumme (Hash-Präfix) an Google, nie die Adresse selbst. Kein Schutz ist lückenlos, und Google garantiert nicht, dass die Daten vollständig und fehlerfrei sind.</small></span>
              <input type="checkbox" class="switch" bind:checked={settings.linkCheckOnline} onchange={save} /></label>
            {#if settings.linkCheckOnline}
              {#if keySaved && keyTest !== "ok"}
                <p class="hint good"><Check size={14} /> Ein Schlüssel ist gespeichert.
                  <button class="inline" onclick={() => clearSafeBrowsingKey().then(() => { keySaved = false; keyTest = null; }).catch((err) => (keyTest = String(err)))}>Entfernen</button></p>
              {/if}
              <form class="addform" onsubmit={(e) => { e.preventDefault(); keyTest = "busy"; testSafeBrowsingKey(sbKey.trim()).then(() => { keyTest = "ok"; keySaved = true; sbKey = ""; }).catch((err) => (keyTest = String(err))); }}>
                <input type="password" placeholder={keySaved ? "Neuen Schlüssel eingeben" : "API-Schlüssel (AIza…)"} aria-label="API-Schlüssel für Google Safe Browsing" bind:value={sbKey} oninput={() => (keyTest = null)} />
                <button type="submit" disabled={!sbKey.trim() || keyTest === "busy"}>{keyTest === "busy" ? "Wird geprüft …" : "Speichern und testen"}</button>
              </form>
              {#if keyTest === "ok"}<p class="hint good"><Check size={14} /> Schlüssel funktioniert und ist gespeichert.</p>
              {:else if keyTest && keyTest !== "busy"}<p class="hint bad">{keyTest}</p>{/if}
              <p class="hint">Den Schlüssel gibt es kostenlos in der Google Cloud Console (Projekt anlegen, „Safe Browsing API“ aktivieren, Schlüssel erstellen).
                Er liegt wie deine Passwörter im Schlüsselbund, bei der portablen Version im Tresor. Ohne Schlüssel oder ohne Verbindung gilt nur die lokale Prüfung.</p>
              <button class="link" onclick={() => openLink("https://developers.google.com/safe-browsing/v4/get-started").catch(() => {})}>Anleitung für den Schlüssel öffnen</button>
            {/if}
          </div>
        {/if}
      </section>
      <section>
        <h4>Phishing-Hinweise</h4>
        <p class="hint top">Briefkarsten warnt, wenn der Name eines Absenders nicht zu seiner Adresse passt (etwa „DHL“ von einer fremden Domain)
          oder wenn dein Mailserver die Absenderprüfung (SPF, DKIM, DMARC) als fehlgeschlagen meldet. Bei diesen Absendern erscheint kein Hinweis mehr:</p>
        {#if settings.phishTrusted.length}
          <ul class="items">
            {#each settings.phishTrusted as t (t)}
              <li><span class="check">{t}</span>
                <button class="icon" onclick={() => { settings.phishTrusted = settings.phishTrusted.filter((x) => x !== t); save(); }}
                  aria-label="{t} entfernen" title="Entfernen"><X size={16} /></button></li>
            {/each}
          </ul>
        {:else}
          <p class="hint">Noch keine Einträge. Im Hinweis bei einer Mail kannst du „Absender vertrauen“ wählen.</p>
        {/if}
      </section>
      <section>
        <h4>Blockierte Absender</h4>
        <p class="hint top">Neue Mails von diesen Adressen oder Domains wandern in allen Konten als gelesen in den Junk-Ordner, ohne Benachrichtigung:</p>
        {#if blocked.length}
          <ul class="items">
            {#each blocked as b (b)}
              <li><span class="check">{b}</span>
                <button class="icon" onclick={() => saveBlocked(blocked.filter((x) => x !== b))}
                  aria-label="{b} entfernen" title="Nicht mehr blockieren"><X size={16} /></button></li>
            {/each}
          </ul>
        {:else}
          <p class="hint">Noch keine Einträge. Per Rechtsklick auf eine Mail kannst du „Absender blockieren“ wählen.</p>
        {/if}
        <form class="addform" onsubmit={(e) => { e.preventDefault(); void saveBlocked([...blocked, newBlocked]); newBlocked = ""; }}>
          <input placeholder="name@firma.de oder @firma.de" aria-label="Blockierte Adresse oder Domain" bind:value={newBlocked} />
          <button type="submit" disabled={!/^[^\s@]*@[^\s@]+\.[^\s@]+$/.test(newBlocked.trim())}>Hinzufügen</button>
        </form>
      </section>
      <section>
        <h4>Datenordner</h4>
        <p class="hint top">Konten, Einstellungen und der verschlüsselte Mail-Cache liegen hier.
          {#if location?.movable}Standard ist der Ordner <code>data</code> neben der EXE.{/if}</p>
        {#if location}
          <p class="path"><code>{location.path}</code></p>
          {#if location.error}<p class="error">Umzug fehlgeschlagen: {location.error}</p>{/if}
          {#if location.movable}
            {#if newLocation === undefined}
              <div class="row-btns">
                <button onclick={pickLocation}>Ordner wählen …</button>
                {#if location.custom}<button class="link" onclick={() => (newLocation = null)}>Zurück zum Standard</button>{/if}
              </div>
            {:else}
              <p class="hint">Neu: <code>{newLocation ?? "data neben der EXE"}</code>. Briefkarsten startet neu und kopiert die Daten dorthin.
                Der alte Ordner bleibt erhalten, du kannst ihn danach selbst löschen.</p>
              <div class="row-btns">
                <button class="primary" onclick={moveLocation}>Umziehen und neu starten</button>
                <button onclick={() => (newLocation = undefined)}>Abbrechen</button>
              </div>
            {/if}
          {:else}
            <p class="hint">Bei der installierten Version liegt der Ordner fest im Benutzerprofil.</p>
          {/if}
        {/if}
      </section>
    {:else}
      <ul class="accounts">
      {#each accounts as a, i (a.id)}
        {@const list = folders[a.id] ?? []}
        {@const auto = autoRoot(list)}
        {@const isOpen = openAcc === a.id}
        <li class="acc" class:open={isOpen}>
          <div class="acc-head">
            <span class="dot" style:--c={accountTint(a.id, i)}></span>
            <button class="acc-name" onclick={() => (openAcc = isOpen ? null : a.id)} aria-expanded={isOpen}>
              <strong>{a.display_name}</strong><span class="muted">{a.email}</span>
            </button>
            <button class="icon" disabled={i === 0} onclick={() => moveAccount(i, -1)} aria-label="{a.display_name} nach oben" title="Nach oben"><ChevronUp size={16} /></button>
            <button class="icon" disabled={i === accounts.length - 1} onclick={() => moveAccount(i, 1)} aria-label="{a.display_name} nach unten" title="Nach unten"><ChevronDown size={16} /></button>
            <button class="icon gear" class:on={isOpen} onclick={() => (openAcc = isOpen ? null : a.id)} aria-expanded={isOpen}
              aria-label="{a.display_name} bearbeiten" title="Einstellungen des Kontos"><Cog size={16} /></button>
          </div>
          {#if isOpen}
            <div class="acc-body">
              <label class="name">Anzeigename
                <input value={a.display_name === a.email ? "" : a.display_name} placeholder="z. B. Vorname Nachname"
                  onchange={(e) => saveName(a, e.currentTarget.value)} />
              </label>
              <p class="hint">So sehen Empfänger dich als Absender, z. B. „Vorname Nachname &lt;{a.email}&gt;“. Bleibt das Feld leer, steht dort nur die Mailadresse.</p>
              <div class="acc-color">
                <span>Farbe</span>
                <div class="swatches small" role="radiogroup" aria-label="Farbe für {a.display_name}">
                  <button class="swatch none" role="radio" aria-checked={!settings.accountColors[a.id]} title="Keine" aria-label="Keine Farbe"
                    onclick={() => { delete settings.accountColors[a.id]; update(); }}>
                    {#if !settings.accountColors[a.id]}<Check size={12} strokeWidth={2.5} />{/if}
                  </button>
                  {#each ACCENTS as c (c.id)}
                    <button class="swatch" role="radio" style:--c={c.color} aria-checked={settings.accountColors[a.id] === c.id} title={c.name} aria-label={c.name}
                      onclick={() => { settings.accountColors[a.id] = c.id; update(); }}>
                      {#if settings.accountColors[a.id] === c.id}<Check size={12} strokeWidth={2.5} />{/if}
                    </button>
                  {/each}
                  <label class="swatch custom" style:--c={isHexColor(settings.accountColors[a.id]) ? settings.accountColors[a.id] : null}
                    class:on={isHexColor(settings.accountColors[a.id])} title="Eigene Farbe wählen">
                    <input type="color" aria-label="Eigene Farbe für {a.email}" value={isHexColor(settings.accountColors[a.id]) ? settings.accountColors[a.id] : accountTint(a.id, i)}
                      oninput={(e) => { settings.accountColors[a.id] = e.currentTarget.value as `#${string}`; update(); }} />
                    {#if isHexColor(settings.accountColors[a.id])}<Check size={12} strokeWidth={2.5} />{:else}<Plus size={12} strokeWidth={2.5} />{/if}
                  </label>
                </div>
              </div>
              <div class="two">
                <label>Stammordner
                  <select value={rootValue(a.id)} onchange={(e) => setRoot(a.id, e.currentTarget.value)}>
                    <option value={"\u0000auto"}>Automatisch{auto ? ` (${auto})` : " (keiner)"}</option>
                    <option value="">Keiner</option>
                    {#each rootCandidates(list) as c (c)}<option value={c}>{c}</option>{/each}
                  </select>
                </label>
                {#if a.incoming.protocol === "imap"}
                  <label>Offline speichern
                    <select value={a.offline_months ?? 0} onchange={(e) => setOffline(a, Number(e.currentTarget.value))}>
                      {#each OFFLINE as o (o.v)}<option value={o.v}>{o.label}</option>{/each}
                    </select>
                  </label>
                {/if}
              </div>
              <p class="hint">Unterordner des Stammordners erscheinen direkt oben in der Ordnerliste. Offline gespeicherte Mails liegen verschlüsselt auf diesem Gerät. Ältere Mails lassen sich bei Bedarf nachladen.</p>
              <div class="cache" aria-label="Lokaler Cache">
                <div class="cache-head">
                  <span>Lokaler Cache</span>
                  {#if caches[a.id]}
                    {@const c = caches[a.id]!}
                    <strong>{formatBytes(c.file_bytes)}</strong>
                  {:else if caches[a.id] === null}
                    <span class="muted">nicht lesbar</span>
                  {:else}
                    <span class="muted">wird ermittelt …</span>
                  {/if}
                </div>
                {#if caches[a.id]}
                  {@const c = caches[a.id]!}
                  <p class="hint">{c.messages.toLocaleString("de-DE")} Mails, davon {c.bodies.toLocaleString("de-DE")} mit Text und Anhängen offline ({formatBytes(c.body_bytes)}).
                    {#if c.free_bytes > 0}Komprimieren gibt etwa {formatBytes(c.free_bytes)} frei.{/if}</p>
                {/if}
                {#if confirmClear === a.id}
                  <div class="confirm">
                    <span>Alle lokal gespeicherten Mails dieses Kontos löschen? Auf dem Server bleibt alles erhalten, und der Abgleich lädt sie neu. Postausgang und Regeln bleiben.</span>
                    <button class="danger" onclick={() => cacheAction(a.id, "clear")}>Cache leeren</button>
                    <button onclick={() => (confirmClear = null)}>Abbrechen</button>
                  </div>
                {:else}
                  <div class="cache-actions">
                    <button onclick={() => cacheAction(a.id, "compact")} disabled={cacheBusy !== null || !caches[a.id]}
                      title="Freien Platz in der Cache-Datei an das System zurückgeben">{cacheBusy === a.id ? "Bitte warten …" : "Komprimieren"}</button>
                    <button onclick={() => (confirmClear = a.id)} disabled={cacheBusy !== null}>Cache leeren …</button>
                    {#if cacheMsg[a.id]}<span class="muted" role="status">{cacheMsg[a.id]}</span>{/if}
                  </div>
                {/if}
              </div>
              <label class="sig">Signatur
                <textarea rows="3" placeholder="Viele Grüße&#10;{a.display_name}" value={settings.signatures[a.id] ?? ""}
                  oninput={(e) => { settings.signatures[a.id] = e.currentTarget.value; save(); }}></textarea>
              </label>
              <label class="toggle"><span>Signatur auch beim Antworten und Weiterleiten</span>
                <input type="checkbox" class="switch" checked={signsReplies(settings, a.id)}
                  onchange={(e) => { settings.replySignature[a.id] = e.currentTarget.checked; save(); }} /></label>
              {#if confirmRemove === a.id}
                <div class="confirm">
                  <span>Konto, Zugangsdaten und lokal gespeicherte Mails entfernen? Auf dem Server bleibt alles erhalten.</span>
                  <button class="danger" onclick={() => remove(a.id)}>Entfernen</button>
                  <button onclick={() => (confirmRemove = null)}>Abbrechen</button>
                </div>
              {:else}
                <div class="acc-actions">
                  <button class="link" onclick={() => onedit(a)}>Server und Anmeldung …</button>
                  <button class="link-danger" onclick={() => (confirmRemove = a.id)}>Konto entfernen …</button>
                </div>
              {/if}
            </div>
          {/if}
        </li>
      {:else}
        <li class="hint">Noch kein Konto eingerichtet.</li>
      {/each}
      </ul>
      <button class="add" onclick={onadd}><Plus size={16} /> Konto hinzufügen …</button>
      <details class="msapp">
        <summary>Eigene Microsoft-App (Outlook.com, Hotmail, Live)</summary>
        <p class="hint top">Für die Anmeldung mit Microsoft braucht Briefkarsten die Client-ID einer registrierten App.
          Sie ist nicht geheim und wird nur in diesem Datenordner gespeichert. Anleitung: README, Abschnitt „Microsoft-App registrieren“.</p>
        <label>Anwendungs-ID (Client-ID)
          <input bind:value={msApp.client_id} placeholder="00000000-0000-0000-0000-000000000000" spellcheck="false" oninput={() => (msSaved = false)} /></label>
        <label>Mandant (optional)
          <input bind:value={msApp.tenant} placeholder="common" spellcheck="false" oninput={() => (msSaved = false)} /></label>
        <div class="msrow">
          <button class="save" onclick={saveMsApp}>Speichern</button>
          {#if msSaved}<span class="ok"><Check size={14} /> Gespeichert. „Mit Microsoft anmelden“ ist jetzt beim Hinzufügen verfügbar.</span>{/if}
        </div>
      </details>
    {/if}
    {#if error}<div class="error" role="alert">{error}</div>{/if}
      </div>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 10;
  }
  .dialog {
    width: min(780px, 94vw); height: min(640px, 88vh); display: flex; overflow: hidden;
    /* In der Größe änderbar an allen Rändern und Ecken (.rs), wie ein normales Fenster. */
    position: relative; min-width: 560px; min-height: 360px; max-width: 98vw; max-height: 96vh;
    background: var(--pane); color: var(--text); border-radius: var(--r-xl);
    box-shadow: var(--shadow-dialog);
  }
  .side {
    width: 190px; flex: none; padding: 18px 10px; display: flex; flex-direction: column; gap: 14px;
    background: color-mix(in srgb, var(--accent-base) 4%, var(--bg)); border-right: 1px solid var(--border);
  }
  .grab { cursor: move; user-select: none; }
  /* Unsichtbare Anfasser zum Ändern der Größe: 6 Pixel an den Rändern, 12 in den Ecken. */
  .rs { position: absolute; z-index: 5; touch-action: none; }
  .rs.n, .rs.s { left: 12px; right: 12px; height: 6px; cursor: ns-resize; }
  .rs.n { top: 0; }
  .rs.s { bottom: 0; }
  .rs.w, .rs.e { top: 12px; bottom: 12px; width: 6px; cursor: ew-resize; }
  .rs.w { left: 0; }
  .rs.e { right: 0; }
  .rs.nw, .rs.ne, .rs.sw, .rs.se { width: 12px; height: 12px; }
  .rs.nw { top: 0; left: 0; cursor: nwse-resize; }
  .rs.se { bottom: 0; right: 0; cursor: nwse-resize; }
  .rs.ne { top: 0; right: 0; cursor: nesw-resize; }
  .rs.sw { bottom: 0; left: 0; cursor: nesw-resize; }
  .side h2 { margin: 0 8px; font-size: var(--fs-lg); font-weight: 600; }
  .side [role="tablist"] { display: flex; flex-direction: column; gap: 2px; }
  .side [role="tab"] {
    display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: var(--r-md);
    color: var(--muted); font-size: var(--fs-md); text-align: left;
  }
  .side [role="tab"]:hover { background: var(--hover); color: var(--text); }
  /* Wie der gewählte Ordner: helle Karte mit kurzem, rundem Balken in der Akzentfarbe. */
  .side [role="tab"] { position: relative; }
  .side [role="tab"][aria-selected="true"] { background: var(--pane); color: var(--text); font-weight: 600; box-shadow: 0 1px 2px rgb(0 0 0 / 0.06); }
  .side [role="tab"][aria-selected="true"]::before {
    content: ""; position: absolute; left: 0; top: 24%; bottom: 24%; width: 3px; border-radius: var(--r-pill); background: var(--accent);
  }
  .side [role="tab"][aria-selected="true"] :global(svg) { color: var(--accent); }
  .pane { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  header { display: flex; align-items: center; justify-content: space-between; padding: 14px 18px 10px 24px; border-bottom: 1px solid var(--border); }
  .title { margin: 0; font-size: var(--fs-base); font-weight: 600; }
  .content { flex: 1; overflow-y: auto; padding: 4px 24px 24px; }
  h4 { margin: 0 0 8px; font-size: var(--fs-md); font-weight: 600; }
  .muted { color: var(--muted); font-weight: 400; font-size: var(--fs-sm); }
  .icon { padding: 6px; border-radius: var(--r-md); display: flex; color: var(--muted); }
  .icon:hover:not(:disabled) { background: var(--hover); color: var(--text); }
  .icon:disabled { opacity: 0.3; cursor: default; }
  section { padding: 14px 0; }
  section + section { border-top: 1px solid var(--border); }
  section.grid .seg-lg { justify-self: start; }
  section.grid { display: grid; grid-template-columns: 110px 1fr; align-items: center; gap: 12px 12px; }
  section.grid .rowlbl { font-size: var(--fs-md); font-weight: 600; align-self: start; padding-top: 7px; }
  .seg-lg { display: inline-flex; flex-wrap: wrap; border: 1px solid var(--border); border-radius: var(--r-lg); overflow: hidden; }
  .seg-lg button {
    display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; font-size: var(--fs-md); color: var(--muted);
  }
  .seg-lg button + button { border-left: 1px solid var(--border); }
  .seg-lg button:hover { background: var(--hover); color: var(--text); }
  .seg-lg button[aria-pressed="true"] { background: var(--sel-bg); color: var(--accent); font-weight: 600; }
  .seg-lg button[aria-pressed="true"] :global(svg) { color: var(--accent); }
  .font-sample { font-size: var(--fs-base); font-weight: 600; }
  .font-sample[data-font="inter"] { font-family: "Inter Variable", sans-serif; }
  .font-sample[data-font="system"] { font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif; }
  .swatches { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 6px; }
  .swatch {
    width: 26px; height: 26px; border-radius: 50%; background: var(--c); color: #fff;
    display: flex; align-items: center; justify-content: center;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.15);
  }
  .swatch[aria-pressed="true"] { outline: 2px solid var(--c); outline-offset: 2px; }
  .swatch[aria-checked="true"] { outline: 2px solid var(--c, var(--muted)); outline-offset: 2px; }
  .swatches.small { gap: 7px; margin: 0; }
  .swatches.small .swatch { width: 20px; height: 20px; }
  /* Eigene Farbe: Regenbogen, bis eine gewählt ist; das Farbfeld liegt unsichtbar darüber. */
  .swatch.custom { position: relative; cursor: pointer; background: conic-gradient(#e81123, #ff8c00, #fff100, #16c60c, #0078d7, #886ce4, #e81123); }
  .swatch.custom.on { background: var(--c); }
  .swatch.custom.on[class] { outline: 2px solid var(--c); outline-offset: 2px; }
  .swatch.custom input { position: absolute; inset: 0; opacity: 0; width: 100%; height: 100%; cursor: pointer; border: none; padding: 0; }
  .swatch.none { background: var(--pane); color: var(--muted); box-shadow: inset 0 0 0 1px var(--border); }
  .toggle { display: flex; flex-direction: row; align-items: center; gap: 16px; padding: 6px 0; color: var(--text); font-size: var(--fs-md); cursor: pointer; }
  .toggle > span { flex: 1; display: flex; flex-direction: column; gap: 3px; }
  .toggle small { color: var(--muted); font-size: var(--fs-sm); line-height: 1.4; }
  .switch {
    appearance: none; flex: none; width: 34px; height: 20px; border-radius: var(--r-xl); position: relative; cursor: pointer;
    background: color-mix(in srgb, var(--muted) 45%, transparent); transition: background 0.15s;
  }
  .switch::after {
    content: ""; position: absolute; top: 2px; left: 2px; width: 16px; height: 16px; border-radius: 50%;
    background: #fff; box-shadow: 0 1px 2px rgb(0 0 0 / 0.3); transition: transform 0.15s;
  }
  .switch:checked { background: var(--accent); }
  .switch:checked::after { transform: translateX(14px); }
  .switch:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  .sig { margin-top: 10px; }
  .name { margin-top: 10px; }
  .name input { width: 100%; }
  .add {
    display: inline-flex; align-items: center; gap: 6px; margin: 12px 0 4px; padding: 7px 12px;
    border: 1px dashed var(--border); border-radius: var(--r-lg); color: var(--accent); font-size: var(--fs-md);
  }
  .add:hover { background: var(--hover); border-color: var(--accent); }
  textarea, select, .name input {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-md);
  }
  textarea { resize: vertical; }
  .sub { margin: 8px 0 0 16px; padding-left: 14px; border-left: 2px solid var(--border); }
  .hint.good { display: flex; align-items: center; gap: 6px; color: #107c41; }
  :global(:root[data-theme="dark"]) .hint.good { color: #4cc38a; }
  .hint.bad { color: var(--danger); }
  .hint .inline { margin-left: 6px; color: var(--accent); font-size: inherit; }
  .hint .inline:hover { text-decoration: underline; }
  .hint { margin: 8px 0 0; font-size: var(--fs-sm); color: var(--muted); line-height: 1.45; }
  .hint.top { margin: 4px 0 8px; }
  .msapp { margin-top: 18px; font-size: var(--fs-md); }
  .msapp summary { cursor: pointer; color: var(--muted); }
  .msapp summary:hover { color: var(--text); }
  .msapp label { margin-top: 8px; }
  .msapp input {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-md); font-family: ui-monospace, monospace;
  }
  .msapp .msrow { display: flex; align-items: center; gap: 10px; margin-top: 10px; }
  .msapp .save { padding: 5px 14px; border: 1px solid var(--border); border-radius: var(--r-md); }
  .msapp .save:hover { background: var(--hover); }
  .msapp .ok { display: inline-flex; align-items: center; gap: 4px; font-size: var(--fs-sm); color: var(--muted); }
  .addform { display: flex; gap: 8px; margin-top: 10px; }
  .addform input {
    flex: 1; font: inherit; color: var(--text); background: var(--bg); padding: 5px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm);
  }
  .addform button { padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-sm); }
  .addform button:disabled { opacity: 0.5; cursor: default; }
  .items { list-style: none; margin: 0; padding: 0; }
  .items li { display: flex; align-items: center; gap: 4px; padding: 4px 0; border-bottom: 1px solid var(--border); }
  .check { flex: 1; flex-direction: row; align-items: center; gap: 8px; color: inherit; font-size: var(--fs-md); }
  .accounts { list-style: none; margin: 14px 0 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  .acc { border: 1px solid var(--border); border-radius: var(--r-lg); }
  .acc.open { border-color: color-mix(in srgb, var(--accent) 45%, var(--border)); }
  .acc-head { display: flex; align-items: center; gap: 2px; padding: 6px 6px 6px 12px; }
  .acc .dot { width: 10px; height: 10px; border-radius: 50%; background: var(--c); flex: none; margin-right: 10px; }
  .acc-name { flex: 1; min-width: 0; display: flex; flex-direction: column; align-items: flex-start; text-align: left; font-size: var(--fs-md); padding: 2px 0; }
  .acc-name strong { font-weight: 600; }
  .acc-name span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 100%; }
  .gear.on { background: var(--sel-bg); color: var(--accent); }
  .acc-body { padding: 4px 14px 14px; border-top: 1px solid var(--border); }
  .acc-color { display: flex; align-items: center; gap: 12px; margin-top: 10px; font-size: var(--fs-md); color: var(--muted); }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 12px; }
  .acc-actions { display: flex; gap: 16px; align-items: center; }
  .cache { margin: 12px 0; padding: 10px 12px; border: 1px solid var(--border); border-radius: var(--r-lg); }
  .cache-head { display: flex; align-items: baseline; justify-content: space-between; font-size: var(--fs-md); }
  .cache .hint { margin: 4px 0 8px; }
  .cache-actions { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; font-size: var(--fs-md); }
  .cache-actions button { padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-md); }
  .cache-actions button:hover:not(:disabled) { background: var(--hover); }
  .cache-actions button:disabled { opacity: 0.6; }
  .link { margin-top: 10px; color: var(--accent); font-size: var(--fs-md); }
  .link-danger { margin-top: 10px; color: var(--danger); font-size: var(--fs-md); }
  .path code { font-size: var(--fs-sm); word-break: break-all; padding: 3px 6px; border-radius: var(--r-sm); background: var(--hover); }
  .row-btns { display: flex; align-items: center; gap: 8px; margin-top: 10px; }
  .row-btns button:not(.link) { padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-sm); font-size: var(--fs-md); }
  .row-btns .link { margin-top: 0; }
  .row-btns .primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  .confirm { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 10px; font-size: var(--fs-md); }
  .confirm span { flex-basis: 100%; }
  .confirm button { padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-md); }
  .confirm .danger { background: #c50f1f; border-color: #c50f1f; color: #fff; }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-md); font-size: var(--fs-md); margin-top: 8px; }
  .textscale { width: auto; min-width: 140px; }
  .version { margin: 0 0 8px; color: var(--muted); }
  .version strong { color: var(--text); font-weight: 600; }
</style>
