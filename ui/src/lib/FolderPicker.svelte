<script lang="ts">
  import type { Folder, FolderRole } from "./types";
  import { arrange } from "./folders";
  import Inbox from "@lucide/svelte/icons/inbox";
  import FilePen from "@lucide/svelte/icons/file-pen";
  import Send from "@lucide/svelte/icons/send";
  import Archive from "@lucide/svelte/icons/archive";
  import Ban from "@lucide/svelte/icons/ban";
  import Trash from "@lucide/svelte/icons/trash";
  import FolderIcon from "@lucide/svelte/icons/folder";
  import FolderRoot from "@lucide/svelte/icons/folder-root";

  // Ordnerauswahl für Verschieben/Kopieren von Mails und Ordnern.
  let {
    title, folders, root, exclude = [], allowTop = false, action = "Verschieben", onpick, onclose,
  }: {
    title: string;
    folders: Folder[];
    root: string;
    /** Diese Pfade (und bei Ordnern deren Unterordner) nicht anbieten. */
    exclude?: string[];
    /** „Oberste Ebene“ anbieten (beim Verschieben eines Ordners). */
    allowTop?: boolean;
    action?: string;
    onpick: (path: string | null) => void;
    onclose: () => void;
  } = $props();

  const icons: Record<FolderRole, typeof Inbox> = {
    inbox: Inbox, drafts: FilePen, sent: Send, archive: Archive, junk: Ban, trash: Trash, other: FolderIcon,
  };
  let query = $state("");
  let chosen = $state<string | null | undefined>(undefined);

  const blocked = (f: Folder) =>
    exclude.some((x) => f.path === x || (allowTop && f.delimiter && f.path.startsWith(x + f.delimiter)));
  const list = $derived(
    arrange(folders, root).filter((v) => !blocked(v.folder) && v.label.toLowerCase().includes(query.trim().toLowerCase())),
  );

  function submit(e: Event) {
    e.preventDefault();
    const pick = chosen !== undefined ? chosen : list.length === 1 ? list[0].folder.path : undefined;
    if (pick !== undefined) onpick(pick);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <form class="dialog" onsubmit={submit} aria-labelledby="picker-title">
    <h2 id="picker-title">{title}</h2>
    <!-- svelte-ignore a11y_autofocus -->
    <input type="search" placeholder="Ordner suchen" aria-label="Ordner suchen" bind:value={query} autofocus />
    <div class="tree" role="listbox" aria-label="Ordner">
      {#if allowTop && !query.trim()}
        <button type="button" role="option" aria-selected={chosen === null} class:active={chosen === null}
          onclick={() => (chosen = null)} ondblclick={() => onpick(null)}>
          <FolderRoot size={15} /><span>Oberste Ebene</span></button>
      {/if}
      {#each list as v (v.folder.path)}
        {@const Icon = icons[v.folder.role]}
        <button type="button" role="option" aria-selected={chosen === v.folder.path} class:active={chosen === v.folder.path}
          style:padding-left="{8 + (query.trim() ? 0 : v.depth * 16)}px"
          onclick={() => (chosen = v.folder.path)} ondblclick={() => onpick(v.folder.path)}>
          <Icon size={15} /><span>{v.label}</span></button>
      {:else}
        <p class="hint">Kein passender Ordner.</p>
      {/each}
    </div>
    <div class="actions">
      <button type="button" class="secondary" onclick={onclose}>Abbrechen</button>
      <button type="submit" class="primary" disabled={chosen === undefined && list.length !== 1}>{action}</button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 20;
  }
  .dialog {
    width: 400px; max-height: 80vh; padding: 18px 20px; background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0; font-size: var(--fs-lg); font-weight: 600; }
  input {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm);
  }
  input:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  .tree { overflow-y: auto; min-height: 120px; max-height: 50vh; border: 1px solid var(--border); border-radius: var(--r-sm); padding: 4px; }
  .tree button {
    display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 8px; border-radius: var(--r-sm); text-align: left; font-size: var(--fs-md);
  }
  .tree button :global(svg) { color: var(--muted); flex: none; }
  .tree button:hover { background: var(--hover); }
  .tree button.active { background: var(--accent-soft); }
  .tree span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .hint { margin: 8px; font-size: var(--fs-md); color: var(--muted); }
  .actions { display: flex; justify-content: flex-end; gap: 8px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--border); }
  .actions .primary { border-color: var(--primary); background: var(--primary); color: var(--on-primary); }
  .actions button:disabled { opacity: 0.6; cursor: default; }
</style>
