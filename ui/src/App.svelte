<script lang="ts">
  import Avatar from "./lib/Avatar.svelte";
  import { getMessage, listFolders, listMessages } from "./lib/api";
  import type { Folder, FolderRole, Message, MessageSummary } from "./lib/types";

  let folders = $state<Folder[]>([]);
  let current = $state("INBOX");
  let messages = $state<MessageSummary[]>([]);
  let selectedId = $state<string | null>(null);
  let open = $state<Message | null>(null);
  let filter = $state("");
  let error = $state<string | null>(null);

  const icons: Record<FolderRole, string> = {
    inbox: "📥", drafts: "📝", sent: "📤", archive: "🗄️", junk: "🚫", trash: "🗑️", other: "📁",
  };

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

  async function selectFolder(path: string) {
    current = path;
    selectedId = null;
    open = null;
    try {
      messages = await listMessages(path);
    } catch (e) {
      error = String(e);
    }
  }

  async function selectMessage(m: MessageSummary) {
    selectedId = m.id;
    m.seen = true;
    try {
      open = await getMessage(m.folder, m.id);
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    listFolders().then((f) => (folders = f)).catch((e) => (error = String(e)));
    selectFolder("INBOX");
  });
</script>

<div class="shell">
  <header class="ribbon">
    <span class="brand">Mailwerk</span>
    <button class="primary">✉️ Neue E-Mail</button>
    <button>↩️ Antworten</button>
    <button>↩️ Allen antworten</button>
    <button>➡️ Weiterleiten</button>
    <span class="sep"></span>
    <button>🗑️ Löschen</button>
    <button>🗄️ Archivieren</button>
    <button>🔄 Senden/Empfangen</button>
    <input class="search" type="search" placeholder="Suchen" bind:value={filter} />
  </header>

  <nav class="folders" aria-label="Ordner">
    <div class="account">demo@mailwerk</div>
    {#each folders as f (f.path)}
      <button class="folder" class:active={f.path === current} onclick={() => selectFolder(f.path)}>
        <span class="icon">{icons[f.role]}</span>
        <span class="name">{f.name}</span>
        {#if f.unread > 0}<span class="count">{f.unread}</span>{/if}
      </button>
    {/each}
  </nav>

  <section class="list" aria-label="Nachrichten">
    {#if error}<div class="error">{error}</div>{/if}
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
            <span class="subject">{m.subject}</span>
            <span class="preview">{m.preview}</span>
          </span>
        </button>
      {/each}
    {:else}
      <div class="empty">Keine Elemente in diesem Ordner.</div>
    {/each}
  </section>

  <article class="reader">
    {#if open}
      <h1>{open.summary.subject}</h1>
      <div class="sender">
        <Avatar avatar={open.summary.avatar} size={44} />
        <div>
          <div class="from">{open.summary.from.name ?? open.summary.from.email}
            <span class="addr">&lt;{open.summary.from.email}&gt;</span></div>
          <div class="addr">An: {open.to.map((a) => a.name ?? a.email).join(", ")}</div>
        </div>
        <div class="when">{new Date(open.summary.date).toLocaleString("de-DE")}</div>
      </div>
      <pre class="body">{open.text_body ?? ""}</pre>
    {:else}
      <div class="placeholder">Wählen Sie ein Element aus, um es zu lesen.</div>
    {/if}
  </article>
</div>
