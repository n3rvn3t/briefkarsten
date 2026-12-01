<script lang="ts">
  import Plus from "@lucide/svelte/icons/plus";
  import Search from "@lucide/svelte/icons/search";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import MailPlus from "@lucide/svelte/icons/mail-plus";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import Avatar from "./Avatar.svelte";
  import { deleteContact, frequentAddresses, listContacts, saveContact, type Contact, type FrequentAddress } from "./api";
  import type { Avatar as AvatarT } from "./types";

  let { onwrite }: { onwrite: (to: string) => void } = $props();

  let contacts = $state<Contact[]>([]);
  let frequent = $state<FrequentAddress[]>([]);
  let query = $state("");
  let edit = $state<Contact | null>(null);
  let error = $state<string | null>(null);
  let saving = $state(false);

  async function load() {
    try {
      const [c, f] = await Promise.all([listContacts(), frequentAddresses(30)]);
      contacts = c;
      const known = new Set(c.map((x) => x.email.toLowerCase()));
      frequent = f.filter((x) => !known.has(x.email.toLowerCase()));
    } catch (e) {
      error = String(e);
    }
  }
  load();

  const shown = $derived(contacts.filter((c) => !query.trim() ||
    `${c.name} ${c.email} ${c.phone}`.toLowerCase().includes(query.trim().toLowerCase())));
  const shownFrequent = $derived(frequent.filter((f) => !query.trim() ||
    `${f.name ?? ""} ${f.email}`.toLowerCase().includes(query.trim().toLowerCase())));

  // Gleiche Farben wie die Avatare der Mailliste (Initialen, nichts aus dem Netz).
  const COLORS = ["#0f6cbd", "#038387", "#107c10", "#8764b8", "#c239b3", "#c50f1f", "#ca5010", "#4f6bed"];
  function avatar(name: string | null, email: string): AvatarT {
    const src = (name || email.split("@")[0]).replace(/[^\p{L}\p{N} ]/gu, " ").trim().split(/\s+/);
    const text = ((src[0]?.[0] ?? "?") + (src.length > 1 ? src[src.length - 1][0] : "")).toUpperCase();
    let h = 0;
    for (const ch of email.toLowerCase()) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
    return { kind: "initials", text, color: COLORS[h % COLORS.length] } as AvatarT;
  }

  function startNew(from?: FrequentAddress) {
    error = null;
    edit = { id: 0, name: from?.name ?? "", email: from?.email ?? "", phone: "", note: "" };
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!edit) return;
    saving = true;
    error = null;
    try {
      const id = await saveContact($state.snapshot(edit));
      await load();
      edit = contacts.find((c) => c.id === id) ?? null;
    } catch (err) {
      error = String(err);
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (!edit?.id) return;
    try {
      await deleteContact(edit.id);
      edit = null;
      await load();
    } catch (err) {
      error = String(err);
    }
  }

  const label = (c: { name: string | null; email: string }) => (c.name ? `${c.name} <${c.email}>` : c.email);
</script>

