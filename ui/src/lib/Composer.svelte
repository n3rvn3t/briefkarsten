<script lang="ts">
  import { aliasOf, readSender, senderKey, senderOptions } from "./accounts";
  import Select from "./Select.svelte";
  import { spellSuggest, discardDraft, frequentAddresses, holdOutbox, listContacts, openFile, removeOutbox, saveDraft, sentAddresses, saveFile, sendMessage, systemFonts } from "./api";
  import { onDestroy, type Snippet } from "svelte";
  import Ellipsis from "@lucide/svelte/icons/ellipsis";
  import Check from "@lucide/svelte/icons/check";
  import CircleAlert from "@lucide/svelte/icons/circle-alert";
  import { registerComposer } from "./quit";
  import Save from "@lucide/svelte/icons/save";
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
  import Bold from "@lucide/svelte/icons/bold";
  import Italic from "@lucide/svelte/icons/italic";
  import Underline from "@lucide/svelte/icons/underline";
  import List from "@lucide/svelte/icons/list";
  import ListOrdered from "@lucide/svelte/icons/list-ordered";
  import Link from "@lucide/svelte/icons/link";
  import RemoveFormatting from "@lucide/svelte/icons/remove-formatting";
  import SendIcon from "@lucide/svelte/icons/send-horizontal";
  import X from "@lucide/svelte/icons/x";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import Paperclip from "@lucide/svelte/icons/paperclip";
  import Maximize2 from "@lucide/svelte/icons/maximize-2";
  import Minimize2 from "@lucide/svelte/icons/minimize-2";
  import ExternalLink from "@lucide/svelte/icons/external-link";
  import Download from "@lucide/svelte/icons/download";
  import Baseline from "@lucide/svelte/icons/baseline";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ImageIcon from "@lucide/svelte/icons/image";
  import Smile from "@lucide/svelte/icons/smile";
  import Clock from "@lucide/svelte/icons/clock";
  import { EMOJI_GROUPS, loadRecent, pushRecent, saveRecent } from "./emoji";
  import { buildDraft, fontOptions, hasBlockedImages, swapSignature, withSentHistory, attachmentWord, ownText, TEXT_COLORS, type ComposeInit } from "./compose";
  import ContactPicker from "./ContactPicker.svelte";
  import RecipientInput from "./RecipientInput.svelte";
  import type { Suggestion } from "./compose";
  import PanelTop from "@lucide/svelte/icons/panel-top";
  import PanelBottom from "@lucide/svelte/icons/panel-bottom";
  import TextSelect from "@lucide/svelte/icons/text-select";
  import { FORMAT_BARS, save as saveSettings, settings, type FormatBar } from "./settings.svelte";
  import ColorPicker from "./ColorPicker.svelte";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";
  import { inFloating, placeAbove, portal } from "./portal";
  import SchedulePicker from "./SchedulePicker.svelte";
  import { canHighlight, SpellChecker } from "./spell";
  import type { Account, Importance, OutgoingAttachment } from "./types";

  let { init, accounts, onclose, onsent, ondiscarded, onsaved, maximized = false, onmaximize, ondetach, title = "Neue Mail", extra }: {
    init: ComposeInit;
    accounts: Account[];
    onclose: () => void;
    /** Mail liegt im Postausgang; `sendAt` (Unix-Sekunden) ist der geplante Sendezeitpunkt oder null. */
    onsent: (sent: { accountId: string; id: number; sendAt: number | null; later: boolean }) => void;
    /** Nach „Verwerfen“ eines gespeicherten Entwurfs. */
    ondiscarded?: (note: string, accountId: string) => void;
    /** Nach jedem erfolgreichen Speichern in „Entwürfe“ (auch beim automatischen Speichern). */
    onsaved?: (accountId: string) => void;
    /** Editor füllt die ganze Fläche (Liste ausgeblendet). */
    maximized?: boolean;
    onmaximize?: () => void;
    /** In ein eigenes Fenster verschieben; bekommt den aktuellen Stand. */
    ondetach?: (state: ComposeInit) => Promise<boolean>;
    /** Überschrift, etwa „Antwort an Anna Müller“. */
    title?: string;
    /** Weitere Knöpfe ganz rechts in der Kopfzeile (Tagesspalte). */
    extra?: Snippet;
  } = $props();

  /** Aktueller Stand, um im eigenen Fenster genau hier weiterzuschreiben. */
  function snapshot(): ComposeInit {
    return {
      ...start, accountId, from, to, cc, bcc, subject, bodyHtml: editor.innerHTML,
      draftId: savedOnce ? draftId : null, replaceId, importance, unsaved: dirty,
      files: files.map(({ name, mime, data }) => ({ name, mime, data })),
    };
  }
  async function detach() {
    if (!ondetach) return;
    finished = detached = true;
    // Speichert gerade der Autosave, erst abwarten: Das neue Fenster muss die Fassung kennen,
    // sonst legt es einen zweiten Entwurf an.
    if (pendingSave) await pendingSave.catch(() => {});
    if (!(await ondetach(snapshot()))) finished = detached = false;
  }
  let detached = false;

  // Startwerte einmalig aus `init` übernehmen; danach gehört der Inhalt dem Formular.
  // svelte-ignore state_referenced_locally
  const start = $state.snapshot(init);
  // svelte-ignore state_referenced_locally
  let sender = $state(senderKey(start.accountId, aliasOf(accounts.find((a) => a.id === start.accountId), start.from)));
  const accountId = $derived(readSender(sender).accountId);
  const from = $derived(readSender(sender).from);
  const senders = $derived(senderOptions(accounts));
  let to = $state(start.to);
  let cc = $state(start.cc);
  let bcc = $state(start.bcc ?? "");
  let showBcc = $state(!!start.bcc);
  // Wichtigkeit wie in Outlook: hoch (rotes Ausrufezeichen) oder niedrig (blauer Pfeil).
  let importance = $state<Importance>(start.importance ?? "normal");
  function setImportance(v: Importance) {
    importance = importance === v ? "normal" : v;
    dirty = true;
  }
  // Kontaktauswahl, geöffnet über die Beschriftung An/Cc/Bcc.
  let picking = $state<"to" | "cc" | "bcc" | null>(null);
  // Vorschläge für die Empfängerfelder: Kontakte und bisher genutzte Adressen.
  let basePool = $state<Suggestion[]>([]);
  Promise.all([listContacts().catch(() => []), frequentAddresses(300).catch(() => [])]).then(([c, f]) => {
    basePool = [...c.map((x) => ({ name: x.name || null, email: x.email, count: 1000 })), ...f];
  });
  // Empfänger-Verlauf des gewählten Absenderkontos: diese Adressen kommen zuerst
  // und erscheinen schon ohne Eingabe. Wechselt das Konto, wechselt der Verlauf.
  let sentHistory = $state<{ name: string | null; email: string; count: number; last?: number }[]>([]);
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
  // svelte-ignore state_referenced_locally
  let dirty = $state(!!init.unsaved);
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
    speller?.later(0);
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
    trackMarked();
    const sel = getSelection();
    if (sel?.rangeCount && editor?.contains(sel.anchorNode)) lastRange = sel.getRangeAt(0).cloneRange();
  }
  $effect(() => {
    document.addEventListener("selectionchange", rememberRange);
    return () => document.removeEventListener("selectionchange", rememberRange);
  });
  function restoreRange() {
    editor.focus();
    if (lastRange) {
      getSelection()?.removeAllRanges();
      getSelection()?.addRange(lastRange);
    }
  }
  function styled(name: "fontName" | "fontSize" | "foreColor", value: string) {
    restoreRange();
    document.execCommand("styleWithCSS", false, "true");
    document.execCommand(name, false, value);
    dirty = true;
  }

  // Schriftfarbe: Knopf färbt mit der zuletzt gewählten Farbe, der Pfeil öffnet die Auswahl
  // mit 16 Standardfarben und einem Farbwähler für eigene Farben.
  let textColor = $state(TEXT_COLORS[4]);
  let pop = $state<"color" | "emoji" | "later" | "more" | "place" | null>(null);
  /** Vorbelegter Zeitpunkt für „Später senden“: der bisher geplante, sonst in einer Stunde. */
  const laterStart = () => new Date(Math.max(start.plannedFor ?? 0, Date.now() + 3600_000));
  function applyColor(c: string) {
    textColor = c;
    pop = null;
    styled("foreColor", c);
  }
  function closePops(e: MouseEvent) {
    if (pop && !(e.target as Element | null)?.closest?.(".popwrap") && !inFloating(e.target)) pop = null;
  }

  // Formatierungsleiste: über dem Text, darunter oder schwebend an der Markierung.
  const PLACE_ICONS = { top: PanelTop, bottom: PanelBottom, float: TextSelect };
  const PLACE_LABELS: Record<FormatBar, string> = { top: "Über dem Text", bottom: "Unter dem Text", float: "Schwebend am markierten Text" };
  function setPlace(p: FormatBar) {
    settings.formatBar = p;
    saveSettings();
    pop = null;
  }
  let floatBar = $state<HTMLDivElement>();
  /** Die markierte Stelle im Fenster; `null` = keine schwebende Leiste. */
  let marked = $state<{ left: number; right: number; top: number; bottom: number } | null>(null);
  let floatPos = $state<{ left: number; top: number } | null>(null);
  let selecting = false;
  /** Nach jeder Änderung der Markierung. Während des Ziehens mit der Maus bleibt die Leiste weg. */
  function trackMarked() {
    if (settings.formatBar !== "float" || selecting) return;
    const sel = getSelection();
    // Der Fokus steht gerade in der Leiste selbst (Link-Adresse, Farbe): stehen lassen.
    if (!sel?.rangeCount || !editor?.contains(sel.anchorNode)) return;
    if (pop === "color" || linkUrl !== null) return;
    if (sel.isCollapsed || !sel.toString().trim()) { marked = null; return; }
    const r = sel.getRangeAt(0).getBoundingClientRect(), box = editor.getBoundingClientRect();
    marked = r.bottom < box.top || r.top > box.bottom ? null
      : { left: Math.max(r.left, box.left), right: Math.min(r.right, box.right), top: Math.max(r.top, box.top), bottom: Math.min(r.bottom, box.bottom) };
  }
  $effect(() => {
    if (settings.formatBar !== "float") { marked = null; return; }
    if (!marked || !floatBar) { floatPos = null; return; }
    void linkUrl;
    floatPos = placeAbove(marked, floatBar.offsetWidth, floatBar.offsetHeight);
  });
  function floatOutside(e: MouseEvent) {
    const t = e.target as Element | null;
    if (marked && !editor.contains(t) && !inFloating(t)) { marked = null; linkUrl = null; }
  }
  function floatKeys(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key !== "Escape") return;
    e.preventDefault();
    if (pop) pop = null;
    else if (linkUrl !== null) linkUrl = null;
    else marked = null;
    restoreRange();
  }

  // Emojis: Gruppen und die zuletzt benutzten (lokal gemerkt).
  let recentEmoji = $state<string[]>(loadRecent());
  let emojiGroup = $state(loadRecent().length ? "recent" : EMOJI_GROUPS[0].id);
  const emojiList = $derived(emojiGroup === "recent" ? recentEmoji : (EMOJI_GROUPS.find((g) => g.id === emojiGroup)?.items ?? []));
  function insertEmoji(e: string) {
    restoreRange();
    document.execCommand("insertText", false, e);
    recentEmoji = pushRecent(recentEmoji, e);
    saveRecent(recentEmoji);
    dirty = true;
  }

  // Bilder direkt in die Mail: als data:-Adresse im Editor, beim Senden werden sie
  // eingebettete Teile (cid:). Sehr große Bilder lieber als Anhang schicken.
  const IMAGE_LIMIT = 5 * 1024 * 1024;
  const IMAGE_WIDTH = 640;
  let imagePicker: HTMLInputElement;
  async function insertImages(list: Iterable<File>) {
    for (const f of list) {
      if (!f.type.startsWith("image/")) continue;
      if (f.size > IMAGE_LIMIT) {
        error = `Das Bild „${f.name}“ ist ${formatSize(f.size)} groß. Bilder im Text dürfen höchstens 5 MB haben; größere bitte als Anhang senden.`;
        continue;
      }
      const url = `data:${f.type};base64,${toBase64(await f.arrayBuffer())}`;
      const img = document.createElement("img");
      img.src = url;
      img.alt = f.name;
      img.style.maxWidth = "100%";
      img.style.height = "auto";
      // Große Fotos nicht in voller Breite: andere Mailprogramme zeigen sonst Riesenbilder.
      await img.decode().catch(() => {});
      if (img.naturalWidth > IMAGE_WIDTH) img.width = IMAGE_WIDTH;
      restoreRange();
      const sel = getSelection();
      const range = sel?.rangeCount && editor.contains(sel.anchorNode) ? sel.getRangeAt(0) : null;
      if (range) {
        range.deleteContents();
        range.insertNode(img);
        range.setStartAfter(img);
        range.collapse(true);
        sel!.removeAllRanges();
        sel!.addRange(range);
      } else {
        editor.append(img);
      }
      dirty = true;
    }
    if (imagePicker) imagePicker.value = "";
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

  // Rechtschreibprüfung (spell.ts). Kann die WebView keine eigenen Markierungen zeichnen, prüft sie selbst.
  const ownSpell = canHighlight();
  let speller: SpellChecker | null = null;
  $effect(() => {
    if (!ownSpell || !settings.spellcheck) return;
    const s = new SpellChecker(editor, () => settings.dictionary);
    speller = s;
    s.later(0);
    return () => { s.stop(); speller = null; };
  });
  let spellMenu = $state<{ x: number; y: number; items: (MenuItem | "sep")[] } | null>(null);
  async function editorMenu(e: MouseEvent) {
    const hit = speller?.at(e.clientX, e.clientY);
    // Sonst bleibt das Menü der WebView mit Kopieren und Einfügen.
    if (!hit) return;
    e.preventDefault();
    const at = { x: e.clientX, y: e.clientY };
    const words = await spellSuggest(hit.word).catch(() => [] as string[]);
    const replace = (w: string) => {
      editor.focus();
      const sel = getSelection();
      sel?.removeAllRanges();
      sel?.addRange(hit.range);
      document.execCommand("insertText", false, w);
      dirty = true;
      speller?.later(0);
    };
    spellMenu = { ...at, items: [
      ...(words.length ? words.map((w) => ({ label: w, action: () => replace(w) })) : [{ label: "Keine Vorschläge", disabled: true, action: () => {} }]),
      "sep",
      { label: `„${hit.word}“ ins Wörterbuch`, action: () => {
        settings.dictionary = [...settings.dictionary, hit.word];
        saveSettings();
        speller?.later(0);
      } },
    ] };
  }

  /** Externe Bilder der Originalmail lädt der Editor nicht; ein Hinweis erklärt die Lücken. */
  // svelte-ignore state_referenced_locally
  let imagesHint = $state(hasBlockedImages(start.bodyHtml));

  // Kein window.prompt (in WebViews nicht überall verfügbar): kleines Eingabefeld in der Leiste.
  function startLink() {
    const sel = getSelection();
    savedRange = sel && sel.rangeCount && editor.contains(sel.anchorNode) ? sel.getRangeAt(0).cloneRange() : null;
    linkUrl = "https://";
  }

  function focusEnd(el: HTMLInputElement) {
    el.focus();
    el.setSelectionRange(el.value.length, el.value.length);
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
    // Ein kopiertes Bild (Bildschirmfoto) landet als Bild im Text.
    const images = Array.from(e.clipboardData?.files ?? []).filter((f) => f.type.startsWith("image/"));
    if (images.length && !e.clipboardData?.getData("text/plain")) {
      insertImages(images);
      return;
    }
    const text = e.clipboardData?.getData("text/plain") ?? "";
    document.execCommand("insertText", false, text);
  }

  function keys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key === "Enter") { later = null; send(); }
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      save();
    }
  }

  const isEmpty = () => !to.trim() && !cc.trim() && !bcc.trim() && !subject.trim() && !files.length
    && !!editor && !ownText(editor).trim() && ![...editor.querySelectorAll("img, table, .quote-head, blockquote")].some((e) => !e.closest("[data-signature]"));

  /** Laufendes Speichern, damit „Verwerfen“ darauf warten kann. */
  let pendingSave: Promise<void> | null = null;
  /** Als Entwurf auf dem Server ablegen (ersetzt die vorige Fassung). */
  function save(quiet = false): Promise<void> {
    if (saving || finished || !editor) return pendingSave ?? Promise.resolve();
    if (isEmpty()) {
      // Alles wieder gelöscht: Die früher gespeicherte Fassung nicht als leeren Entwurf liegen lassen.
      if (!savedOnce || !dirty) return Promise.resolve();
      pendingSave = dropSaved().finally(() => (pendingSave = null));
      return pendingSave;
    }
    pendingSave = saveNow(quiet).finally(() => (pendingSave = null));
    return pendingSave;
  }
  async function dropSaved(): Promise<void> {
    const account = savedAccount ?? accountId;
    saving = true;
    dirty = false;
    try {
      await discardDraft(account, draftId, replaceId);
      savedOnce = false;
      savedAccount = null;
      replaceId = null;
      savedAt = null;
      onsaved?.(account);
    } catch {
      dirty = true;
    } finally {
      saving = false;
    }
  }
  async function saveNow(quiet: boolean): Promise<void> {
    const { draft } = buildDraft(start, to, cc, bcc, subject, editor, files.map(({ name, mime, data }) => ({ name, mime, data })), importance, from);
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
      onsaved?.(account);
    } catch (e) {
      dirty = true;
      if (!quiet) error = `Entwurf nicht gespeichert: ${e}`;
    } finally {
      saving = false;
    }
  }

  // Beim Beenden der App: Entwurf speichern (siehe quit.ts).
  const unregister = registerComposer(() => save(true));
  onDestroy(unregister);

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
      const account = savedAccount ?? accountId;
      try {
        await discardDraft(account, draftId, replaceId);
        ondiscarded?.("Entwurf verworfen und aus „Entwürfe“ gelöscht.", account);
      } catch (e) {
        ondiscarded?.(`Entwurf konnte nicht entfernt werden: ${e}`, account);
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

  /** Geplanter Sendezeitpunkt („Später senden“); null = jetzt (mit „Senden rückgängig“). */
  let later: Date | null = null;
  function sendLater(d: Date) {
    if (d.getTime() <= Date.now() + 30_000) {
      error = "Der Zeitpunkt liegt nicht in der Zukunft.";
      return;
    }
    later = d;
    pop = null;
    send();
  }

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
    const { draft, bad } = buildDraft(start, to, cc, bcc, subject, editor, files.map(({ name, mime, data }) => ({ name, mime, data })), importance, from);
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
      // Speichert gerade der Autosave, erst abwarten: Sonst kennt das Senden die Fassung
      // noch nicht (beim ersten Speichern) oder sie landet erst nach dem Aufräumen auf dem
      // Server und bliebe in „Entwürfe“ liegen.
      if (pendingSave) await pendingSave.catch(() => {});
      // Absenderkonto nach dem Speichern gewechselt: Entwurf im alten Konto entfernen.
      if (savedAccount && savedAccount !== accountId) discardDraft(savedAccount, draftId, null).catch(() => {});
      // Ohne festen Zeitpunkt wartet die Mail die eingestellten Sekunden („Senden rückgängig“).
      const sendAt = later ? Math.floor(later.getTime() / 1000)
        : settings.undoSend > 0 ? Math.floor(Date.now() / 1000) + settings.undoSend : null;
      const id = await sendMessage(accountId, draft, savedOnce || replaceId ? draftId : null, replaceId, sendAt);
      sentOk = true;
      if (start.outbox) await removeOutbox(start.outbox.accountId, start.outbox.id).catch(() => {});
      onsent({ accountId, id, sendAt, later: !!later });
    } catch (e) {
      finished = false;
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onmousedown={(e) => { closePops(e); floatOutside(e); }} onmouseup={() => { if (selecting) { selecting = false; setTimeout(trackMarked); } }} onresize={trackMarked} onkeydown={(e) => { if (e.key === "Escape" && pop) { e.stopPropagation(); pop = null; } }} />

{#snippet textTools()}
    <button onclick={() => cmd("bold")} title="Fett (Strg+B)" aria-label="Fett"><Bold size={16} /></button>
    <button onclick={() => cmd("italic")} title="Kursiv (Strg+I)" aria-label="Kursiv"><Italic size={16} /></button>
    <button onclick={() => cmd("underline")} title="Unterstrichen (Strg+U)" aria-label="Unterstrichen"><Underline size={16} /></button>
    <button onclick={() => cmd("insertUnorderedList")} title="Aufzählung" aria-label="Aufzählung"><List size={16} /></button>
    <button onclick={() => cmd("insertOrderedList")} title="Nummerierung" aria-label="Nummerierung"><ListOrdered size={16} /></button>
    <Select class="fontsel plain" title="Schriftart" label="Schriftart" placeholder="Schriftart" action onchange={(v) => styled("fontName", v)}
      options={FONTS.map((f) => ({ ...f, font: f.value }))} />
    <Select class="sizesel plain" title="Schriftgröße (pt)" label="Schriftgröße" placeholder="Größe" action onchange={(v) => styled("fontSize", v)} options={SIZES} />
    <span class="popwrap">
      <span class="split">
        <button onclick={() => applyColor(textColor)} title="Schriftfarbe" aria-label="Schriftfarbe {textColor}">
          <span class="colorbtn"><Baseline size={16} /><span class="colorbar" style:background={textColor}></span></span></button>
        <button class="caret" class:on={pop === "color"} onclick={() => (pop = pop === "color" ? null : "color")} title="Farbe wählen" aria-label="Farbe wählen" aria-expanded={pop === "color"}><ChevronDown size={12} /></button>
      </span>
      {#if pop === "color"}
        <div class="pop colors" role="dialog" aria-label="Schriftfarbe">
          <div class="poptitle">Schriftfarbe</div>
          <div class="swatches">
            {#each TEXT_COLORS as c (c)}
              <button class="sw" class:on={c === textColor} style:background={c} title={c} aria-label="Farbe {c}" onmousedown={(e) => e.preventDefault()} onclick={() => applyColor(c)}></button>
            {/each}
          </div>
          <div class="custom">
            <span class="rainbow"></span> Eigene Farbe …
            <ColorPicker label="Eigene Schriftfarbe" value={textColor} onchange={applyColor} />
            <span class="hex">{textColor.toUpperCase()}</span>
          </div>
        </div>
      {/if}
    </span>
    {#if linkUrl === null}
      <button onclick={startLink} title="Link einfügen" aria-label="Link einfügen"><Link size={16} /></button>
    {:else}
      <form class="linkform" onsubmit={applyLink}>
        <input bind:value={linkUrl} use:focusEnd aria-label="Link-Adresse" />
        <button type="submit">OK</button>
        <button type="button" onclick={() => (linkUrl = null)} aria-label="Abbrechen"><X size={14} /></button>
      </form>
    {/if}
    <button onclick={() => cmd("removeFormat")} title="Formatierung entfernen" aria-label="Formatierung entfernen"><RemoveFormatting size={16} /></button>
{/snippet}
{#snippet insertTools()}
    <button onclick={() => imagePicker.click()} title="Bild in die Mail einfügen" aria-label="Bild einfügen"><ImageIcon size={16} /></button>
    <span class="popwrap end">
      <button class:on={pop === "emoji"} onclick={() => (pop = pop === "emoji" ? null : "emoji")} title="Emoji einfügen" aria-label="Emoji einfügen" aria-expanded={pop === "emoji"}><Smile size={16} /></button>
      {#if pop === "emoji"}
        <div class="pop emojis" role="dialog" aria-label="Emoji einfügen">
          <div class="tabs" role="tablist">
            <button role="tab" class:on={emojiGroup === "recent"} aria-selected={emojiGroup === "recent"} title="Zuletzt benutzt" onclick={() => (emojiGroup = "recent")}><Clock size={15} /></button>
            {#each EMOJI_GROUPS as g (g.id)}
              <button role="tab" class:on={emojiGroup === g.id} aria-selected={emojiGroup === g.id} title={g.label} onclick={() => (emojiGroup = g.id)}>{g.icon}</button>
            {/each}
          </div>
          <div class="poptitle">{emojiGroup === "recent" ? "Zuletzt benutzt" : EMOJI_GROUPS.find((g) => g.id === emojiGroup)?.label}</div>
          <div class="emojigrid">
            {#each emojiList as e, i (i + e)}
              <button onmousedown={(ev) => ev.preventDefault()} onclick={() => insertEmoji(e)} aria-label={e}>{e}</button>
            {:else}
              <p class="none">Noch keine benutzt.</p>
            {/each}
          </div>
        </div>
      {/if}
    </span>
    <button onclick={() => picker.click()} title="Datei anhängen" aria-label="Datei anhängen"><Paperclip size={16} /></button>
    <span class="popwrap end">
      {#snippet placeIcon(p: FormatBar)}{@const Icon = PLACE_ICONS[p]}<Icon size={16} />{/snippet}
      <button class:on={pop === "place"} onclick={() => (pop = pop === "place" ? null : "place")} title="Platz der Formatierungsleiste" aria-label="Platz der Formatierungsleiste" aria-haspopup="menu" aria-expanded={pop === "place"}>{@render placeIcon(settings.formatBar)}</button>
      {#if pop === "place"}
        <div class="pop more place" role="menu" aria-label="Platz der Formatierungsleiste">
          <div class="poptitle">Formatierungsleiste</div>
          {#each FORMAT_BARS as b (b.id)}
            <button role="menuitemradio" aria-checked={settings.formatBar === b.id} onclick={() => setPlace(b.id)}>{@render placeIcon(b.id)}<span>{PLACE_LABELS[b.id]}</span>{#if settings.formatBar === b.id}<Check size={16} />{/if}</button>
          {/each}
        </div>
      {/if}
    </span>
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="composer" aria-label="Neue Nachricht" onkeydown={keys} oninput={() => { dirty = true; checkAttach(); speller?.later(); }}>
  <div class="bar">
    <h1 class="el">{title}</h1>
    <span class="state" role="status">{#if saving}Speichert …{:else if savedAt}<span title="Wird beim Schreiben automatisch gespeichert">Entwurf gespeichert {savedAt.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" })}</span>{/if}</span>
    <button class="btn ghost" onclick={discard} disabled={busy} title="Entwurf verwerfen und aus „Entwürfe“ löschen"><Trash2 size={16} /> Verwerfen</button>
    <span class="popwrap">
      <span class="btnsplit">
        <button class="btn primary" onclick={() => { later = null; send(); }} disabled={busy} title="Senden (Strg+Enter)"><SendIcon size={17} /> {busy ? "Wird gesendet …" : "Senden"}</button>
        <button class="btn primary" disabled={busy} aria-label="Später senden" title="Später senden" aria-expanded={pop === "later"}
          onclick={() => (pop = pop === "later" ? null : "later")}><ChevronDown size={15} /></button>
      </span>
      {#if pop === "later"}
        <div class="pop later" role="dialog" aria-label="Später senden">
          <div class="poptitle">Später senden</div>
          <SchedulePicker start={laterStart()} onpick={sendLater} hint="Die Mail wartet im Postausgang und geht zu diesem Zeitpunkt raus, sobald Briefkarsten läuft." />
        </div>
      {/if}
    </span>
    <span class="popwrap">
      <button class="ib" class:on={pop === "more"} onclick={() => (pop = pop === "more" ? null : "more")} title="Mehr" aria-label="Mehr" aria-haspopup="menu" aria-expanded={pop === "more"}><Ellipsis size={18} /></button>
      {#if pop === "more"}
        <div class="pop more" role="menu" aria-label="Mehr">
          <button role="menuitemcheckbox" aria-checked={importance === "high"} onclick={() => { setImportance("high"); pop = null; }}><span class="hi"><CircleAlert size={17} /></span><span>Wichtigkeit hoch</span>{#if importance === "high"}<Check size={16} />{/if}</button>
          <button role="menuitemcheckbox" aria-checked={importance === "low"} onclick={() => { setImportance("low"); pop = null; }}><span class="lo"><ArrowDown size={17} /></span><span>Wichtigkeit niedrig</span>{#if importance === "low"}<Check size={16} />{/if}</button>
          <hr />
          <button role="menuitem" onclick={() => { pop = null; void save(); }} disabled={busy || saving}><Save size={17} /><span>Als Entwurf speichern</span><kbd>Strg+S</kbd></button>
          {#if onmaximize}<button role="menuitem" onclick={() => { pop = null; onmaximize(); }}>{#if maximized}<Minimize2 size={17} /><span>Verkleinern</span>{:else}<Maximize2 size={17} /><span>Maximieren</span>{/if}</button>{/if}
          {#if ondetach}<button role="menuitem" onclick={() => { pop = null; void detach(); }} disabled={busy}><ExternalLink size={17} /><span>In eigenem Fenster öffnen</span></button>{/if}
        </div>
      {/if}
    </span>
    {@render extra?.()}
  </div>

  {#if error}<div class="error" role="alert">{error}</div>{/if}

  <div class="fields">
    {#if senders.length > 1}
      <label for="compose-from">Von</label>
      <Select id="compose-from" class="plain" bind:value={sender} onchange={() => (dirty = true)} options={senders} />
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
    <div class="with-toggle">
      <input id="compose-subject" bind:value={subject} />
      {#if importance !== "normal"}<button class="impchip" class:high={importance === "high"} title="Wichtigkeit wieder normal" onclick={() => setImportance(importance as "high" | "low")}>{importance === "high" ? "Wichtig" : "Unwichtig"} <X size={12} /></button>{/if}
    </div>
  </div>

  {#if settings.formatBar === "top"}
    <div class="fmt top" role="toolbar" aria-label="Formatierung">{@render textTools()}<span class="fmtsep"></span>{@render insertTools()}</div>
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

  {#if imagesHint}
    <div class="attachhint info" role="status">
      <ImageIcon size={15} />
      <span class="msg">Externe Bilder der Originalmail sind hier nicht geladen, sie gehen aber mit.</span>
      <span class="acts"><button onclick={() => (imagesHint = false)} title="Hinweis ausblenden" aria-label="Hinweis ausblenden"><X size={14} /></button></span>
    </div>
  {/if}

  <div class="editor" ondragover={(e) => e.dataTransfer?.types.includes("Files") && e.preventDefault()} ondrop={drop} bind:this={editor} contenteditable="true" role="textbox" aria-multiline="true"
    aria-label="Nachrichtentext" tabindex="0" onscroll={trackMarked} onmousedown={(e) => { if (e.button === 0) { selecting = true; marked = null; } }} onpaste={paste} oncontextmenu={editorMenu} onblur={() => speller?.later()}
    spellcheck={!ownSpell && settings.spellcheck}></div>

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

  {#if settings.formatBar !== "top"}
    <div class="fmt" class:small={settings.formatBar === "float"} role="toolbar" aria-label={settings.formatBar === "float" ? "Einfügen" : "Formatierung"}>
      {#if settings.formatBar === "bottom"}{@render textTools()}<span class="fmtsep"></span>{/if}
      {@render insertTools()}
    </div>
  {/if}
  <input bind:this={imagePicker} type="file" accept="image/*" multiple hidden onchange={(e) => insertImages(Array.from(e.currentTarget.files ?? []))} />
  <input bind:this={picker} type="file" multiple hidden onchange={(e) => addFiles(e.currentTarget.files)} />
</section>

{#if marked}
  <!-- Ein Klick auf einen Knopf darf dem Text die Markierung nicht nehmen. -->
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="fmt fmtfloat" class:down={(floatPos?.top ?? 0) < 250} role="toolbar" aria-label="Formatierung" bind:this={floatBar} use:portal onkeydown={floatKeys}
    onmousedown={(e) => { if (!(e.target as Element).closest("input")) e.preventDefault(); }}
    style:left="{floatPos?.left ?? 0}px" style:top="{floatPos?.top ?? 0}px" style:visibility={floatPos ? null : "hidden"}>
    {@render textTools()}
  </div>
{/if}

{#if spellMenu}
  <!-- Ans Ende der Seite: Der Lesebereich ist ein eigener Bezugsrahmen und schnitte das Menü ab. -->
  <div use:portal><ContextMenu {...spellMenu} onclose={() => (spellMenu = null)} /></div>
{/if}

{#if picking}
  <ContactPicker field={picking} current={{ to, cc, bcc }} onpick={picked} onclose={() => (picking = null)} />
{/if}

<style>
  .files { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px 22px; }
  .file { display: inline-flex; align-items: center; gap: 6px; padding: 6px 6px 6px 8px; background: var(--soft); border-radius: var(--r-md); font-size: var(--fs-md); }
  .file .size { color: var(--muted); font-size: var(--fs-sm); }
  .file button { display: flex; padding: 2px; border-radius: var(--r-sm); color: var(--muted); }
  .file button:hover { background: var(--hover); color: var(--text); }
  .file .fname { display: inline-flex; align-items: center; gap: 6px; color: var(--text); border-radius: var(--r-sm); padding: 1px 4px; }
  .savedfile { color: var(--muted); font-size: var(--fs-md); align-self: center; }
  .fmt { position: relative; display: flex; align-items: center; gap: 2px; margin: 0 14px 14px; padding: 5px 8px; border-radius: 14px; background: var(--soft); flex-wrap: wrap; }
  .fmt.top { margin: 10px 14px 0; }
  .fmtsep { width: 1px; height: 20px; margin: 0 4px; background: var(--border); }
  .fmt.fmtfloat { position: fixed; z-index: 60; width: max-content; max-width: calc(100vw - 16px); margin: 0; background: var(--pane); box-shadow: var(--shadow-pop); }
  .fmt button { display: inline-flex; align-items: center; gap: 6px; padding: 7px 6px; border-radius: var(--r-md); }
  .fmt button:hover { background: var(--hover); }
  .fmt :global(.fontsel) { width: 106px; }
  .fmt :global(.sizesel) { width: 92px; }
  .popwrap { position: relative; display: inline-flex; }
  .split { display: inline-flex; align-items: center; }
  .fmt .split button:first-child { padding-right: 3px; border-radius: 6px 0 0 6px; }
  .fmt .split .caret { padding: 7px 3px; border-radius: 0 6px 6px 0; color: var(--muted); }
  .fmt button.on { background: var(--hover); }
  .colorbtn { display: inline-flex; flex-direction: column; align-items: center; gap: 0; }
  .colorbar { width: 16px; height: 4px; border-radius: var(--r-xs); margin-top: -2px; border: 1px solid rgb(0 0 0 / 0.12); }
  .pop {
    position: absolute; z-index: 30; top: calc(100% + 6px); right: 0; padding: 10px;
    background: var(--pane); border-radius: var(--r-xl); box-shadow: var(--shadow-pop);
  }
  /* Unter dem Text öffnen sich die Fenster der Leiste nach oben, darüber nach unten. */
  .fmt .pop { top: auto; bottom: calc(100% + 8px); right: auto; left: 50%; transform: translateX(-50%); animation: none; }
  /* Fenster der hinteren Knöpfe schließen mit der Leiste ab, sonst ragten sie über den Rand. */
  .fmt .end { position: static; }
  .fmt .end .pop { left: auto; right: 0; transform: none; }
  .fmt.small .end .pop { left: 0; right: auto; }
  .fmt.top .pop, .fmtfloat.down .pop { bottom: auto; top: calc(100% + 8px); }
  @container (max-width: 620px) {
    /* Wenig Platz: Fenster mittig über der Leiste statt über ihrem Knopf, damit nichts abgeschnitten wird. */
    .fmt .popwrap { position: static; }
  }
  .poptitle { font-size: var(--fs-sm); font-weight: 600; color: var(--muted); margin: 0 0 8px; }
  .colors { width: 216px; }
  .swatches { display: grid; grid-template-columns: repeat(8, 1fr); gap: 6px; }
  .fmt .sw { width: 20px; height: 20px; padding: 0; border-radius: var(--r-md); border: 1px solid rgb(0 0 0 / 0.18); }
  .fmt .sw:hover { transform: scale(1.12); background-blend-mode: normal; }
  .fmt .sw.on { outline: 2px solid var(--accent); outline-offset: 2px; }
  .custom { display: flex; align-items: center; gap: 8px; margin-top: 10px; padding-top: 10px; border-top: 1px solid var(--border); font-size: var(--fs-md); cursor: pointer; position: relative; }
  .rainbow { width: 22px; height: 22px; border-radius: 50%; background: conic-gradient(red, yellow, lime, cyan, blue, magenta, red); border: 1px solid rgb(0 0 0 / 0.15); }
  .hex { margin-left: auto; font-family: ui-monospace, monospace; font-size: var(--fs-sm); color: var(--muted); }
  .emojis { width: 316px; }
  .tabs { display: flex; gap: 2px; margin-bottom: 8px; padding-bottom: 6px; border-bottom: 1px solid var(--border); }
  .fmt .tabs button { padding: 3px 5px; font-size: var(--fs-lg); line-height: 1; }
  .emojigrid { display: grid; grid-template-columns: repeat(8, 1fr); gap: 2px; max-height: 220px; overflow-y: auto; }
  .fmt .emojigrid button { justify-content: center; padding: 3px; font-size: var(--fs-xl); line-height: 1.2; }
  .none { grid-column: 1 / -1; margin: 6px 0; font-size: var(--fs-md); color: var(--muted); }
  .editor :global(img) { max-width: 100%; height: auto; }
  .toobig { color: var(--danger); font-size: var(--fs-md); align-self: center; }
  .composer { display: flex; flex-direction: column; height: 100%; min-height: 0; }
  .bar { flex: none; display: flex; align-items: center; gap: 6px; padding: 14px 14px 8px 22px; }
  .bar h1 { flex: 0 1 auto; margin: 0; font-size: var(--fs-xl); font-weight: 700; letter-spacing: -0.01em; line-height: 1.3; }
  .bar .state { flex: 1; min-width: 0; margin: 0 8px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); font-size: var(--fs-sm); }
  @container (max-width: 520px) {
    .bar { padding-left: 16px; }
    .bar h1 { flex: 1; font-size: var(--fs-lg); }
    .bar .state { display: none; }
  }
  .pop.more { width: 260px; padding: 6px; }
  .more button { display: flex; align-items: center; gap: 10px; width: 100%; padding: 8px 10px; border-radius: var(--r-md); }
  .more button > span:not(.hi, .lo) { flex: 1; }
  .more button:hover:not(:disabled) { background: var(--hover); }
  .more hr { margin: 6px 10px; border: 0; border-top: 1px solid var(--border); }
  .more kbd { font: inherit; font-size: var(--fs-sm); color: var(--muted); }
  .hi { display: flex; color: var(--danger); }
  .lo { display: flex; color: var(--info); }
  .impchip { flex: none; display: inline-flex; align-items: center; gap: 5px; padding: 3px 9px; border-radius: var(--r-pill); background: var(--soft); font-size: var(--fs-sm); font-weight: 600; color: var(--info); }
  .impchip.high { color: var(--danger); }
  .pop.place { width: 300px; }
  .place .poptitle { margin: 6px 10px; }
  .fmt .more button { gap: 10px; padding: 8px 10px; }
  .pop.later { width: 300px; }
  .bar .state { color: var(--muted); font-size: var(--fs-sm); margin: 0 6px; white-space: nowrap; }
  button:disabled { opacity: 0.6; cursor: default; }
  .fields { display: grid; flex: none; grid-template-columns: 62px minmax(0, 1fr); align-items: center; padding: 0 22px; }
  /* Jede Zeile bekommt eine feine Linie, von der Beschriftung bis zum Rand. */
  .fields > :global(*) { min-height: 42px; border-bottom: 1px solid var(--border); }
  .fields label { color: var(--muted); font-size: var(--fs-md); }
  .fields label, .fields .who { display: flex; align-items: center; align-self: stretch; padding: 0; font-size: var(--fs-md); color: var(--muted); }
  .fields .who:hover { color: var(--accent); text-decoration: underline; }
  .fields input {
    font: inherit; color: var(--text); background: transparent; padding: 5px 2px; border: 0; min-width: 0; width: 100%;
  }
  .fields :global(.select) { min-height: 42px; padding-left: 2px; border-radius: 0; border-bottom-color: var(--border); }
  .fields input:focus { outline: none; }
  .linkform { display: flex; gap: 4px; }
  .linkform input { font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: var(--r-sm); padding: 3px 6px; width: 220px; }
  .with-toggle > :global(:first-child) { flex: 1; min-width: 0; }
  .with-toggle { display: flex; gap: 8px; align-items: center; }
  .link { color: var(--accent); font-size: var(--fs-md); }
  .editor { flex: 1; overflow-y: auto; padding: 18px 22px; line-height: 1.55; outline: none; }
  .editor :global(blockquote) { margin: 0 0 0 4px; padding-left: 10px; border-left: 2px solid var(--border); color: var(--muted); }
  .editor :global(.quote-head) { font-size: var(--fs-md); margin: 8px 0; }
  /* Die Originalmail bringt eigene Farben für weißen Grund mit, auch im dunklen Modus. „contain“
     hält ihre Gestaltung in diesem Kasten. */
  .editor :global(.quote-original) { contain: content; overflow-x: auto; color-scheme: light; background: #ffffff; color: #1b1b1b; border-radius: var(--r-md); }
  :global([data-theme="dark"]) .editor :global(.quote-original) { padding: 14px 16px; }
  .editor :global(.quote-original *) { box-sizing: content-box; }
  .editor :global(.quote-original blockquote) { color: inherit; }
  .editor :global(.quote-original a) { color: #0b57d0; }
  @container (max-width: 420px) { .bar h1 { display: none; } .bar .state { flex: 1; } }
  .editor :global(hr) { border: 0; border-top: 1px solid var(--border); }
  .attachhint {
    display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin: 10px 14px 0; padding: 8px 12px; border-radius: 14px; font-size: var(--fs-md);
    background: color-mix(in srgb, #f7c948 22%, var(--pane));
  }
  .attachhint.info { background: var(--soft); }
  .attachhint .msg { flex: 1; min-width: 160px; }
  .attachhint .acts { display: flex; gap: 6px; flex-wrap: nowrap; }
  .attachhint button { padding: 3px 10px; border-radius: var(--r-md); border: 1px solid color-mix(in srgb, var(--text) 20%, transparent); }
  .attachhint button:hover { background: var(--hover); }
  .attachhint.ask { background: color-mix(in srgb, #f7c948 38%, var(--pane)); }
  .attachhint .go { background: var(--primary); color: var(--on-primary); border-color: transparent; }
  .attachhint .go:hover { background: var(--primary); filter: brightness(1.1); }
  .error { margin: 0 14px 8px; background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
</style>
