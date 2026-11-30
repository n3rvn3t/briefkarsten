<script lang="ts">
  import AccountDialog from "./lib/AccountDialog.svelte";
  import SecretsDialog from "./lib/SecretsDialog.svelte";
  import Avatar from "./lib/Avatar.svelte";
  import Composer from "./lib/Composer.svelte";
  import { initCompose, type ComposeInit, type ComposeMode } from "./lib/compose";
  import * as api from "./lib/api";
  import type { Account, Folder, FolderRole, Message, MessageSummary, Status } from "./lib/types";

  let status = $state<Status | null>(null);
  let accounts = $state<Account[]>([]);
  let folders = $state<Record<string, Folder[]>>({});
  let current = $state<{ account: string; folder: string } | null>(null);
  let messages = $state<MessageSummary[]>([]);
  let selectedId = $state<string | null>(null);
  let open = $state<Message | null>(null);
  let loadingMessage = $state(false);
  let filter = $state("");
  let notice = $state<string | null>(null);
  let showDialog = $state(false);
  let syncing = $state(false);
  let compose = $state<ComposeInit | null>(null);
  let menuOpen = $state(false);
  let composeKey = $state(0);

  function startCompose(mode: ComposeMode) {
    const accountId = (mode === "new" ? current?.account : open?.summary.account_id) ?? accounts[0]?.id;
    if (!accountId) return;
    compose = initCompose(mode, accounts, accountId, mode === "new" ? null : open);
    composeKey += 1;
  }

  function sent(warning: string | null) {
    compose = null;
    notice = warning ?? "Nachricht gesendet.";
  }

  const icons: Record<FolderRole, string> = {
    inbox: "📥", drafts: "📝", sent: "📤", archive: "🗄️", junk: "🚫", trash: "🗑️", other: "📁",
  };

  // Sonderordner wie in Outlook auf Deutsch anzeigen, egal wie der Server sie nennt.
  const roleNames: Partial<Record<FolderRole, string>> = {
    inbox: "Posteingang", drafts: "Entwürfe", sent: "Gesendete Elemente", archive: "Archiv",
    junk: "Junk-E-Mail", trash: "Gelöschte Elemente",
  };
  const folderName = (f: Folder) => roleNames[f.role] ?? f.name;

  const visible = $derived(
    messages.filter((m) =>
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

  /** Einrückung im Ordnerbaum anhand des Trennzeichens. */
  function depth(f: Folder): number {
    if (!f.delimiter || f.role !== "other") return 0;
    return f.path.split(f.delimiter).length - 1;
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
    const list = await api.listMessages(account, folder);
    if (current?.account === account && current.folder === folder) messages = list;
  }

  async function selectFolder(account: string, folder: string) {
    current = { account, folder };
    selectedId = null;
    open = null;
    messages = [];
    await loadMessages().catch(show);
  }

  async function selectMessage(m: MessageSummary) {
    selectedId = m.id;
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

<svelte:window onclick={(e) => menuOpen && !(e.target as Element).closest(".menu") && (menuOpen = false)}
  onkeydown={(e) => e.key === "Escape" && (menuOpen = false)} />

<div class="shell">
  <header class="ribbon">
    <div class="menu">
      <button class="menu-button" onclick={() => (menuOpen = !menuOpen)} aria-haspopup="menu" aria-expanded={menuOpen}
        title="Hauptmenü">☰</button>
      {#if menuOpen}
        <div class="menu-list" role="menu">
          <button role="menuitem" disabled={!status?.ready} onclick={() => { menuOpen = false; showDialog = true; }}>➕ Konto hinzufügen</button>
          <button role="menuitem" disabled title="Folgt">⚙️ Einstellungen</button>
          <button role="menuitem" disabled title="Folgt">🎨 Darstellung</button>
        </div>
      {/if}
    </div>
    <span class="brand">Briefkarsten</span>
    <button class="primary" onclick={() => startCompose("new")} disabled={!accounts.length}>✉️ Neue E-Mail</button>
    <button onclick={() => startCompose("reply")} disabled={!open}>↩️ Antworten</button>
    <button onclick={() => startCompose("reply_all")} disabled={!open}>↩️ Allen antworten</button>
    <button onclick={() => startCompose("forward")} disabled={!open}>➡️ Weiterleiten</button>
    <span class="sep"></span>
    <button onclick={sync} disabled={!status?.ready}>{syncing ? "⏳" : "🔄"} Senden/Empfangen</button>
    <input class="search" type="search" placeholder="Suchen" bind:value={filter} />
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
    <nav class="folders" aria-label="Ordner">
      {#each accounts as a (a.id)}
        <div class="account" title={a.email}>{a.display_name}</div>
        {#each folders[a.id] ?? [] as f (f.path)}
          <button class="folder" class:active={current?.account === a.id && current.folder === f.path}
            style:padding-left="{10 + depth(f) * 14}px" onclick={() => selectFolder(a.id, f.path)}>
            <span class="icon">{icons[f.role]}</span>
            <span class="name">{folderName(f)}</span>
            {#if f.unread > 0}<span class="count">{f.unread}</span>{/if}
          </button>
        {/each}
      {:else}
        <div class="empty">Noch kein Konto eingerichtet.</div>
      {/each}
    </nav>

    <section class="list" aria-label="Nachrichten">
      {#if notice}
        <div class="notice" role="status">
          <span>{notice}</span><button onclick={() => (notice = null)} aria-label="Schließen">✕</button>
        </div>
      {/if}
      {#each groups as g (g.label)}
        <div class="group">{g.label}</div>
        {#each g.items as m (m.id)}
          <button class="row" class:unread={!m.seen} class:selected={m.id === selectedId} onclick={() => selectMessage(m)}>
            <Avatar avatar={m.avatar} />
            <span class="text">
              <span class="line">
                <span class="from">{m.from.name ?? m.from.email}</span>
                <span class="meta">
                  {#if m.has_attachments}📎{/if}
                  {#if m.flagged}<span class="flag">⚑</span>{/if}
                  {shortDate(m.date)}
                </span>
              </span>
              <span class="subject">{m.subject || "(kein Betreff)"}</span>
              <span class="preview">{m.preview}</span>
            </span>
          </button>
        {/each}
      {:else}
        <div class="empty">{current ? "Keine Elemente in diesem Ordner." : ""}</div>
      {/each}
    </section>

    <article class="reader" class:composing={compose}>
      {#if compose}
        {#key composeKey}
          <Composer init={compose} {accounts} onclose={() => (compose = null)} onsent={sent} />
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
        {#if !open.text_body && open.html_body}
          <p class="hint">Diese Nachricht enthält nur HTML. Die sichere HTML-Ansicht folgt; hier der Textinhalt.</p>
        {/if}
        <pre class="body">{open.text_body ?? ""}</pre>
      {:else if loadingMessage}
        <div class="placeholder">Nachricht wird geladen …</div>
      {:else}
        <div class="placeholder">Wählen Sie ein Element aus, um es zu lesen.</div>
      {/if}
    </article>
  {/if}
</div>

{#if showDialog}
  <AccountDialog vault={status?.secrets === "vault"} onclose={() => (showDialog = false)} onadded={added} />
{/if}
