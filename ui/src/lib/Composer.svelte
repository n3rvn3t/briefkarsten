<script lang="ts">
  import { discardDraft, frequentAddresses, holdOutbox, listContacts, openFile, removeOutbox, saveDraft, sentAddresses, saveFile, sendMessage, systemFonts } from "./api";
  import { onDestroy } from "svelte";
  import Save from "@lucide/svelte/icons/save";
  import Bold from "@lucide/svelte/icons/bold";
  import Italic from "@lucide/svelte/icons/italic";
  import Underline from "@lucide/svelte/icons/underline";
  import List from "@lucide/svelte/icons/list";
  import ListOrdered from "@lucide/svelte/icons/list-ordered";
  import Link from "@lucide/svelte/icons/link";
  import RemoveFormatting from "@lucide/svelte/icons/remove-formatting";
  import SendIcon from "@lucide/svelte/icons/send-horizontal";
  import X from "@lucide/svelte/icons/x";
  import Paperclip from "@lucide/svelte/icons/paperclip";
  import Maximize2 from "@lucide/svelte/icons/maximize-2";
  import Minimize2 from "@lucide/svelte/icons/minimize-2";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Download from "@lucide/svelte/icons/download";
  import { buildDraft, fontOptions, swapSignature, withSentHistory, attachmentWord, ownText, type ComposeInit } from "./compose";
  import ContactPicker from "./ContactPicker.svelte";
  import RecipientInput from "./RecipientInput.svelte";
  import type { Suggestion } from "./compose";
  import { settings } from "./settings.svelte";
  import type { Account, OutgoingAttachment } from "./types";

  let { init, accounts, onclose, onsent, ondiscarded, maximized = false, onmaximize, ondetach }: {
    init: ComposeInit;
    accounts: Account[];
    onclose: () => void;
    onsent: (warning: string | null) => void;
    /** Nach „Verwerfen“ eines gespeicherten Entwurfs. */
    ondiscarded?: (note: string) => void;
    /** Editor füllt die ganze Fläche (Liste ausgeblendet). */
    maximized?: boolean;
    onmaximize?: () => void;
    /** In ein eigenes Fenster verschieben; bekommt den aktuellen Stand. */
    ondetach?: (state: ComposeInit) => Promise<boolean>;
  } = $props();

  /** Aktueller Stand, um im eigenen Fenster genau hier weiterzuschreiben. */
  function snapshot(): ComposeInit {
    return {
      ...start, accountId, to, cc, bcc, subject, bodyHtml: editor.innerHTML,
      draftId: savedOnce ? draftId : null, replaceId,
      files: files.map(({ name, mime, data }) => ({ name, mime, data })),
    };
  }
  async function detach() {
    if (!ondetach) return;
    finished = detached = true;
    if (!(await ondetach(snapshot()))) finished = detached = false;
  }
  let detached = false;

  // Startwerte einmalig aus `init` übernehmen; danach gehört der Inhalt dem Formular.
  // svelte-ignore state_referenced_locally
  const start = $state.snapshot(init);
  let accountId = $state(start.accountId);
  let to = $state(start.to);
  let cc = $state(start.cc);
  let bcc = $state(start.bcc ?? "");
  let showBcc = $state(!!start.bcc);
  // Kontaktauswahl, geöffnet über die Beschriftung An/Cc/Bcc.
  let picking = $state<"to" | "cc" | "bcc" | null>(null);
  // Vorschläge für die Empfängerfelder: Kontakte und bisher genutzte Adressen.
  let basePool = $state<Suggestion[]>([]);
  Promise.all([listContacts().catch(() => []), frequentAddresses(300).catch(() => [])]).then(([c, f]) => {
    basePool = [...c.map((x) => ({ name: x.name || null, email: x.email, count: 1000 })), ...f];
  });
  // Empfänger-Verlauf des gewählten Absenderkontos: diese Adressen kommen zuerst
  // und erscheinen schon ohne Eingabe. Wechselt das Konto, wechselt der Verlauf.
  let sentHistory = $state<{ name: string | null; email: string; count: number }[]>([]);
  $effect(() => {
    const id = accountId;
    sentAddresses(id).then((h) => { if (id === accountId) sentHistory = h; }).catch(() => (sentHistory = []));
  });
  const pool = $derived(withSentHistory(basePool, sentHistory));
  const join = (current: string, added: string[]) =>
    added.length ? [current.trim().replace(/[;,]\s*$/, ""), ...added].filter(Boolean).join("; ") : current;
  function picked(a: Record<"to" | "cc" | "bcc", string[]>) {
    to = join(to, a.to);
    cc = join(cc, a.cc);
    if (a.bcc.length) showBcc = true;
    bcc = join(bcc, a.bcc);
    if (a.to.length || a.cc.length || a.bcc.length) dirty = true;
    picking = null;
  }
  // Entwurf: eigene ID (Kopfzeile auf dem Server), Stand und automatisches Speichern.
  const draftId = start.draftId ?? crypto.randomUUID();
  let replaceId = start.replaceId ?? null;
  let savedOnce = !!start.draftId;
  let dirty = $state(false);
  let savedAt = $state<Date | null>(null);
  let saving = $state(false);
  let finished = false;
  // svelte-ignore state_referenced_locally
  let savedAccount: string | null = start.draftId || start.replaceId ? start.accountId : null;
  let subject = $state(start.subject);
  let editor: HTMLDivElement;
  let busy = $state(false);
  let error = $state<string | null>(null);
  let noSubjectOk = false;
  let linkUrl = $state<string | null>(null);
  let savedRange: Range | null = null;
  let files = $state<(OutgoingAttachment & { size: number })[]>(
    (start.files ?? []).map((f) => ({ ...f, size: Math.floor((f.data.length * 3) / 4) - (f.data.match(/=*$/)?.[0].length ?? 0) })),
  );
  let picker: HTMLInputElement;
  const LIMIT = 25 * 1024 * 1024;
  const total = $derived(files.reduce((n, f) => n + f.size, 0));

  const formatSize = (n: number) =>
    n < 1024 * 1024 ? `${Math.max(1, Math.round(n / 1024))} KB` : `${(n / 1024 / 1024).toFixed(1).replace(".", ",")} MB`;

  function toBase64(buf: ArrayBuffer): string {
    const bytes = new Uint8Array(buf);
    let bin = "";
    for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return btoa(bin);
  }

  async function addFiles(list: FileList | null | undefined) {
    for (const f of Array.from(list ?? [])) {
      files.push({ name: f.name, mime: f.type || "application/octet-stream", size: f.size, data: toBase64(await f.arrayBuffer()) });
    }
    if (picker) picker.value = "";
    dirty = true;
  }

  function drop(e: DragEvent) {
    if (!e.dataTransfer?.files.length) return;
    e.preventDefault();
    addFiles(e.dataTransfer.files);
  }

  // Absenderkonto gewechselt: dessen Signatur einsetzen (nicht beim ersten Lauf).
  let signedFor = start.accountId;
  $effect(() => {
    const id = accountId;
    if (id === signedFor) return;
    signedFor = id;
    swapSignature(editor, settings.signatures[id] ?? "");
    dirty = true;
  });

  $effect(() => {
    editor.innerHTML = start.bodyHtml;
    checkAttach();
    // Bei Antworten in die erste Zeile, sonst ins Empfängerfeld.
    if (start.to) {
      editor.focus();
      const r = document.createRange();
      r.setStart(editor, 0);
      r.collapse(true);
      getSelection()?.removeAllRanges();
      getSelection()?.addRange(r);
    } else {
      document.getElementById("compose-to")?.focus();
    }
  });

  function cmd(name: string, value?: string) {
    editor.focus();
    document.execCommand(name, false, value);
  }

  // Schriftart und -größe: Auswahlfelder nehmen dem Text den Fokus, deshalb die
  // letzte Markierung im Editor merken und vor dem Formatieren wiederherstellen.
  let lastRange: Range | null = null;
  function rememberRange() {
    const sel = getSelection();
    if (sel?.rangeCount && editor?.contains(sel.anchorNode)) lastRange = sel.getRangeAt(0).cloneRange();
  }
  $effect(() => {
    document.addEventListener("selectionchange", rememberRange);
    return () => document.removeEventListener("selectionchange", rememberRange);
  });
  function styled(name: "fontName" | "fontSize", value: string) {
    editor.focus();
    if (lastRange) {
      getSelection()?.removeAllRanges();
      getSelection()?.addRange(lastRange);
    }
    document.execCommand("styleWithCSS", false, "true");
    document.execCommand(name, false, value);
    dirty = true;
  }
  // Schriftart-Auswahl: installierte Systemschriften, bis sie geladen sind die Ersatzliste.
  let FONTS = $state(fontOptions([]));
  systemFonts().then((f) => { if (f.length) FONTS = fontOptions(f); });
  // execCommand kennt nur die Stufen 1–7; hier mit ihren üblichen Punktgrößen beschriftet.
  const SIZES = [
    { label: "8", value: "1" }, { label: "10", value: "2" }, { label: "12", value: "3" }, { label: "14", value: "4" },
    { label: "18", value: "5" }, { label: "24", value: "6" }, { label: "36", value: "7" },
  ];

  // Anhänge im Editor direkt öffnen oder speichern.
  let savedFile = $state<string | null>(null);
  async function openAttachment(f: OutgoingAttachment) {
    try {
      await openFile(f.name, f.data);
    } catch (e) {
      error = String(e);
    }
  }
  async function saveAttachment(f: OutgoingAttachment) {
    try {
      const r = await saveFile(f.name, f.data);
      if (!r) return;
      savedFile = `Gespeichert unter ${r.path}`;
      setTimeout(() => (savedFile = null), 6000);
    } catch (e) {
      error = String(e);
    }
  }

  // Kein window.prompt (in WebViews nicht überall verfügbar): kleines Eingabefeld in der Leiste.
  function startLink() {
    const sel = getSelection();
    savedRange = sel && sel.rangeCount && editor.contains(sel.anchorNode) ? sel.getRangeAt(0).cloneRange() : null;
    linkUrl = "https://";
  }

  function applyLink(e: Event) {
    e.preventDefault();
    const url = (linkUrl ?? "").trim();
    linkUrl = null;
    if (!/^(https?:\/\/\S+|mailto:\S+)$/i.test(url)) return;
    editor.focus();
    if (savedRange) {
      getSelection()?.removeAllRanges();
      getSelection()?.addRange(savedRange);
    }
    if (getSelection()?.isCollapsed) document.execCommand("insertText", false, url);
    else document.execCommand("createLink", false, url);
  }

  // Eingefügtes wird als reiner Text übernommen: keine fremden Skripte, Styles oder Tracking-Bilder.
  function paste(e: ClipboardEvent) {
    e.preventDefault();
    const text = e.clipboardData?.getData("text/plain") ?? "";
    document.execCommand("insertText", false, text);
  }

  function keys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") send();
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      save();
    }
  }

  const isEmpty = () => !to.trim() && !cc.trim() && !bcc.trim() && !subject.trim() && !(editor?.innerText ?? "").trim() && !files.length;

  /** Laufendes Speichern, damit „Verwerfen“ darauf warten kann. */
  let pendingSave: Promise<void> | null = null;
  /** Als Entwurf auf dem Server ablegen (ersetzt die vorige Fassung). */
  function save(quiet = false): Promise<void> {
    if (saving || finished || !editor || isEmpty()) return pendingSave ?? Promise.resolve();
    pendingSave = saveNow(quiet).finally(() => (pendingSave = null));
    return pendingSave;
  }
  async function saveNow(quiet: boolean): Promise<void> {
    const { draft } = buildDraft(start, to, cc, bcc, subject, editor, files.map(({ name, mime, data }) => ({ name, mime, data })));
    saving = true;
    dirty = false;
    try {
      const account = accountId;
      await saveDraft(account, draft, draftId, replaceId);
      // Absenderkonto gewechselt: alte Fassung im anderen Konto entfernen.
      if (savedAccount && savedAccount !== account) discardDraft(savedAccount, draftId, null).catch(() => {});
      savedAccount = account;
      replaceId = null;
      savedOnce = true;
      savedAt = new Date();
      if (!quiet) error = null;
    } catch (e) {
      dirty = true;
      if (!quiet) error = `Entwurf nicht gespeichert: ${e}`;
    } finally {
      saving = false;
    }
  }

  // Alle 20 Sekunden speichern, wenn sich etwas geändert hat.
  $effect(() => {
    const t = setInterval(() => dirty && save(true), 20_000);
    return () => clearInterval(t);
  });
  // Beim Schließen (anderes Element gewählt, Fenster gewechselt) nichts verlieren.
  onDestroy(() => {
    if (dirty && !finished) save(true);
    // Postausgang-Eintrag nicht ersetzt: wieder zum automatischen Senden freigeben.
    if (start.outbox && !sentOk && !detached) holdOutbox(start.outbox.accountId, start.outbox.id, false).catch(() => {});
  });
  let sentOk = false;

  async function discard() {
    finished = true;
    // Speichert gerade der Autosave, erst abwarten: sonst bliebe die neue Fassung liegen.
    if (pendingSave) await pendingSave.catch(() => {});
    if (savedOnce || replaceId) {
      try {
        await discardDraft(savedAccount ?? accountId, draftId, replaceId);
        ondiscarded?.("Entwurf verworfen.");
      } catch (e) {
        ondiscarded?.(`Entwurf konnte nicht entfernt werden: ${e}`);
      }
    }
    onclose();
  }

  // Anhang-Erinnerung: Erwähnt der eigene Text einen Anhang, ohne dass einer da ist,
  // erscheint ein Hinweis; beim Senden fragt die Leiste, ob ohne Anhang gesendet wird.
  let attachWord = $state<string | null>(null);
  let attachHintOff = $state(false);
  let askAttach = $state(false);
  let noAttachOk = false;
  let attachTimer: ReturnType<typeof setTimeout> | undefined;
  function checkAttach() {
    clearTimeout(attachTimer);
    attachTimer = setTimeout(() => { if (editor) attachWord = attachmentWord(ownText(editor)); }, 300);
  }
  const attachMissing = $derived(!!attachWord && !files.length);
  $effect(() => { if (!attachMissing) askAttach = false; });
  onDestroy(() => clearTimeout(attachTimer));

  async function send() {
    if (busy) return;
    if (editor) attachWord = attachmentWord(ownText(editor));
    if (attachWord && !files.length && !noAttachOk) {
      askAttach = true;
      attachHintOff = false;
      return;
    }
    if (total > LIMIT) {
      error = `Die Anhänge sind zusammen ${formatSize(total)} groß. Viele Server nehmen höchstens 25 MB an.`;
      return;
    }
    const { draft, bad } = buildDraft(start, to, cc, bcc, subject, editor, files.map(({ name, mime, data }) => ({ name, mime, data })));
    if (bad.length) {
      error = `Diese Adressen sind ungültig: ${bad.join(", ")}`;
      return;
    }
    if (!draft.to.length && !draft.cc.length && !draft.bcc.length) {
      error = "Bitte mindestens einen Empfänger angeben.";
      return;
    }
    if (!subject.trim() && !noSubjectOk) {
      noSubjectOk = true;
      error = "Die Nachricht hat keinen Betreff. Zum Senden ohne Betreff nochmal auf „Senden“ klicken.";
      return;
    }
    busy = true;
    error = null;
    try {
      finished = true;
      const warning = await sendMessage(accountId, draft, savedOnce || replaceId ? draftId : null, replaceId);
      sentOk = true;
      if (start.outbox) await removeOutbox(start.outbox.accountId, start.outbox.id).catch(() => {});
      onsent(warning);
    } catch (e) {
      finished = false;
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="composer" aria-label="Neue Nachricht" onkeydown={keys} oninput={() => { dirty = true; checkAttach(); }}>
  <div class="bar">
    <button class="primary" onclick={send} disabled={busy} title="Senden (Strg+Enter)"><SendIcon size={16} /> {busy ? "Wird gesendet …" : "Senden"}</button>
    <button onclick={() => save()} disabled={busy || saving} title="Als Entwurf speichern (Strg+S)"><Save size={16} /> Speichern</button>
    <button onclick={discard} disabled={busy}>Verwerfen</button>
    <span class="right">
      {#if saving}<span class="state" role="status">Speichert …</span>
      {:else if savedAt}<span class="state" title="Wird beim Schreiben automatisch gespeichert">Entwurf gespeichert {savedAt.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" })}</span>{/if}
      {#if onmaximize || ondetach}
        <span class="winbtns">
        {#if onmaximize}
          <button onclick={onmaximize} title={maximized ? "Verkleinern" : "Maximieren (ganze Fläche)"} aria-label={maximized ? "Verkleinern" : "Maximieren"}>
            {#if maximized}<Minimize2 size={16} />{:else}<Maximize2 size={16} />{/if}</button>
        {/if}
        {#if ondetach}
          <button onclick={detach} disabled={busy} title="In eigenem Fenster öffnen" aria-label="In eigenem Fenster öffnen"><ExternalLink size={16} /></button>
        {/if}
        </span>
      {/if}
    </span>
  </div>

  {#if error}<div class="error" role="alert">{error}</div>{/if}

  <div class="fields">
    {#if accounts.length > 1}
      <label for="compose-from">Von</label>
      <select id="compose-from" bind:value={accountId}>
        {#each accounts as a (a.id)}<option value={a.id}>{a.display_name} &lt;{a.email}&gt;</option>{/each}
      </select>
    {/if}
    <button class="who" onclick={() => (picking = "to")} title="Kontakte auswählen">An</button>
    <div class="with-toggle">
      <RecipientInput id="compose-to" label="An" bind:value={to} {pool} placeholder="Name oder Adresse" onchange={() => (dirty = true)} />
      {#if !showBcc}<button class="link" onclick={() => (showBcc = true)}>Bcc</button>{/if}
    </div>
    <button class="who" onclick={() => (picking = "cc")} title="Kontakte auswählen">Cc</button>
    <RecipientInput id="compose-cc" label="Cc" bind:value={cc} {pool} onchange={() => (dirty = true)} />
    {#if showBcc}
      <button class="who" onclick={() => (picking = "bcc")} title="Kontakte auswählen">Bcc</button>
      <RecipientInput id="compose-bcc" label="Bcc" bind:value={bcc} {pool} onchange={() => (dirty = true)} />
    {/if}
    <label for="compose-subject">Betreff</label>
    <input id="compose-subject" bind:value={subject} />
  </div>

  {#if files.length}
    <div class="files" aria-label="Anhänge">
      {#each files as f, i (i)}
        <span class="file">
          <button class="fname" onclick={() => openAttachment(f)} title="Öffnen"><Paperclip size={13} /> {f.name} <span class="size">{formatSize(f.size)}</span></button>
          <button onclick={() => saveAttachment(f)} title="In Downloads speichern" aria-label="{f.name} speichern"><Download size={13} /></button>
          <button onclick={() => { files.splice(i, 1); dirty = true; }} title="Entfernen" aria-label="{f.name} entfernen"><X size={13} /></button></span>
      {/each}
      {#if savedFile}<span class="savedfile" role="status">{savedFile}</span>{/if}
      {#if total > LIMIT}<span class="toobig">Zusammen {formatSize(total)}, das ist für viele Server zu groß.</span>{/if}
    </div>
  {/if}

  {#if attachMissing && (askAttach || !attachHintOff)}
    <div class="attachhint" class:ask={askAttach} role={askAttach ? "alertdialog" : "status"} aria-label="Anhang-Erinnerung">
      <Paperclip size={15} />
      <span class="msg">
        {#if askAttach}<b>Ohne Anhang senden?</b> Im Text steht „{attachWord}“.
        {:else}Im Text steht „{attachWord}“, aber es ist noch keine Datei angehängt.{/if}
      </span>
      <span class="acts">
      <button onclick={() => picker.click()}>Datei anhängen</button>
      {#if askAttach}
        <button class="go" onclick={() => { noAttachOk = true; askAttach = false; send(); }}>Ohne Anhang senden</button>
        <button onclick={() => (askAttach = false)}>Abbrechen</button>
      {:else}
        <button onclick={() => (attachHintOff = true)} title="Hinweis ausblenden" aria-label="Hinweis ausblenden"><X size={14} /></button>
      {/if}
      </span>
    </div>
  {/if}

  <div class="fmt" role="toolbar" aria-label="Formatierung">
    <button onclick={() => cmd("bold")} title="Fett (Strg+B)" aria-label="Fett"><Bold size={16} /></button>
    <button onclick={() => cmd("italic")} title="Kursiv (Strg+I)" aria-label="Kursiv"><Italic size={16} /></button>
    <button onclick={() => cmd("underline")} title="Unterstrichen (Strg+U)" aria-label="Unterstrichen"><Underline size={16} /></button>
    <button onclick={() => cmd("insertUnorderedList")} title="Aufzählung" aria-label="Aufzählung"><List size={16} /></button>
    <button onclick={() => cmd("insertOrderedList")} title="Nummerierung" aria-label="Nummerierung"><ListOrdered size={16} /></button>
    <select class="fontsel" title="Schriftart" aria-label="Schriftart" onchange={(e) => { styled("fontName", e.currentTarget.value); e.currentTarget.selectedIndex = 0; }}>
      <option value="" disabled selected hidden>Schriftart</option>
      {#each FONTS as f (f.value)}<option value={f.value} style:font-family={f.value}>{f.label}</option>{/each}
    </select>
    <select class="sizesel" title="Schriftgröße (pt)" aria-label="Schriftgröße" onchange={(e) => { styled("fontSize", e.currentTarget.value); e.currentTarget.selectedIndex = 0; }}>
      <option value="" disabled selected hidden>Größe</option>
      {#each SIZES as z (z.value)}<option value={z.value}>{z.label}</option>{/each}
    </select>
    {#if linkUrl === null}
      <button onclick={startLink} title="Link einfügen" aria-label="Link einfügen"><Link size={16} /></button>
    {:else}
      <form class="linkform" onsubmit={applyLink}>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={linkUrl} autofocus aria-label="Link-Adresse" />
        <button type="submit">OK</button>
        <button type="button" onclick={() => (linkUrl = null)} aria-label="Abbrechen"><X size={14} /></button>
      </form>
    {/if}
    <button onclick={() => picker.click()} title="Datei anhängen" aria-label="Datei anhängen"><Paperclip size={16} /></button>
    <input bind:this={picker} type="file" multiple hidden onchange={(e) => addFiles(e.currentTarget.files)} />
    <button onclick={() => cmd("removeFormat")} title="Formatierung entfernen" aria-label="Formatierung entfernen"><RemoveFormatting size={16} /></button>
  </div>

  <div class="editor" ondragover={(e) => e.dataTransfer?.types.includes("Files") && e.preventDefault()} ondrop={drop} bind:this={editor} contenteditable="true" role="textbox" aria-multiline="true"
    aria-label="Nachrichtentext" tabindex="0" onpaste={paste}></div>
</section>

{#if picking}
  <ContactPicker field={picking} current={{ to, cc, bcc }} onpick={picked} onclose={() => (picking = null)} />
{/if}

<style>
  .files { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px 16px; border-bottom: 1px solid var(--border); }
  .file { display: inline-flex; align-items: center; gap: 6px; padding: 3px 4px 3px 8px; border: 1px solid var(--border); border-radius: 6px; font-size: 13px; }
  .file .size { color: var(--muted); font-size: 12px; }
  .file button { display: flex; padding: 2px; border-radius: 4px; color: var(--muted); }
  .file button:hover { background: var(--hover); color: var(--text); }
  .file .fname { display: inline-flex; align-items: center; gap: 6px; color: var(--text); border-radius: 4px; padding: 1px 4px; }
  .savedfile { color: var(--muted); font-size: 12.5px; align-self: center; }
  .bar .right { display: inline-flex; align-items: center; gap: 2px; margin-left: auto; }
  .bar .winbtns { display: inline-flex; gap: 2px; margin-left: 6px; }
  .fmt { display: flex; align-items: center; gap: 4px; padding: 6px 16px; border-bottom: 1px solid var(--border); flex-wrap: wrap; }
  .fmt button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 8px; border-radius: 6px; }
  .fmt button:hover { background: var(--hover); }
  .fmt select {
    font: inherit; font-size: 13px; color: var(--text); background: transparent; border: 1px solid var(--border);
    border-radius: 6px; padding: 3px 6px; cursor: pointer;
  }
  .fmt .fontsel { width: 118px; }
  .fmt .sizesel { width: 80px; }
  .toobig { color: #c50f1f; font-size: 13px; align-self: center; }
  .composer { display: flex; flex-direction: column; height: 100%; min-height: 0; }
  .bar { display: flex; align-items: center; gap: 4px; padding: 8px 16px; border-bottom: 1px solid var(--border); flex-wrap: wrap; }
  .bar button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 8px; border-radius: 6px; }
  .bar button:hover { background: var(--hover); }
  .bar .primary { background: var(--accent-base); color: #fff; padding: 6px 16px; }
  .bar .primary:hover { background: var(--accent-base); filter: brightness(1.1); }
  .bar .state { color: var(--muted); font-size: 12px; margin: 0 6px; white-space: nowrap; }
  button:disabled { opacity: 0.6; cursor: default; }
  .fields { display: grid; grid-template-columns: 70px 1fr; align-items: center; gap: 6px 10px; padding: 12px 20px; border-bottom: 1px solid var(--border); }
  .fields label { color: var(--muted); font-size: 13px; }
  .fields .who {
    justify-self: start; padding: 3px 10px; font-size: 13px; color: var(--text);
    border: 1px solid var(--border); border-radius: 6px; background: var(--pane);
  }
  .fields .who:hover { border-color: var(--accent); color: var(--accent); }
  .fields input, .fields select {
    font: inherit; color: var(--text); background: transparent; padding: 5px 2px;
    border: 0; border-bottom: 1px solid var(--border); min-width: 0; width: 100%;
  }
  .fields input:focus, .fields select:focus { outline: none; border-bottom-color: var(--accent); }
  .linkform { display: flex; gap: 4px; }
  .linkform input { font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 4px; padding: 3px 6px; width: 220px; }
  .with-toggle { display: flex; gap: 8px; align-items: center; }
  .link { color: var(--accent); font-size: 13px; }
  .editor { flex: 1; overflow-y: auto; padding: 16px 20px; line-height: 1.5; outline: none; }
  .editor :global(blockquote) { margin: 0 0 0 4px; padding-left: 10px; border-left: 2px solid var(--border); color: var(--muted); }
  .editor :global(.quote-head) { font-size: 13px; margin: 8px 0; }
  .editor :global(hr) { border: 0; border-top: 1px solid var(--border); }
  .attachhint {
    display: flex; align-items: center; gap: 8px; flex-wrap: wrap; padding: 6px 16px; font-size: 13px;
    background: color-mix(in srgb, #f7c948 22%, var(--pane)); border-bottom: 1px solid color-mix(in srgb, #c99a06 40%, transparent);
  }
  .attachhint .msg { flex: 1; min-width: 160px; }
  .attachhint .acts { display: flex; gap: 6px; flex-wrap: nowrap; }
  .attachhint button { padding: 3px 10px; border-radius: 6px; border: 1px solid color-mix(in srgb, var(--text) 20%, transparent); }
  .attachhint button:hover { background: var(--hover); }
  .attachhint.ask { background: color-mix(in srgb, #f7c948 38%, var(--pane)); }
  .attachhint .go { background: var(--accent-base); color: #fff; border-color: transparent; }
  .attachhint .go:hover { background: var(--accent-base); filter: brightness(1.1); }
  .error { margin: 8px 16px 0; background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 4px; font-size: 13px; }
</style>
