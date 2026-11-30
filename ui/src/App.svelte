<script lang="ts">
  import AccountDialog from "./lib/AccountDialog.svelte";
  import SecretsDialog from "./lib/SecretsDialog.svelte";
  import Avatar from "./lib/Avatar.svelte";
  import Composer from "./lib/Composer.svelte";
  import { initCompose, type ComposeInit, type ComposeMode } from "./lib/compose";
  import SettingsDialog from "./lib/SettingsDialog.svelte";
  import Splitter from "./lib/Splitter.svelte";
  import { arrange, autoRoot, ROLE_NAMES } from "./lib/folders";
  import { applyAppearance, RIBBON_ITEMS, save, settings, type RibbonId } from "./lib/settings.svelte";
  import * as api from "./lib/api";
  import MenuIcon from "@lucide/svelte/icons/menu";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import SettingsIcon from "@lucide/svelte/icons/settings";
  import Palette from "@lucide/svelte/icons/palette";
  import MailPlus from "@lucide/svelte/icons/mail-plus";
  import Reply from "@lucide/svelte/icons/reply";
  import ReplyAll from "@lucide/svelte/icons/reply-all";
  import Forward from "@lucide/svelte/icons/forward";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Search from "@lucide/svelte/icons/search";
  import Inbox from "@lucide/svelte/icons/inbox";
  import FilePen from "@lucide/svelte/icons/file-pen";
  import Send from "@lucide/svelte/icons/send";
  import Archive from "@lucide/svelte/icons/archive";
  import Ban from "@lucide/svelte/icons/ban";
  import Trash from "@lucide/svelte/icons/trash";
  import FolderIcon from "@lucide/svelte/icons/folder";
  import Paperclip from "@lucide/svelte/icons/paperclip";
  import Flag from "@lucide/svelte/icons/flag";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import X from "@lucide/svelte/icons/x";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import Mail from "@lucide/svelte/icons/mail";
  import Download from "@lucide/svelte/icons/download";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import ImageIcon from "@lucide/svelte/icons/image";
  import HtmlView from "./lib/HtmlView.svelte";
  import MailOpen from "@lucide/svelte/icons/mail-open";
  import type { Account, Folder, FolderRole, Message, MessageSummary, Status } from "./lib/types";

  let status = $state<Status | null>(null);
  let accounts = $state<Account[]>([]);
  let folders = $state<Record<string, Folder[]>>({});
  let current = $state<{ account: string; folder: string } | null>(null);
  let messages = $state<MessageSummary[]>([]);
  // Schlüssel aus Konto, Ordner und ID: Suchergebnisse mischen Ordner.
  let selectedId = $state<string | null>(null);
  const keyOf = (m: MessageSummary) => `${m.account_id}\u0000${m.folder}\u0000${m.id}`;
  // Aktive Suche: ersetzt die Ordnerliste, bis sie beendet wird.
  let results = $state<{ query: string; where: string } | null>(null);
  let searching = $state(false);
  let open = $state<Message | null>(null);
  let loadingMessage = $state(false);
  let filter = $state("");
  let notice = $state<string | null>(null);
  let showDialog = $state(false);
  let syncing = $state(false);
  let compose = $state<ComposeInit | null>(null);
  let menuOpen = $state(false);
  let composeKey = $state(0);
  let settingsTab = $state<"appearance" | "ribbon" | "accounts" | null>(null);
  // Vollansicht: Nachricht oder Editor über Liste und Lesebereich.
  let fullView = $state(false);

  applyAppearance();
  const paneOff = $derived(settings.readingPane === "off");

  function startCompose(mode: ComposeMode) {
    const accountId = (mode === "new" ? current?.account : open?.summary.account_id) ?? accounts[0]?.id;
    if (!accountId) return;
    compose = initCompose(mode, accounts, accountId, mode === "new" ? null : open);
    composeKey += 1;
    if (paneOff) fullView = true;
  }

  let saved = $state<{ path: string; risky: boolean } | null>(null);

  const formatSize = (n: number) =>
    n < 1024 ? `${n} B` : n < 1024 * 1024 ? `${Math.round(n / 1024)} KB` : `${(n / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;

  async function loadRemote() {
    if (!open) return;
    const s = open.summary;
    try {
      open = await api.getMessage(s.account_id, s.folder, s.id, true);
    } catch (e) {
      show(e);
    }
  }

  async function saveAtt(part: number) {
    if (!open) return;
    const s = open.summary;
    try {
      saved = await api.saveAttachment(s.account_id, s.folder, s.id, part);
    } catch (e) {
      show(e);
    }
  }

  async function openAtt(part: number) {
    if (!open) return;
    const s = open.summary;
    try {
      await api.openAttachment(s.account_id, s.folder, s.id, part);
    } catch (e) {
      show(e);
    }
  }

  function followLink(href: string) {
    if (href.toLowerCase().startsWith("mailto:")) {
      const to = decodeURIComponent(href.slice(7).split("?")[0]);
      startCompose("new");
      if (compose) compose.to = to;
      return;
    }
    api.openLink(href).catch(show);
  }

  function closeFull() {
    fullView = false;
    if (paneOff) compose = null;
  }

  function closeCompose() {
    compose = null;
    if (paneOff) fullView = false;
  }

  function sent(warning: string | null) {
    compose = null;
    if (paneOff) fullView = false;
    notice = warning ?? "Nachricht gesendet.";
  }

  const icons: Record<FolderRole, typeof Inbox> = {
    inbox: Inbox, drafts: FilePen, sent: Send, archive: Archive, junk: Ban, trash: Trash, other: FolderIcon,
  };

  const rootOf = (id: string) => settings.rootFolder[id] ?? autoRoot(folders[id] ?? []);

  const visible = $derived(
    results ? messages : messages.filter((m) =>
      `${m.subject} ${m.from.name ?? ""} ${m.from.email} ${m.preview}`.toLowerCase().includes(filter.toLowerCase()),
    ),
  );

  // Gruppierung wie in Outlook: Heute, Gestern, Diese Woche, Älter.
  function group(d: Date): string {
    const day = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const diff = Math.round((day(new Date()) - day(d)) / 86_400_000);
    if (diff <= 0) return "Heute";
    if (diff === 1) return "Gestern";
    if (diff < 7) return "Diese Woche";
    if (diff < 14) return "Letzte Woche";
    return "Älter";
  }

  const groups = $derived.by(() => {
    const out: { label: string; items: MessageSummary[] }[] = [];
    for (const m of visible) {
      const label = group(new Date(m.date));
      if (out.at(-1)?.label !== label) out.push({ label, items: [] });
      out.at(-1)!.items.push(m);
    }
    return out;
  });

  function shortDate(iso: string): string {
    const d = new Date(iso);
    return group(d) === "Heute"
      ? d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" })
      : d.toLocaleDateString("de-DE", { weekday: "short", day: "2-digit", month: "2-digit" });
  }

  function show(e: unknown) {
    notice = String(e);
  }

  async function loadFolders(accountId: string) {
    folders[accountId] = await api.listFolders(accountId);
    if (!current) {
      const inbox = folders[accountId].find((f) => f.role === "inbox");
      if (inbox) await selectFolder(accountId, inbox.path);
    }
  }

  async function loadMessages() {
    if (!current) return;
    const { account, folder } = current;
    if (results) return;
    const list = await api.listMessages(account, folder);
    if (!results && current?.account === account && current.folder === folder) messages = list;
  }

  const folderName = (account: string, path: string) => {
    const f = folders[account]?.find((x) => x.path === path);
    return (f && ROLE_NAMES[f.role]) ?? f?.name ?? path;
  };

  async function search(server: boolean) {
    const q = filter.trim();
    if (!q || (server && !current)) return;
    searching = true;
    try {
      const list = server
        ? await api.searchMessages(q, current!.account, current!.folder)
        : await api.searchMessages(q);
      results = { query: q, where: server ? `auf dem Server in „${folderName(current!.account, current!.folder)}“` : "in allen Ordnern" };
      messages = list;
      selectedId = null;
      open = null;
    } catch (e) {
      show(e);
    } finally {
      searching = false;
    }
  }

  async function endSearch() {
    if (!results) return;
    results = null;
    selectedId = null;
    open = null;
    messages = [];
    await loadMessages().catch(show);
  }

  function searchInput() {
    if (results && filter.trim() !== results.query) endSearch();
  }

  async function selectFolder(account: string, folder: string) {
    results = null;
    current = { account, folder };
    fullView = false;
    selectedId = null;
    open = null;
    messages = [];
    await loadMessages().catch(show);
    refreshCurrent(true);
  }

  // Den angezeigten Ordner mit dem Server abgleichen: beim Öffnen, wenn das Fenster
  // wieder in den Vordergrund kommt, und alle zwei Minuten. So kommen Änderungen
  // aus anderen Programmen (gelesen, gekennzeichnet) auch ohne IDLE-Meldung an.
  let lastRefresh = 0;
  function refreshCurrent(force = false) {
    if (!current || !status?.ready || document.hidden) return;
    if (!force && Date.now() - lastRefresh < 30_000) return;
    lastRefresh = Date.now();
    api.syncFolder(current.account, current.folder).catch(() => {});
  }
  $effect(() => {
    const t = setInterval(() => refreshCurrent(true), 120_000);
    return () => clearInterval(t);
  });

  async function selectMessage(m: MessageSummary, full = false) {
    if (full || paneOff) {
      compose = null;
      fullView = true;
    }
    if (selectedId === keyOf(m) && open) return;
    selectedId = keyOf(m);
    saved = null;
    loadingMessage = true;
    try {
      open = await api.getMessage(m.account_id, m.folder, m.id);
      if (!m.seen) {
        m.seen = true;
        api.setSeen(m.account_id, m.folder, m.id, true)
          .then(() => loadFolders(m.account_id))
          .catch(show);
      }
    } catch (e) {
      show(e);
    } finally {
      loadingMessage = false;
    }
  }

  const selected = $derived(messages.find((m) => keyOf(m) === selectedId) ?? null);

  async function toggleSeen(m: MessageSummary) {
    const seen = !m.seen;
    m.seen = seen;
    try {
      await api.setSeen(m.account_id, m.folder, m.id, seen);
      await loadFolders(m.account_id);
    } catch (e) {
      m.seen = !seen;
      show(e);
    }
  }

  async function toggleFlag(m: MessageSummary) {
    const flagged = !m.flagged;
    m.flagged = flagged;
    try {
      await api.setFlagged(m.account_id, m.folder, m.id, flagged);
    } catch (e) {
      m.flagged = !flagged;
      show(e);
    }
  }

  async function remove(m: MessageSummary) {
    const list = visible;
    const i = list.findIndex((x) => x === m);
    const next = list[i + 1] ?? list[i - 1] ?? null;
    messages = messages.filter((x) => x !== m);
    if (selectedId === keyOf(m)) {
      open = null;
      selectedId = null;
      if (next && !fullView) selectMessage(next);
      else if (fullView) closeFull();
    }
    try {
      await api.deleteMessage(m.account_id, m.folder, m.id);
      await loadFolders(m.account_id);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  // Entf löscht die ausgewählte Nachricht, außer beim Tippen.
  function globalKeys(e: KeyboardEvent) {
    if (e.key !== "Delete" || !selected || compose || settingsTab || showDialog) return;
    const t = e.target as HTMLElement;
    if (t.closest("input, textarea, select, [contenteditable]")) return;
    e.preventDefault();
    remove(selected);
  }

  const ribbonDisabled = (id: RibbonId) =>
    id === "new" ? !accounts.length
    : id === "sync" ? !status?.ready
    : id === "delete" || id === "flag" || id === "unread" ? !selected
    : !open;

  function ribbonAction(id: RibbonId) {
    if (id === "new") startCompose("new");
    else if (id === "reply") startCompose("reply");
    else if (id === "replyAll") startCompose("reply_all");
    else if (id === "forward") startCompose("forward");
    else if (id === "sync") sync();
    else if (selected) {
      if (id === "delete") remove(selected);
      else if (id === "flag") toggleFlag(selected);
      else toggleSeen(selected);
    }
  }

  async function reloadAll() {
    accounts = await api.listAccounts();
    for (const a of accounts) await loadFolders(a.id);
  }

  async function sync() {
    syncing = true;
    try {
      await api.syncNow();
    } catch (e) {
      show(e);
    } finally {
      setTimeout(() => (syncing = false), 1500);
    }
  }

  async function added(a: Account) {
    showDialog = false;
    notice = `Konto ${a.email} hinzugefügt. Die Nachrichten werden geladen …`;
    current = null;
    await reloadAll();
  }

  async function init() {
    status = await api.appStatus();
    api.setNotifications(settings.notifications).catch(() => {});
    if (!status.ready) return;
    await reloadAll();
    if (accounts.length === 0) showDialog = true;
  }

  // Ereignisse sofort abonnieren; vor dem Entsperren kommen einfach keine.
  $effect(() => {
    const offs = [
      api.on<{ account_id: string; folder: string | null }>("mail://changed", async (c) => {
        if (!status?.ready) return;
        await loadFolders(c.account_id);
        if (current?.account === c.account_id && (c.folder === null || c.folder === current.folder)) await loadMessages();
      }),
      api.on<{ account_id: string; message: string }>("mail://error", (e) => show(e.message)),
    ];
    init().catch(show);
    return () => offs.forEach((p) => p.then((off) => off()));
  });
</script>

<svelte:window onfocus={() => refreshCurrent()} onclick={(e) => menuOpen && !(e.target as Element).closest(".menu") && (menuOpen = false)}
  onkeydown={(e) => {
    globalKeys(e);
    if (e.key !== "Escape") return;
    if (menuOpen) menuOpen = false;
    else if (fullView && !compose && !settingsTab && !showDialog) closeFull();
  }} />

{#snippet reader()}
  <article class="reader" class:composing={compose}>
    {#if compose}
      {#key composeKey}
        <Composer init={compose} {accounts} onclose={closeCompose} onsent={sent} />
      {/key}
    {:else if open}
      <h1>{open.summary.subject || "(kein Betreff)"}</h1>
      <div class="sender">
        <Avatar avatar={open.summary.avatar} size={44} />
        <div>
          <div class="from">{open.summary.from.name ?? open.summary.from.email}
            <span class="addr">&lt;{open.summary.from.email}&gt;</span></div>
          <div class="addr">An: {open.to.map((a) => a.name ?? a.email).join(", ")}</div>
          {#if open.cc.length}<div class="addr">Cc: {open.cc.map((a) => a.name ?? a.email).join(", ")}</div>{/if}
        </div>
        <div class="when">{new Date(open.summary.date).toLocaleString("de-DE")}</div>
      </div>
      {#if open.attachments.length}
        <div class="attachments" aria-label="Anhänge">
          {#each open.attachments as a (a.part)}
            <span class="att">
              <button class="att-open" onclick={() => openAtt(a.part)} title="Öffnen">
                <Paperclip size={14} /><span class="att-name">{a.name}</span><span class="att-size">{formatSize(a.size)}</span>
              </button>
              <button class="att-save" onclick={() => saveAtt(a.part)} title="In Downloads speichern" aria-label="{a.name} speichern"><Download size={14} /></button>
            </span>
          {/each}
        </div>
        {#if saved}
          <div class="saved" role="status">
            Gespeichert unter {saved.path}
            {#if saved.risky}<strong>Vorsicht: Diese Datei kann ein Programm sein.</strong>{/if}
            <button onclick={() => saved && api.revealFile(saved.path).catch(show)}><FolderOpen size={14} /> Im Ordner zeigen</button>
          </div>
        {/if}
      {/if}
      {#if open.blocked_remote}
        <div class="remote-bar">
          <ImageIcon size={15} /> Externe Bilder wurden zum Schutz deiner Privatsphäre nicht geladen.
          <button onclick={loadRemote}>Bilder laden</button>
        </div>
      {/if}
      {#if open.html}
        {#key open.html}<HtmlView html={open.html} onlink={followLink} />{/key}
      {:else}
        <pre class="body">{open.text_body ?? ""}</pre>
      {/if}
    {:else if loadingMessage}
      <div class="placeholder">Nachricht wird geladen …</div>
    {:else}
      <div class="placeholder">Wählen Sie ein Element aus, um es zu lesen.</div>
    {/if}
  </article>
{/snippet}

<div class="shell">
  <header class="ribbon">
    <div class="menu">
      <button class="menu-button" onclick={() => (menuOpen = !menuOpen)} aria-haspopup="menu" aria-expanded={menuOpen}
        title="Hauptmenü" aria-label="Hauptmenü"><MenuIcon size={18} /></button>
      {#if menuOpen}
        <div class="menu-list" role="menu">
          <button role="menuitem" disabled={!status?.ready} onclick={() => { menuOpen = false; showDialog = true; }}>
            <UserPlus size={16} /> Konto hinzufügen</button>
          <button role="menuitem" onclick={() => { menuOpen = false; settingsTab = "accounts"; }}>
            <SettingsIcon size={16} /> Einstellungen</button>
          <button role="menuitem" onclick={() => { menuOpen = false; settingsTab = "appearance"; }}>
            <Palette size={16} /> Darstellung</button>
        </div>
      {/if}
    </div>
    <span class="brand">Briefkarsten</span>
    {#each settings.ribbon as id, i (id)}
      {@const item = RIBBON_ITEMS.find((x) => x.id === id)!}
      {@const prev = RIBBON_ITEMS.find((x) => x.id === settings.ribbon[i - 1])}
      {#if prev && prev.group !== item.group && id !== "new" && prev.id !== "new"}<span class="sep"></span>{/if}
      <button class:primary={id === "new"} disabled={ribbonDisabled(id)} onclick={() => ribbonAction(id)}
        title={id === "delete" ? "Löschen (Entf)" : item.label}>
        {#if id === "new"}<MailPlus size={16} /><span class="lbl">Neue E-Mail</span>
        {:else if id === "reply"}<Reply size={16} /><span class="lbl">Antworten</span>
        {:else if id === "replyAll"}<ReplyAll size={16} /><span class="lbl opt">Allen antworten</span>
        {:else if id === "forward"}<Forward size={16} /><span class="lbl opt">Weiterleiten</span>
        {:else if id === "delete"}<Trash2 size={16} /><span class="lbl opt">Löschen</span>
        {:else if id === "flag"}<Flag size={16} /><span class="lbl opt">{selected?.flagged ? "Kennzeichnung entfernen" : "Kennzeichnen"}</span>
        {:else if id === "unread"}{#if selected && !selected.seen}<MailOpen size={16} /><span class="lbl opt">Gelesen</span>{:else}<Mail size={16} /><span class="lbl opt">Ungelesen</span>{/if}
        {:else}<RefreshCw size={16} class={syncing ? "spin" : ""} /><span class="lbl">Senden/Empfangen</span>{/if}
      </button>
    {/each}
    <button class="customize" onclick={() => (settingsTab = "ribbon")} title="Menüleiste anpassen" aria-label="Menüleiste anpassen"><SettingsIcon size={15} /></button>
    <label class="searchbox"><Search size={15} />
      <input class="search" type="search" placeholder="Suchen" aria-label="Suchen" bind:value={filter}
        oninput={searchInput}
        onkeydown={(e) => { if (e.key === "Enter") search(!e.shiftKey); else if (e.key === "Escape" && results) { filter = ""; endSearch(); } }}
        title="Eingabe: auf dem Server suchen · Umschalt+Eingabe: in allen Ordnern" /></label>
  </header>

  {#if status?.pending}
    <SecretsDialog mode={status.pending} ondone={() => init().catch(show)} />
  {/if}

  {#if status && !status.ready && !status.pending}
    <div class="fatal">
      <h2>Briefkarsten kann den sicheren Speicher nicht öffnen</h2>
      <p>{status.error}</p>
    </div>
  {:else}
    <div class="workspace">
      <nav class="folders" aria-label="Ordner" style:width="{settings.folderWidth}px">
        {#each accounts as a (a.id)}
          <div class="account" title={a.email}>{a.display_name}</div>
          {#each arrange(folders[a.id] ?? [], rootOf(a.id)) as v (v.folder.path)}
            {@const Icon = icons[v.folder.role]}
            <button class="folder" class:active={current?.account === a.id && current.folder === v.folder.path}
              style:padding-left="{10 + v.depth * 16}px" onclick={() => selectFolder(a.id, v.folder.path)} title={v.folder.path}>
              <span class="icon"><Icon size={16} strokeWidth={1.75} /></span>
              <span class="name">{v.label}</span>
              {#if v.folder.unread > 0}<span class="count">{v.folder.unread}</span>{/if}
            </button>
          {/each}
        {:else}
          <div class="empty">Noch kein Konto eingerichtet.</div>
        {/each}
      </nav>
      <Splitter label="Breite der Ordnerleiste" size={settings.folderWidth} min={150} max={420}
        onchange={(v) => (settings.folderWidth = v)} ondone={save} />

      {#if fullView}
        <div class="full">
          <button class="back" onclick={closeFull}><ArrowLeft size={16} /> Zurück zur Liste</button>
          {#if notice}
            <div class="notice" role="status">
              <span>{notice}</span><button onclick={() => (notice = null)} aria-label="Schließen"><X size={14} /></button>
            </div>
          {/if}
          {@render reader()}
        </div>
      {:else}
        <div class="main {settings.readingPane}">
          <section class="list" aria-label="Nachrichten"
            style:width={settings.readingPane === "right" ? `${settings.listWidth}px` : null}
            style:height={settings.readingPane === "bottom" ? `${settings.listHeight}px` : null}>
            {#if notice}
              <div class="notice" role="status">
                <span>{notice}</span><button onclick={() => (notice = null)} aria-label="Schließen"><X size={14} /></button>
              </div>
            {/if}
            {#if results}
              <div class="searchbar" role="status">
                <Search size={14} />
                <span>{messages.length} Treffer für „{results.query}“ {results.where}</span>
                <button onclick={() => { filter = ""; endSearch(); }}><X size={14} /> Suche beenden</button>
              </div>
            {:else if filter.trim()}
              <div class="searchbar">
                <Search size={14} />
                <button disabled={!current || searching} onclick={() => search(true)}>
                  {searching ? "Suche läuft …" : `Auf dem Server in „${current ? folderName(current.account, current.folder) : ""}“ suchen`}</button>
                <button disabled={searching} onclick={() => search(false)}>In allen Ordnern suchen</button>
              </div>
            {/if}
            {#each groups as g (g.label)}
              <div class="group">{g.label}</div>
              {#each g.items as m (keyOf(m))}
                <div class="rowwrap">
                  <button class="row" class:unread={!m.seen} class:selected={keyOf(m) === selectedId}
                    onclick={() => selectMessage(m)} ondblclick={() => selectMessage(m, true)}
                    onkeydown={(e) => e.key === "Enter" && selectMessage(m, true)}>
                    <Avatar avatar={m.avatar} />
                    <span class="text">
                      <span class="line">
                        <span class="from">{m.from.name ?? m.from.email}</span>
                        <span class="meta">
                          {#if m.has_attachments}<Paperclip size={13} aria-label="Anhang" />{/if}
                          {#if m.flagged}<span class="flag"><Flag size={13} aria-label="Gekennzeichnet" /></span>{/if}
                          {shortDate(m.date)}
                        </span>
                      </span>
                      <span class="subject">{m.subject || "(kein Betreff)"}</span>
                      {#if results}<span class="where">{accounts.length > 1 ? `${accounts.find((a) => a.id === m.account_id)?.display_name ?? ""} · ` : ""}{folderName(m.account_id, m.folder)}</span>{/if}
                      <span class="preview">{m.preview}</span>
                    </span>
                  </button>
                  <span class="actions">
                    <button onclick={() => toggleSeen(m)} title={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}
                      aria-label={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}>
                      {#if m.seen}<Mail size={15} />{:else}<MailOpen size={15} />{/if}</button>
                    <button class:on={m.flagged} onclick={() => toggleFlag(m)} title={m.flagged ? "Kennzeichnung entfernen" : "Kennzeichnen"}
                      aria-label={m.flagged ? "Kennzeichnung entfernen" : "Kennzeichnen"}><Flag size={15} /></button>
                    <button onclick={() => remove(m)} title="Löschen (Entf)" aria-label="Löschen"><Trash2 size={15} /></button>
                  </span>
                </div>
              {/each}
            {:else}
              <div class="empty">{results ? "Keine Treffer." : current ? "Keine Elemente in diesem Ordner." : ""}</div>
            {/each}
          </section>
          {#if settings.readingPane === "right"}
            <Splitter label="Breite der Nachrichtenliste" size={settings.listWidth} min={260} max={900}
              onchange={(v) => (settings.listWidth = v)} ondone={save} />
            {@render reader()}
          {:else if settings.readingPane === "bottom"}
            <Splitter vertical label="Höhe der Nachrichtenliste" size={settings.listHeight} min={140} max={900}
              onchange={(v) => (settings.listHeight = v)} ondone={save} />
            {@render reader()}
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</div>

{#if showDialog}
  <AccountDialog vault={status?.secrets === "vault"} onclose={() => (showDialog = false)} onadded={added} />
{/if}

{#if settingsTab}
  <SettingsDialog tab={settingsTab} {accounts} {folders} onclose={() => (settingsTab = null)}
    onremoved={async () => { current = null; open = null; messages = []; await reloadAll(); }} />
{/if}