<div class="contacts">
  <section class="clist" aria-label="Kontakte">
    <div class="tools">
      <label class="search"><Search size={15} />
        <input bind:value={query} placeholder="Kontakte durchsuchen" aria-label="Kontakte durchsuchen" /></label>
      <button class="new" onclick={() => startNew()}><Plus size={16} /> Neuer Kontakt</button>
    </div>
    <div class="group">Kontakte ({contacts.length})</div>
    {#each shown as c (c.id)}
      <button class="crow" class:selected={edit?.id === c.id} onclick={() => { error = null; edit = { ...c }; }}>
        <Avatar avatar={avatar(c.name || null, c.email)} size={32} />
        <span class="who"><span class="name">{c.name || c.email}</span>{#if c.name}<span class="mail">{c.email}</span>{/if}</span>
      </button>
    {:else}
      <div class="empty">{query ? "Keine Treffer." : "Noch keine Kontakte gespeichert."}</div>
    {/each}
    {#if shownFrequent.length}
      <div class="group">Häufig verwendet</div>
      {#each shownFrequent as f (f.email)}
        <div class="crow freq">
          <Avatar avatar={avatar(f.name, f.email)} size={32} />
          <span class="who"><span class="name">{f.name ?? f.email}</span>{#if f.name}<span class="mail">{f.email}</span>{/if}</span>
          <button class="icon" onclick={() => startNew(f)} title="Als Kontakt speichern" aria-label="{f.email} als Kontakt speichern"><UserPlus size={16} /></button>
          <button class="icon" onclick={() => onwrite(label(f))} title="Mail schreiben" aria-label="Mail an {f.email} schreiben"><MailPlus size={16} /></button>
        </div>
      {/each}
    {/if}
  </section>

  <section class="detail" aria-label="Kontakt">
    {#if edit}
      {#key edit.id}
        <form class="enter" onsubmit={submit}>
          <div class="head">
            <Avatar avatar={avatar(edit.name || null, edit.email || "?")} size={56} />
            <h2>{edit.id ? edit.name || edit.email : "Neuer Kontakt"}</h2>
          </div>
          <label>Name<input bind:value={edit.name} autocomplete="off" /></label>
          <label>E-Mail<input bind:value={edit.email} type="email" required autocomplete="off" /></label>
          <label>Telefon<input bind:value={edit.phone} type="tel" autocomplete="off" /></label>
          <label>Notiz<textarea bind:value={edit.note} rows="4"></textarea></label>
          {#if error}<div class="error" role="alert">{error}</div>{/if}
          <div class="actions">
            <button type="submit" class="primary" disabled={saving}>{saving ? "Wird gespeichert …" : "Speichern"}</button>
            {#if edit.id}
              <button type="button" onclick={() => edit && onwrite(label({ name: edit.name || null, email: edit.email }))}><MailPlus size={15} /> Mail schreiben</button>
              <button type="button" class="danger" onclick={remove}><Trash2 size={15} /> Löschen</button>
            {/if}
          </div>
          <p class="hint">Kontakte liegen verschlüsselt auf diesem Rechner, zusammen mit dem Mail-Zwischenspeicher.</p>
        </form>
      {/key}
    {:else}
      <div class="placeholder">Wähle einen Kontakt aus oder lege einen neuen an.</div>
      {#if error}<div class="error" role="alert">{error}</div>{/if}
    {/if}
  </section>
</div>

<style>
  .contacts { flex: 1; display: flex; min-width: 0; min-height: 0; }
  .clist { width: 340px; flex: none; overflow-y: auto; background: var(--pane); border-right: 1px solid var(--border); }
  .tools { display: flex; flex-direction: column; gap: 8px; padding: 12px 12px 4px; }
  .search { display: flex; flex-direction: row; align-items: center; gap: 8px; padding: 6px 10px; border: 1px solid var(--border); border-radius: 8px; color: var(--muted); }
  .search input { border: 0; padding: 0; background: transparent; }
  .search input { flex: 1; font: inherit; color: var(--text); background: transparent; border: 0; outline: none; min-width: 0; }
  .new { display: inline-flex; align-items: center; gap: 6px; align-self: flex-start; padding: 6px 12px; border: 1px dashed var(--border); border-radius: 8px; color: var(--accent); }
  .new:hover { background: var(--hover); border-color: var(--accent); }
  .group { padding: 12px 14px 4px; font-size: 12px; font-weight: 600; color: var(--muted); }
  .crow { display: flex; align-items: center; gap: 10px; width: 100%; padding: 7px 14px; text-align: left; }
  .crow:hover { background: var(--hover); }
  .crow.selected { background: var(--accent-soft); }
  .who { flex: 1; display: flex; flex-direction: column; min-width: 0; }
  .name, .mail { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mail { font-size: 12px; color: var(--muted); }
  .icon { display: flex; padding: 5px; border-radius: 6px; color: var(--muted); }
  .icon:hover { background: var(--pane); color: var(--accent); }
  .empty, .placeholder { padding: 24px; color: var(--muted); text-align: center; font-size: 13px; }
  .placeholder { margin-top: 30vh; font-size: 14px; }
  .detail { flex: 1; overflow-y: auto; padding: 24px 32px; background: var(--pane); min-width: 0; }
  form { display: flex; flex-direction: column; gap: 12px; max-width: 520px; }
  .head { display: flex; align-items: center; gap: 14px; margin-bottom: 6px; }
  h2 { margin: 0; font-size: 22px; font-weight: 600; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--muted); }
  input, textarea {
    font: inherit; color: var(--text); background: var(--bg); padding: 7px 9px;
    border: 1px solid var(--border); border-radius: 6px; resize: vertical;
  }
  input:focus, textarea:focus { outline: none; border-color: var(--accent); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 4px; }
  .actions button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; border: 1px solid var(--border); border-radius: 6px; }
  .actions button:hover:not(:disabled) { background: var(--hover); }
  .actions .primary { background: var(--accent-base); border-color: var(--accent-base); color: #fff; }
  .actions .primary:hover:not(:disabled) { background: var(--accent-base); filter: brightness(1.1); }
  .actions .danger { color: #c50f1f; }
  .hint { margin: 4px 0 0; font-size: 12px; color: var(--muted); }
  .error { background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 4px; font-size: 13px; }
</style>
