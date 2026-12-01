<script lang="ts">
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
  import {
    ACCENTS, DEFAULT_RIBBON, DEFAULT_RIBBON_TEXT, RIBBON_ITEMS, applyAppearance, save, settings, trustImages,
    type ReadingPane, type RibbonId, type Style, type Theme,
  } from "./settings.svelte";
  import { autoRoot, rootCandidates } from "./folders";
  import { chooseDataDir, dataLocation, setDataDir, type DataLocation } from "./api";
  import { getMicrosoftApp, removeAccount, reorderAccounts, setMicrosoftApp, setOfflineMonths, setNotifications, testNotification } from "./api";
  import type { Account, Folder } from "./types";

  let {
    tab = $bindable("appearance"),
    accounts,
    folders,
    onclose,
    onremoved,
    onedit,
    onchanged,
    onadd,
  }: {
    tab?: "appearance" | "ribbon" | "privacy" | "accounts";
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

  const labelOf = (id: RibbonId) => RIBBON_ITEMS.find((i) => i.id === id)!.label;
  const hidden = $derived(DEFAULT_RIBBON.filter((id) => !settings.ribbon.includes(id)));
  function toggleItem(id: RibbonId) {
    settings.ribbon = settings.ribbon.includes(id) ? settings.ribbon.filter((x) => x !== id) : [...settings.ribbon, id];
    save();
  }
  function moveItem(i: number, by: number) {
    const r = [...settings.ribbon];
    [r[i], r[i + by]] = [r[i + by], r[i]];
    settings.ribbon = r;
    save();
  }

  let confirmRemove = $state<string | null>(null);
  let newTrusted = $state("");
  let testResult = $state<string | null>(null);

  function setText(id: RibbonId, on: boolean) {
    settings.ribbonText = on ? [...new Set([...settings.ribbonText, id])] : settings.ribbonText.filter((x) => x !== id);
    save();
  }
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
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title">
    <header>
      <h2 id="settings-title">Einstellungen</h2>
      <button class="icon" onclick={onclose} aria-label="Schließen"><X size={18} /></button>
    </header>
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === "appearance"} onclick={() => (tab = "appearance")}>Darstellung</button>
      <button role="tab" aria-selected={tab === "ribbon"} onclick={() => (tab = "ribbon")}>Menüleiste</button>
      <button role="tab" aria-selected={tab === "privacy"} onclick={() => (tab = "privacy")}>Datenschutz</button>
      <button role="tab" aria-selected={tab === "accounts"} onclick={() => (tab = "accounts")}>Konten</button>
    </div>

    {#if tab === "appearance"}
      <section>
        <h3>Modus</h3>
        <div class="choices">
          {#each themes as t (t.id)}
            <button class="choice" aria-pressed={settings.theme === t.id} onclick={() => { settings.theme = t.id; update(); }}>
              <t.icon size={20} strokeWidth={1.75} /><span>{t.label}</span>
            </button>
          {/each}
        </div>
      </section>
      <section>
        <h3>Stil</h3>
        <div class="choices">
          {#each styles as t (t.id)}
            <button class="choice" aria-pressed={settings.style === t.id} onclick={() => { settings.style = t.id; update(); }}>
              <t.icon size={20} strokeWidth={1.75} /><span>{t.label}</span>
            </button>
          {/each}
        </div>
      </section>
      <section>
        <h3>Schrift</h3>
        <div class="choices">
          {#each fonts as f (f.id)}
            <button class="choice" aria-pressed={settings.font === f.id} onclick={() => { settings.font = f.id; update(); }}>
              <span class="font-sample" data-font={f.id}>Ag</span><span>{f.label}</span>
            </button>
          {/each}
        </div>
      </section>
      <section>
        <h3>Akzentfarbe</h3>
        <div class="swatches">
          {#each ACCENTS as a (a.id)}
            <button class="swatch" style:--c={a.color} aria-pressed={settings.accent === a.id} title={a.name} aria-label={a.name}
              onclick={() => { settings.accent = a.id; update(); }}>
              {#if settings.accent === a.id}<Check size={16} strokeWidth={2.5} />{/if}
            </button>
          {/each}
        </div>
        <label class="check"><input type="checkbox" bind:checked={settings.accountAccent} onchange={update} />
          Akzentfarbe je Konto: wechselt mit dem angezeigten Konto</label>
        <p class="hint">Die Farbe je Konto legst du unter „Konten“ fest. Konten ohne eigene Farbe nutzen die Akzentfarbe oben.</p>
      </section>
      <section>
        <h3>Layoutgröße</h3>
        <div class="choices">
          {#each densities as d (d.id)}
            <button class="choice" aria-pressed={(settings.density ?? "normal") === d.id} onclick={() => { settings.density = d.id; update(); }}>
              <d.icon size={20} strokeWidth={1.75} /><span>{d.label}</span>
            </button>
          {/each}
        </div>
        <p class="hint">Abstände zwischen Ordnern und Mails. „Kompakt“ blendet in der Mailliste die Vorschauzeile aus.</p>
      </section>
      <section>
        <h3>Lesebereich</h3>
        <div class="choices">
          {#each panes as p (p.id)}
            <button class="choice" aria-pressed={settings.readingPane === p.id} onclick={() => { settings.readingPane = p.id; save(); }}>
              <p.icon size={20} strokeWidth={1.75} /><span>{p.label}</span>
            </button>
          {/each}
        </div>
        <p class="hint">Bei „Aus“ öffnet ein Klick die Nachricht in der Vollansicht. Ein Doppelklick öffnet sie immer in der Vollansicht.</p>
      </section>
      <section>
        <h3>Benachrichtigungen</h3>
        <label class="check"><input type="checkbox" bind:checked={settings.notifications}
          onchange={() => { save(); setNotifications(settings.notifications).catch(() => {}); }} />
          Bei neuer Mail eine Desktop-Benachrichtigung zeigen</label>
        <p class="hint">Erscheint nur, wenn Briefkarsten nicht im Vordergrund ist. Gezeigt werden Absender und Betreff.</p>
        <button class="link" onclick={() => testNotification().then(() => (testResult = "Gesendet. Erscheint nichts, sind Benachrichtigungen für Briefkarsten in den Systemeinstellungen vermutlich aus.")).catch((e) => (testResult = `Fehler: ${e}`))}>
          Probe-Benachrichtigung senden</button>
        {#if testResult}<p class="hint">{testResult}</p>{/if}
      </section>
      <section>
        <h3>Avatare</h3>
        <div class="choices two">
          <button class="choice" aria-pressed={settings.avatars !== "initials"} onclick={() => { settings.avatars = "logos"; save(); }}>
            <Globe size={20} strokeWidth={1.75} /><span>Logos der Absender</span>
          </button>
          <button class="choice" aria-pressed={settings.avatars === "initials"} onclick={() => { settings.avatars = "initials"; save(); }}>
            <CaseUpper size={20} strokeWidth={1.75} /><span>Initialen</span>
          </button>
        </div>
        <p class="hint">Logos sind die Favicons der Absender-Domain (nicht bei Freemail wie GMX oder Gmail). Dafür fragt Briefkarsten die Website der Domain an. „Initialen“ lädt nichts aus dem Internet.</p>
      </section>
      <section>
        <h3>Animationen</h3>
        <label class="check"><input type="checkbox" bind:checked={settings.animMail} onchange={update} />
          Animationen beim Öffnen und Schreiben von Mails</label>
        <label class="check"><input type="checkbox" bind:checked={settings.animFolders} onchange={update} />
          Animationen beim Ordnerwechsel (die Markierung in der Ordnerleiste rutscht mit)</label>
        <p class="hint">Ist im System „Bewegung reduzieren“ eingeschaltet, bleiben sie immer aus.</p>
      </section>
    {:else if tab === "ribbon"}
      <p class="hint top">Welche Knöpfe in der Menüleiste stehen und in welcher Reihenfolge.</p>
      <ul class="items">
        {#each settings.ribbon as id, i (id)}
          <li>
            <label class="check"><input type="checkbox" checked onchange={() => toggleItem(id)} /> {labelOf(id)}</label>
            <span class="seg" role="group" aria-label="Darstellung von {labelOf(id)}">
              <button class:on={!settings.ribbonText.includes(id)} onclick={() => setText(id, false)} title="Nur Symbol">Symbol</button>
              <button class:on={settings.ribbonText.includes(id)} onclick={() => setText(id, true)} title="Symbol und Text">+ Text</button>
            </span>
            <button class="icon" disabled={i === 0} onclick={() => moveItem(i, -1)} aria-label="{labelOf(id)} nach oben"><ChevronUp size={16} /></button>
            <button class="icon" disabled={i === settings.ribbon.length - 1} onclick={() => moveItem(i, 1)} aria-label="{labelOf(id)} nach unten"><ChevronDown size={16} /></button>
          </li>
        {/each}
        {#each hidden as id (id)}
          <li class="off"><label class="check"><input type="checkbox" onchange={() => toggleItem(id)} /> {labelOf(id)}</label></li>
        {/each}
      </ul>
      <button class="link" onclick={() => { settings.ribbon = [...DEFAULT_RIBBON]; settings.ribbonText = [...DEFAULT_RIBBON_TEXT]; save(); }}>Standard wiederherstellen</button>
    {:else if tab === "privacy"}
      <section>
        <h3>Externe Bilder</h3>
        <p class="hint top">Bilder aus dem Internet werden nur geladen, wenn du es erlaubst. Absender verraten damit sonst, wann und wo du ihre Mail geöffnet hast.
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
          <p class="hint">Noch keine. Beim Lesen einer Mail mit blockierten Bildern lässt sich „Immer für …“ wählen.</p>
        {/if}
        <form class="add" onsubmit={(e) => { e.preventDefault(); trustImages(newTrusted); newTrusted = ""; }}>
          <input placeholder="name@firma.de oder @firma.de" aria-label="Absender oder Domain" bind:value={newTrusted} />
          <button type="submit" disabled={!/^[^\s@]*@[^\s@]+\.[^\s@]+$/.test(newTrusted.trim())}>Hinzufügen</button>
        </form>
      </section>
      <section>
        <h3>Datenordner</h3>
        <p class="hint top">Konten, Einstellungen und der verschlüsselte Mail-Cache liegen hier.
          {#if location?.movable}Standard ist der Ordner <code>data</code> neben der EXE.{/if}</p>
        {#if location}
          <p class="path"><code>{location.path}</code></p>
          {#if location.error}<p class="error">Umzug fehlgeschlagen: {location.error}</p>{/if}
          {#if location.movable}
            {#if newLocation === undefined}
              <div class="row-btns">
                <button onclick={pickLocation}>Ordner wählen…</button>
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
      {#each accounts as a, i (a.id)}
        {@const list = folders[a.id] ?? []}
        {@const auto = autoRoot(list)}
        <section class="account">
          <div class="acc-head">
            <h3>{a.display_name} <span class="muted">{a.email}</span></h3>
            <button class="icon" disabled={i === 0} onclick={() => moveAccount(i, -1)} aria-label="{a.display_name} nach oben" title="Nach oben"><ChevronUp size={16} /></button>
            <button class="icon" disabled={i === accounts.length - 1} onclick={() => moveAccount(i, 1)} aria-label="{a.display_name} nach unten" title="Nach unten"><ChevronDown size={16} /></button>
          </div>
          <label>Stammordner
            <select value={rootValue(a.id)} onchange={(e) => setRoot(a.id, e.currentTarget.value)}>
              <option value={"\u0000auto"}>Automatisch{auto ? ` (${auto})` : " (keiner)"}</option>
              <option value="">Keiner</option>
              {#each rootCandidates(list) as c (c)}<option value={c}>{c}</option>{/each}
            </select>
          </label>
          <p class="hint">Unterordner des Stammordners erscheinen direkt in der obersten Ebene, der Stammordner selbst wird ausgeblendet.</p>
          {#if a.incoming.protocol === "imap"}
            <label class="sig">Offline speichern
              <select value={a.offline_months ?? 0} onchange={(e) => setOffline(a, Number(e.currentTarget.value))}>
                {#each OFFLINE as o (o.v)}<option value={o.v}>{o.label}</option>{/each}
              </select>
            </label>
            <p class="hint">Mails aus diesem Zeitraum liegen verschlüsselt auf dem Rechner. Ältere bleiben auf dem Server und lassen sich am Ende der Liste nachladen.</p>
          {/if}
          <div class="acc-color">
            <span>Farbe</span>
            <div class="swatches small" role="radiogroup" aria-label="Farbe für {a.display_name}">
              <button class="swatch none" role="radio" aria-checked={!settings.accountColors[a.id]} title="Keine" aria-label="Keine Farbe"
                onclick={() => { delete settings.accountColors[a.id]; update(); }}>
                {#if !settings.accountColors[a.id]}<Check size={14} strokeWidth={2.5} />{/if}
              </button>
              {#each ACCENTS as c (c.id)}
                <button class="swatch" role="radio" style:--c={c.color} aria-checked={settings.accountColors[a.id] === c.id} title={c.name} aria-label={c.name}
                  onclick={() => { settings.accountColors[a.id] = c.id; update(); }}>
                  {#if settings.accountColors[a.id] === c.id}<Check size={14} strokeWidth={2.5} />{/if}
                </button>
              {/each}
            </div>
          </div>
          <label class="sig">Signatur
            <textarea rows="4" placeholder="Viele Grüße&#10;{a.display_name}" value={settings.signatures[a.id] ?? ""}
              oninput={(e) => { settings.signatures[a.id] = e.currentTarget.value; save(); }}></textarea>
          </label>
          {#if confirmRemove === a.id}
            <div class="confirm">
              <span>Konto, Zugangsdaten und lokal gespeicherte Mails entfernen? Auf dem Server bleibt alles erhalten.</span>
              <button class="danger" onclick={() => remove(a.id)}>Entfernen</button>
              <button onclick={() => (confirmRemove = null)}>Abbrechen</button>
            </div>
          {:else}
            <div class="acc-actions">
              <button class="link" onclick={() => onedit(a)}>Bearbeiten …</button>
              <button class="link-danger" onclick={() => (confirmRemove = a.id)}>Konto entfernen …</button>
            </div>
          {/if}
        </section>
      {:else}
        <p class="hint">Noch kein Konto eingerichtet.</p>
      {/each}
      <button class="add" onclick={onadd}><Plus size={16} /> Konto hinzufügen …</button>
      {#if accounts.length}
        <label class="check"><input type="checkbox" bind:checked={settings.signatureOnReply} onchange={save} />
          Signatur auch beim Antworten und Weiterleiten einfügen</label>
      {/if}
      <details class="msapp">
        <summary>Eigene Microsoft-App (Outlook.com, Hotmail, Live)</summary>
        <p class="hint top">Für die Anmeldung mit Microsoft braucht Briefkarsten die Client-ID einer registrierten App.
          Sie ist kein Geheimnis und wird nur in diesem Datenordner gespeichert. Anleitung: README, Abschnitt „Microsoft-App registrieren“.</p>
        <label>Anwendungs-ID (Client-ID)
          <input bind:value={msApp.client_id} placeholder="00000000-0000-0000-0000-000000000000" spellcheck="false" oninput={() => (msSaved = false)} /></label>
        <label>Mandant (optional)
          <input bind:value={msApp.tenant} placeholder="common" spellcheck="false" oninput={() => (msSaved = false)} /></label>
        <div class="msrow">
          <button class="save" onclick={saveMsApp}>Speichern</button>
          {#if msSaved}<span class="ok"><Check size={14} /> Gespeichert. „Mit Microsoft anmelden“ ist jetzt beim Hinzufügen verfügbar.</span>{/if}
        </div>
      </details>
      {#if error}<div class="error" role="alert">{error}</div>{/if}
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 10;
  }
  .dialog {
    width: 520px; max-height: 88vh; overflow-y: auto; padding: 18px 24px 24px;
    background: var(--pane); color: var(--text); border-radius: 10px;
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.3);
  }
  header { display: flex; align-items: center; justify-content: space-between; }
  h2 { margin: 0; font-size: 18px; font-weight: 600; }
  h3 { margin: 0 0 8px; font-size: 13px; font-weight: 600; }
  .muted { color: var(--muted); font-weight: 400; margin-left: 6px; }
  .icon { padding: 6px; border-radius: 6px; display: flex; }
  .icon:hover { background: var(--hover); }
  .tabs { display: flex; gap: 4px; margin: 12px 0 8px; border-bottom: 1px solid var(--border); }
  .tabs button { padding: 8px 12px; border-bottom: 2px solid transparent; margin-bottom: -1px; color: var(--muted); }
  .tabs button[aria-selected="true"] { color: var(--text); border-bottom-color: var(--accent); font-weight: 600; }
  section { padding: 12px 0; }
  section + section { border-top: 1px solid var(--border); }
  .choices { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .choices.two { grid-template-columns: repeat(2, 1fr); }
  .choice {
    display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 12px 8px;
    border: 1px solid var(--border); border-radius: 8px; color: var(--muted);
  }
  .choice span { color: var(--text); font-size: 13px; }
  .choice:hover { background: var(--hover); }
  .choice .font-sample { font-size: 20px; line-height: 20px; font-weight: 500; }
  .font-sample[data-font="inter"] { font-family: "Inter Variable", sans-serif; }
  .font-sample[data-font="system"] { font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif; }
  .choice[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); color: var(--accent); }
  .swatches { display: flex; flex-wrap: wrap; gap: 10px; }
  .swatch {
    width: 34px; height: 34px; border-radius: 50%; background: var(--c); color: #fff;
    display: flex; align-items: center; justify-content: center;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.15);
  }
  .swatch[aria-pressed="true"] { outline: 2px solid var(--c); outline-offset: 3px; }
  .swatch[aria-checked="true"] { outline: 2px solid var(--c, var(--muted)); outline-offset: 2px; }
  .swatches.small { gap: 7px; }
  .swatches.small .swatch { width: 22px; height: 22px; }
  .swatch.none { background: var(--pane); color: var(--muted); box-shadow: inset 0 0 0 1px var(--border); }
  .acc-color { display: flex; align-items: center; gap: 12px; margin-top: 10px; font-size: 13px; color: var(--muted); }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--muted); }
  .sig { margin-top: 10px; }
  .add {
    display: inline-flex; align-items: center; gap: 6px; margin: 4px 0 14px; padding: 7px 12px;
    border: 1px dashed var(--border); border-radius: 8px; color: var(--accent);
  }
  .add:hover { background: var(--hover); border-color: var(--accent); }
  textarea {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px; resize: vertical;
    border: 1px solid var(--border); border-radius: 6px;
  }
  select {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: 6px;
  }
  .hint { margin: 8px 0 0; font-size: 12px; color: var(--muted); }
  .msapp { margin-top: 16px; font-size: 13px; }
  .msapp summary { cursor: pointer; color: var(--text); }
  .msapp label { margin-top: 8px; }
  .msapp input {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: 6px; font-family: ui-monospace, monospace;
  }
  .msapp .msrow { display: flex; align-items: center; gap: 10px; margin-top: 10px; }
  .msapp .save { padding: 5px 14px; border: 1px solid var(--border); border-radius: 6px; }
  .msapp .save:hover { background: var(--hover); }
  .msapp .ok { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; color: var(--muted); }
  .hint.top { margin: 4px 0 8px; }
  .seg { display: inline-flex; border: 1px solid var(--border); border-radius: 4px; overflow: hidden; margin-right: 6px; }
  .seg button { padding: 2px 8px; font-size: 12px; color: var(--muted); }
  .seg button + button { border-left: 1px solid var(--border); }
  .seg button.on { background: var(--accent-soft); color: var(--text); font-weight: 600; }
  .add { display: flex; gap: 8px; margin-top: 10px; }
  .add input {
    flex: 1; font: inherit; color: var(--text); background: var(--bg); padding: 5px 8px;
    border: 1px solid var(--border); border-radius: 4px;
  }
  .add button { padding: 5px 12px; border: 1px solid var(--border); border-radius: 4px; }
  .add button:disabled { opacity: 0.5; cursor: default; }
  .items { list-style: none; margin: 0; padding: 0; }
  .items li { display: flex; align-items: center; gap: 4px; padding: 4px 0; border-bottom: 1px solid var(--border); }
  .items li.off { color: var(--muted); }
  .check { flex: 1; flex-direction: row; align-items: center; gap: 8px; color: inherit; font-size: 14px; }
  .check input { accent-color: var(--accent-base); }
  .icon:disabled { opacity: 0.3; cursor: default; }
  .acc-head { display: flex; align-items: center; gap: 4px; }
  .acc-head h3 { flex: 1; margin-bottom: 0; }
  .acc-actions { display: flex; gap: 16px; align-items: center; }
  .link { margin-top: 10px; color: var(--accent); font-size: 13px; }
  .path code { font-size: 12px; word-break: break-all; padding: 3px 6px; border-radius: 4px; background: var(--hover); }
  .row-btns { display: flex; align-items: center; gap: 8px; margin-top: 10px; }
  .row-btns button:not(.link) { padding: 5px 12px; border: 1px solid var(--border); border-radius: 4px; }
  .row-btns .link { margin-top: 0; }
  .row-btns .primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  .link-danger { margin-top: 10px; color: #c50f1f; font-size: 13px; }
  .confirm { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 10px; font-size: 13px; }
  .confirm span { flex-basis: 100%; }
  .confirm button { padding: 5px 12px; border: 1px solid var(--border); border-radius: 6px; }
  .confirm .danger { background: #c50f1f; border-color: #c50f1f; color: #fff; }
  .error { background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 6px; font-size: 13px; margin-top: 8px; }
</style>
