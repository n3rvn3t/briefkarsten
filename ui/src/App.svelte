<script lang="ts">
  import { tick, untrack } from "svelte";
  import { takeOverSource, takeOverText } from "./lib/takeover";
  import { adoptTestSettings, mergeOldSettings } from "./lib/oldsettings";
  import SearchBox from "./lib/SearchBox.svelte";
  import { isSearchKey } from "./lib/shortcuts";
  import { BLOCK, averageItemHeight, blockOffset, chunk, visibleWindow } from "./lib/vlist";
  import type { Command } from "./lib/palette";
  import Minigame from "./lib/Minigame.svelte";
  import { secretWatcher } from "./lib/minigame";
  import AccountDialog from "./lib/AccountDialog.svelte";
  import SecretsDialog from "./lib/SecretsDialog.svelte";
  import Avatar from "./lib/Avatar.svelte";
  import Composer from "./lib/Composer.svelte";
  import { initCompose, initFromDraft, parseAddresses, type ComposeInit, type ComposeMode } from "./lib/compose";
  import { isRisky } from "./lib/attachments";
  import SettingsView from "./lib/SettingsView.svelte";
  import Popover from "./lib/Popover.svelte";
  import ColumnList from "./lib/ColumnList.svelte";
  import TableHead from "./lib/TableHead.svelte";
  import DayColumn from "./lib/DayColumn.svelte";
  import { gridTemplate, minTableWidth, showsTable, visibleColumns, type ColumnId } from "./lib/columns";
  import Pencil from "@lucide/svelte/icons/pencil";
  import PanelLeft from "@lucide/svelte/icons/panel-left";
  import PanelRight from "@lucide/svelte/icons/panel-right";
  import LayoutPanelLeft from "@lucide/svelte/icons/layout-panel-left";
  import SettingsIcon from "@lucide/svelte/icons/settings";
  import MenuIcon from "@lucide/svelte/icons/menu";
  import Power from "@lucide/svelte/icons/power";
  import ArrowDownUp from "@lucide/svelte/icons/arrow-down-up";
  import TitleBar from "./lib/TitleBar.svelte";
  import Ellipsis from "@lucide/svelte/icons/ellipsis";
  import QuitDialog from "./lib/QuitDialog.svelte";
  import { detachedComposers, openComposerCount, quitQuestion, saveDetached, saveOpenComposers } from "./lib/quit";
  import UpdateBar from "./lib/UpdateBar.svelte";
  import SyncStatus from "./lib/SyncStatus.svelte";
  import { onSync, onError as onSyncError, onOnline, noticeFor, type AcctSync, type LoadProgress, type SyncError } from "./lib/syncstatus";
  import Splitter from "./lib/Splitter.svelte";
  import { arrange, autoRoot, collapseTree, decodeUtf7, moveFolder, orderFolders, ROLE_NAMES, siblingAt, siblings, withOutbox, type FolderView, type TreeRow } from "./lib/folders";
  import { DEFAULTS, replaceSettings,
    accountTint, ACCENTS, ACTIONS, applyAppearance, folderColor, folderCountMode, folderHidden, initHiddenFolders, moveFolderSettings, save,
    setActiveAccount, setFolderColor, setFolderCountMode, setFolderHidden, settings, type Accent, type ActionId, type ReadingPane,
    setFolderOrder, setOutboxHidden,
  } from "./lib/settings.svelte";
  import * as api from "./lib/api";
  import UserX from "@lucide/svelte/icons/user-x";
  import MailX from "@lucide/svelte/icons/mail-x";
  import Reply from "@lucide/svelte/icons/reply";
  import ReplyAll from "@lucide/svelte/icons/reply-all";
  import Forward from "@lucide/svelte/icons/forward";
  import Search from "@lucide/svelte/icons/search";
  import { SeenOnLeave } from "./lib/seen";
  import { SORT_OPTIONS, defaultAsc, directionLabels, groupMessages, sortMessages, threadMessages, type SortBy, QUICK_FILTERS, quickFilter, categoryFilter, type QuickFilter } from "./lib/sort";
  import Inbox from "@lucide/svelte/icons/inbox";
  import FilePen from "@lucide/svelte/icons/file-pen";
  import Send from "@lucide/svelte/icons/send";
  import Archive from "@lucide/svelte/icons/archive";
  import Ban from "@lucide/svelte/icons/ban";
  import Trash from "@lucide/svelte/icons/trash";
  import FolderIcon from "@lucide/svelte/icons/folder";
  import Paperclip from "@lucide/svelte/icons/paperclip";
  import ArrowDown from "@lucide/svelte/icons/arrow-down";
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
  import MailCheck from "@lucide/svelte/icons/mail-check";
  import Hash from "@lucide/svelte/icons/hash";
  import Eye from "@lucide/svelte/icons/eye";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import { checkLink } from "./lib/linkcheck";
  import { ADVISORY, checkable, THREAT_TEXT, verdict } from "./lib/safebrowsing";
  import BrushCleaning from "@lucide/svelte/icons/brush-cleaning";
  import ContextMenu, { type MenuItem } from "./lib/ContextMenu.svelte";
  import FolderPicker from "./lib/FolderPicker.svelte";
  import PromptDialog from "./lib/PromptDialog.svelte";
  import SourceDialog from "./lib/SourceDialog.svelte";
  import CodeXml from "@lucide/svelte/icons/code-xml";
  import PstImportDialog from "./lib/PstImportDialog.svelte";
  import OutboxIcon from "@lucide/svelte/icons/clock-arrow-up";
  import ListFilterIcon from "@lucide/svelte/icons/list-filter";
  import AlarmClock from "@lucide/svelte/icons/alarm-clock";
  import { replyReminderOptions, snoozeOptions } from "./lib/snooze";
  import { matches, parseQuery, withLoaded } from "./lib/search";
  import { imagesTrusted, MAIL_ZOOM, signsReplies, trustImages } from "./lib/settings.svelte";
  import { groupOf, menuConf, menuDef, type MenuId } from "./lib/menus";
  import Minus from "@lucide/svelte/icons/minus";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import { fly } from "svelte/transition";
  import Plus from "@lucide/svelte/icons/plus";
  import FlagOff from "@lucide/svelte/icons/flag-off";
  import FolderInput from "@lucide/svelte/icons/folder-input";
  import Copy from "@lucide/svelte/icons/copy";
  import ContactsIcon from "@lucide/svelte/icons/contact-round";
  import ContactsView from "./lib/ContactsView.svelte";
  import CalendarView from "./lib/CalendarView.svelte";
  import CalendarIcon from "@lucide/svelte/icons/calendar-days";
  import CalendarCheck from "@lucide/svelte/icons/calendar-check";
  import { describe as describeEvent } from "./lib/calendar";
  import SquareCheck from "@lucide/svelte/icons/square-check";
  import Square from "@lucide/svelte/icons/square";
  import Layers from "@lucide/svelte/icons/layers";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import Check from "@lucide/svelte/icons/check";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Palette from "@lucide/svelte/icons/palette";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import FileUp from "@lucide/svelte/icons/file-up";
  import FolderPen from "@lucide/svelte/icons/folder-pen";
  import FolderTree from "@lucide/svelte/icons/folder-tree";
  import FolderX from "@lucide/svelte/icons/folder-x";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import ShieldAlert from "@lucide/svelte/icons/shield-alert";
  import Printer from "@lucide/svelte/icons/printer";
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import { mailKey, toggleLight } from "./lib/mailtheme";
  import { printMessage } from "./lib/print";
  import { categoriesOf, hasCategory, type Category } from "./lib/categories";
  import Tag from "@lucide/svelte/icons/tag";
  import { noticeDuration } from "./lib/notice";
  import { listDate, mailDate, sendTime } from "./lib/dates";
  import SchedulePicker from "./lib/SchedulePicker.svelte";
  import type { Account, CalEvent, Folder, FolderRole, Message, MessageSummary, Status, Unsubscribe } from "./lib/types";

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
  // „Alle Posteingänge“: die Posteingänge aller Konten in einer Liste.
  let unified = $state(false);
  let editAccount = $state<Account | null>(null);
  let open = $state<Message | null>(null);
  let loadingMessage = $state(false);
  // Platzhalter erst zeigen, wenn das Laden spürbar dauert; sonst flackert es bei jedem Klick.
  let slowMessage = $state(false);
  $effect(() => {
    if (!loadingMessage) { slowMessage = false; return; }
    const t = setTimeout(() => (slowMessage = true), 150);
    return () => clearTimeout(t);
  });
  /** Ordner wird gelesen, die Liste ist noch leer. */
  let loadingList = $state(false);
  let loadTurn = 0;
  async function fillList() {
    const n = ++loadTurn;
    loadingList = true;
    await loadMessages().catch(show);
    if (n === loadTurn) loadingList = false;
  }
  let filter = $state("");
  let notice = $state<string | null>(null);
  // Statusmeldungen erscheinen oben rechts und verschwinden nach ein paar Sekunden von selbst
  // (beim Überfahren mit der Maus bleiben sie stehen).
  let noticeTimer: ReturnType<typeof setTimeout> | undefined;
  function holdNotice(ms: number) {
    clearTimeout(noticeTimer);
    const n = notice;
    if (n) noticeTimer = setTimeout(() => { if (notice === n) notice = null; }, ms);
  }
  $effect(() => { if (notice) holdNotice(noticeDuration(notice)); else clearTimeout(noticeTimer); });
  // Kurze Meldung unten nach Verschieben, Archivieren, Junk und Löschen, mit „Rückgängig“.
  let toast = $state<{ text: string; undo: api.UndoMove[]; id: number; action?: { label: string; run: () => void } } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  function report(text: string, moved: api.Moved | api.Moved[] | null) {
    clearTimeout(toastTimer);
    const id = Date.now();
    const list = moved === null ? [] : Array.isArray(moved) ? moved : [moved];
    toast = { text, undo: list.flatMap((m) => (m.undo ? [m.undo] : [])), id };
    toastTimer = setTimeout(() => { if (toast?.id === id) toast = null; }, 8000);
  }
  async function undoLast() {
    const list = toast?.undo ?? [];
    if (!list.length) return;
    clearTimeout(toastTimer);
    toast = { text: "Wird zurückgeholt …", undo: [], id: Date.now() };
    try {
      // Rückwärts, damit die Reihenfolge wie vorher wird.
      for (const u of [...list].reverse()) await api.undoMove(u);
      const touched = new Map<string, api.UndoMove>();
      for (const u of list) touched.set(`${u.account_id}\u0000${u.folder}`, u);
      for (const u of touched.values()) await api.syncFolder(u.account_id, u.folder).catch(() => {});
      for (const a of new Set(list.map((u) => u.account_id))) await loadFolders(a);
      await loadMessages();
      const u = list[0];
      report(list.length > 1 ? `${list.length} Nachrichten zurückgeholt.` : `Zurück in „${folderName(u.account_id, u.folder)}“.`, null);
    } catch (e) {
      toast = null;
      show(e);
    }
  }

  let showDialog = $state(false);
  let searchField: HTMLInputElement | undefined = $state();
  let syncing = $state(false);
  let compose = $state<ComposeInit | null>(null);
  // PST-Import: Dialog offen (mit vorgewähltem Konto) und laufende Importe.
  let pstDialog = $state<{ account?: string } | null>(null);
  let pstRunning = $state(0);

  async function startPstImport(accountId: string, file: api.PstChosen) {
    pstDialog = null;
    pstRunning++;
    notice = `Import von „${file.name}“ läuft. Den Fortschritt zeigt die Statuszeile unten in der Ordnerleiste.`;
    try {
      const r = await api.importPst(accountId);
      const where = folderName(accountId, r.folder);
      notice = r.failed
        ? `${r.imported.toLocaleString("de-DE")} Mails nach „${where}“ importiert, ${r.failed.toLocaleString("de-DE")} nicht möglich${r.error ? ` (${r.error})` : ""}.`
        : `${r.imported.toLocaleString("de-DE")} Mails nach „${where}“ importiert.`;
      await loadFolders(accountId);
    } catch (e) {
      show(e);
    } finally {
      pstRunning--;
    }
  }
  let game = $state(false);
  const secret = secretWatcher(() => (game = true));
  let composeKey = $state(0);
  let settingsTab = $state<"general" | "appearance" | "menus" | "privacy" | "accounts" | "rules" | "categories" | null>(null);
  // Vollansicht: Nachricht oder Editor über Liste und Lesebereich.
  let fullView = $state(false);

  applyAppearance();
  // Rechts neben der Liste braucht der Lesebereich Platz. In schmalen Fenstern öffnet sich die
  // Mail stattdessen über der Liste, ohne die Einstellung zu ändern.
  let stageW = $state(1200);
  let winW = $state(window.innerWidth);
  const NARROW = 1020;
  const pane = $derived<ReadingPane>(settings.readingPane === "right" && stageW < 720 ? "off" : settings.readingPane);
  const paneOff = $derived(pane === "off");
  // Wird das Fenster beim Lesen oder Schreiben zu schmal, bleibt die Mail offen im Vordergrund.
  // Wird es wieder breiter, kehrt sie in den Lesebereich zurück.
  $effect(() => { const off = paneOff; untrack(() => { if (!off) fullView = false; else if (compose || (open && settings.readingPane !== "off")) fullView = true; }); });
  /** Breite der Liste neben dem Lesebereich; lässt ihm immer mindestens 400 Pixel. */
  const listW = $derived(Math.max(260, Math.min(settings.listWidth, stageW - 400)));

  // Bereich: Mail oder Kontakte (unten in der Ordnerleiste umschaltbar).
  let view = $state<"mail" | "contacts" | "calendar">("mail");

  /** Kalender, Kontakte oder Einstellungen liegen über der Mailansicht. */
  const covered = $derived(view !== "mail" || !!settingsTab);
  function showView(v: typeof view) {
    settingsTab = null;
    view = v;
  }

  /** Überschrift des Editors: „Antwort an Anna Müller“ statt nur „Neue Mail“. */
  function composeTitle(c: ComposeInit): string {
    if (/^\s*(wg|fwd?):/i.test(c.subject)) return "Weiterleitung";
    if (!c.inReplyTo) return "Neue Mail";
    const { ok } = parseAddresses(c.to);
    return ok.length ? `Antwort an ${ok[0].name ?? ok[0].email}${ok.length > 1 ? ` und ${ok.length - 1} weitere` : ""}` : "Antwort";
  }

  /** Termin aus einer Einladung in den Kalender übernehmen. */
  async function takeInvite(ev: CalEvent) {
    try {
      ev.id = await api.saveEvent({ ...$state.snapshot(ev), id: 0 });
      notice = `„${ev.title}“ steht jetzt im Kalender.`;
    } catch (e) {
      show(e);
    }
  }

  /** Neue Mail an `to` (aus den Kontakten). */
  function writeTo(to: string) {
    showView("mail");
    startCompose("new");
    if (compose) compose = { ...compose, to };
  }

  async function startCompose(mode: ComposeMode) {
    showView("mail");
    const accountId = (mode === "new" ? current?.account : open?.summary.account_id) ?? accounts[0]?.id;
    if (!accountId) return;
    const signature = mode === "new" || signsReplies(settings, accountId) ? settings.signatures[accountId] ?? null : null;
    const source = mode === "new" ? null : open;
    // Gestaltung und Bilder der Originalmail; ohne HTML-Teil oder bei einem Fehler wird der Text zitiert.
    const original = source?.html
      ? await api.quoteSource(source.summary.account_id, source.summary.folder, source.summary.id, !source.blocked_remote).catch(() => null)
      : null;
    // Weiterleiten: die Anhänge der Mail mitschicken.
    const files = mode === "forward" && source?.attachments.length
      ? await api.attachmentFiles(source.summary.account_id, source.summary.folder, source.summary.id).catch((e) => { show(e); return []; })
      : [];
    compose = { ...initCompose(mode, accounts, accountId, source, signature, original), files };
    composeKey += 1;
    if (paneOff) fullView = true;
  }

  // Sanfte Übergänge nur, wenn das System keine reduzierte Bewegung wünscht.
  const calm = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  function setMailZoom(v: number) {
    settings.mailZoom = Math.min(MAIL_ZOOM.max, Math.max(MAIL_ZOOM.min, Math.round(v)));
    save();
  }

  /** Gespeicherten Entwurf im Editor weiterbearbeiten. */
  async function editDraft() {
    if (!open?.draft) return;
    if (isOutbox(open.summary)) return editOutbox();
    const m = open.summary;
    // Anhänge des Entwurfs mitnehmen, sonst gingen sie beim Weiterbearbeiten verloren.
    const files = m.has_attachments || open.attachments.length ? await api.attachmentFiles(m.account_id, m.folder, m.id).catch(() => []) : [];
    if (!open || keyOf(open.summary) !== keyOf(m)) return;
    compose = { ...initFromDraft(open), files };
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

  async function saveAtt(part: number, rethrow = false) {
    if (!open) return;
    const s = open.summary;
    try {
      const r = await api.saveAttachment(s.account_id, s.folder, s.id, part);
      if (r) saved = r;
    } catch (e) {
      if (rethrow) throw e;
      show(e);
    }
  }

  // Klick auf einen Anhang: erst fragen, ob öffnen oder speichern.
  function askAtt(a: { part: number; name: string; size: number }) {
    if (!open) return;
    const risky = isRisky(a.name);
    const from = open.summary.from.name ? `${open.summary.from.name} <${open.summary.from.email}>` : open.summary.from.email;
    prompt = {
      title: `Anhang „${a.name}“`,
      text: `${formatSize(a.size)} von ${from}\n\n` + (risky
        ? "Vorsicht: Diese Datei kann ein Programm sein. Sie lässt sich nur speichern. Prüfe sie, bevor du sie öffnest."
        : "Öffnen startet das zugehörige Programm. Öffne nur Anhänge, die du erwartest."),
      action: "Speichern",
      danger: risky,
      alt: risky ? undefined : { label: "Öffnen", onclick: () => openAtt(a.part, true) },
      onsubmit: () => saveAtt(a.part, true),
    };
  }

  async function openAtt(part: number, rethrow = false) {
    if (!open) return;
    const s = open.summary;
    try {
      await api.openAttachment(s.account_id, s.folder, s.id, part);
    } catch (e) {
      if (rethrow) throw e;
      show(e);
    }
  }

  // Phishing-Hinweis: nur, wenn der Absender nicht ausdrücklich als vertrauenswürdig markiert ist.
  const phishTrusted = (email: string) => settings.phishTrusted.includes(email.toLowerCase());
  const suspicious = (m: MessageSummary) => !!m.suspicious && !phishTrusted(m.from.email);
  let phishDetails = $state(false);
  $effect(() => { void open?.summary.id; phishDetails = false; });
  function trustPhish(email: string) {
    const e = email.toLowerCase();
    if (!settings.phishTrusted.includes(e)) settings.phishTrusted = [...settings.phishTrusted, e];
    save();
    notice = `Bei ${email} erscheint kein Phishing-Hinweis mehr. Ändern lässt sich das unter Einstellungen › Datenschutz.`;
  }

  // Junk-Mails: keine Logos aus dem Internet laden.
  const isJunk = (m: MessageSummary) => folders[m.account_id]?.find((f) => f.path === m.folder)?.role === "junk";

  // Liegt die geöffnete Mail im Spam-Ordner, bewertet die Linkprüfung strenger.
  const openIsSpam = $derived(!!open && open.summary.folder === folders[open.summary.account_id]?.find((f) => f.role === "junk")?.path);
  const openSuspicious = $derived(!!open && !phishTrusted(open.summary.from.email) && !!(open.phishing?.length || open.spam?.length));

  function followLink(href: string, text = "") {
    if (href.toLowerCase().startsWith("mailto:")) {
      const to = decodeURIComponent(href.slice(7).split("?")[0]);
      startCompose("new");
      if (compose) compose.to = to;
      return;
    }
    const c = checkLink(href, text, { spam: openIsSpam, suspicious: openSuspicious });
    // Online-Prüfung (Safe Browsing): auf das Ergebnis warten, meist schon vom Überfahren da.
    // Meldet Google eine Bedrohung, warnt der Dialog mit Googles Pflichtangaben.
    if (settings.linkCheck && settings.linkCheckOnline && checkable(href)) {
      verdict(href).then((r) => {
        if (r.state === "threat") {
          prompt = {
            title: "Vorsicht beim Öffnen dieses Links",
            text: `${r.threats.map((t) => THREAT_TEXT[t]).join(". ")}. Google Safe Browsing hat diese Adresse als verdächtig gemeldet.\n\nZiel: ${c.url}\n\nIn seltenen Fällen ist eine Meldung falsch. Öffne den Link nur, wenn du dir sicher bist.`,
            note: { text: ADVISORY.text, onclick: () => api.openLink(ADVISORY.href).catch(show) },
            action: "Trotzdem öffnen",
            danger: true,
            onsubmit: async () => { await api.openLink(href); },
          };
        } else if (c.level === "danger") localWarn(href, c);
        else api.openLink(href).catch(show);
      });
      return;
    }
    if (settings.linkCheck && c.level === "danger") {
      localWarn(href, c);
      return;
    }
    api.openLink(href).catch(show);
  }

  function localWarn(href: string, c: ReturnType<typeof checkLink>) {
    // Auffällige Links nur nach Rückfrage öffnen.
    prompt = {
      title: "Dieser Link sieht auffällig aus",
      text: `${c.reasons.join(". ")}.\n\nZiel: ${c.url}\n\nNur öffnen, wenn du dem Absender vertraust und das Ziel erwartest.`,
      action: "Trotzdem öffnen",
      danger: true,
      onsubmit: async () => {
        await api.openLink(href);
      },
    };
  }

  function closeFull() {
    fullView = false;
    if (paneOff) compose = null;
  }

  // Editor maximiert: Liste ausblenden (ohne den Editor neu aufzubauen).
  let composeMax = $state(false);
  $effect(() => { if (!compose) composeMax = false; });
  /** Editor mit dem aktuellen Stand in ein eigenes Fenster verschieben. */
  async function detachCompose(state: ComposeInit) {
    try {
      await api.openComposeWindow(state, state.subject || "Neue Nachricht");
      compose = null;
      if (paneOff) fullView = false;
      return true;
    } catch (e) {
      show(e);
      return false;
    }
  }

  function closeCompose() {
    compose = null;
    if (paneOff) fullView = false;
  }

  /** Entwurf gespeichert oder verworfen: Zähler und, falls offen, die Entwürfe-Liste auffrischen. */
  function draftsChanged(accountId: string) {
    loadFolders(accountId).catch(() => {});
    if (current && current.account === accountId && folders[accountId]?.find((f) => f.path === current?.folder)?.role === "drafts") refreshCurrent(true);
  }
  function draftStored(accountId: string) {
    draftsChanged(accountId);
  }
  function draftGone(note: string, accountId: string) {
    notice = note;
    draftsChanged(accountId);
  }

  function sent(info: { accountId: string; id: number; sendAt: number | null; later: boolean }) {
    compose = null;
    if (paneOff) fullView = false;
    if (info.later && info.sendAt) {
      notice = `Geplant für ${sendTime(new Date(info.sendAt * 1000))}. Bis dahin liegt die Nachricht im Postausgang, dort änderst du auch den Zeitpunkt.`;
      return;
    }
    if (!info.sendAt) {
      notice = "Nachricht liegt im Postausgang und wird gesendet.";
      return;
    }
    // „Senden rückgängig“: so lange, wie die Mail wartet, mit Knopf „Rückgängig“.
    clearTimeout(toastTimer);
    const tid = Date.now();
    toast = { text: "Wird gesendet …", undo: [], id: tid, action: { label: "Rückgängig", run: () => undoSent(info.accountId, info.id) } };
    toastTimer = setTimeout(() => { if (toast?.id === tid) toast = null; }, Math.max(1000, info.sendAt * 1000 - Date.now()));
  }

  /** „Rückgängig“ nach dem Senden: Mail aus dem Postausgang zurück in den Editor. */
  async function undoSent(accountId: string, id: number) {
    clearTimeout(toastTimer);
    toast = null;
    try {
      await api.undoSend(accountId, id);
      const msg = await api.getOutboxMessage(accountId, id);
      const files = await api.attachmentFiles(accountId, api.OUTBOX, `outbox:${id}`);
      await api.removeOutbox(accountId, id);
      compose = { ...initFromDraft(msg), draftId: null, replaceId: null, files, outbox: null, unsaved: true };
      composeKey += 1;
      if (paneOff) fullView = true;
      notice = "Senden abgebrochen. Die Nachricht ist wieder im Editor.";
    } catch (e) {
      show(e);
    } finally {
      await loadOutbox();
    }
  }

  const icons: Record<FolderRole, typeof Inbox> = {
    inbox: Inbox, drafts: FilePen, sent: Send, archive: Archive, junk: Ban, trash: Trash, other: FolderIcon,
  };

  const rootOf = (id: string) => settings.rootFolder[id] ?? autoRoot(folders[id] ?? []);

  // Markierung des aktiven Ordners: eigenes Element, das beim Ordnerwechsel hinrutscht.
  let folderNav = $state<HTMLElement | null>(null);
  let marker = $state<{ top: number; height: number } | null>(null);
  let markerReady = $state(false);
  function placeMarker() {
    const el = folderNav?.querySelector<HTMLElement>(".folder.active");
    if (!el) { marker = null; markerReady = false; return; }
    const next = { top: el.offsetTop, height: el.offsetHeight };
    if (marker && marker.top === next.top && marker.height === next.height) return;
    const wasHidden = !marker;
    marker = next;
    // Nach dem ersten Platzieren (oder wenn sie verborgen war) nicht von irgendwo her rutschen.
    if (wasHidden) { markerReady = false; requestAnimationFrame(() => requestAnimationFrame(() => (markerReady = true))); }
  }
  $effect(() => {
    // Abhängigkeiten: alles, was die Position des aktiven Ordners ändern kann.
    void [current?.account, current?.folder, unified, rail, accounts.length, settings.collapsed.length, settings.folderWidth, JSON.stringify([settings.hiddenFolders, settings.folderOrder, settings.outboxShown]), outbox.length, settings.moreOpen.length, settings.density, JSON.stringify(settings.closedFolders), ...Object.values(folders).map((l) => l?.length)];
    placeMarker();
  });
  $effect(() => {
    if (!folderNav) return;
    const ro = new ResizeObserver(() => placeMarker());
    ro.observe(folderNav);
    return () => ro.disconnect();
  });

  // Wechselt mit dem Ordner; lässt die Liste dezent einblenden.
  const listKey = $derived(results ? `search:${results.query}` : unified ? "unified" : `${current?.account}\u0000${current?.folder}`);
  // Sofortfilter: Betreff, Absender und Vorschau gleich hier, kurz darauf die Treffer aus dem ganzen
  // Text der lokal gespeicherten Mails des Ordners (auch solcher, die die Liste noch nicht geladen hat).
  let textHits = $state<{ key: string; query: string; list: MessageSummary[] } | null>(null);
  let hitSeq = 0;
  $effect(() => {
    const query = filter.trim(), key = listKey;
    void messages.length;
    const n = ++hitSeq;
    if (!query || results || current?.folder === api.OUTBOX) { textHits = null; return; }
    const where = unified ? inboxes() : current ? [current] : [];
    const t = setTimeout(async () => {
      const lists = await Promise.all(where.map((w) => api.searchFolder(query, w.account, w.folder).catch(() => null)));
      if (n !== hitSeq || lists.some((l) => !l)) return;
      textHits = { key, query, list: lists.flatMap((l) => l!) };
    }, 200);
    return () => clearTimeout(t);
  });
  const visible = $derived(
    results ? messages
      : textHits && textHits.key === listKey && textHits.query === filter.trim() ? withLoaded(textHits.list, messages, keyOf)
      : ((q) => messages.filter((m) => matches(q, m)))(parseQuery(filter)),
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

  let quick = $state<QuickFilter>("all");
  let catFilter = $state<string[]>([]);
  // Gelöschte oder umbenannte Tags fallen aus der Auswahl heraus.
  const activeCats = $derived(catFilter.filter((k) => settings.categories.some((c) => c.keyword === k)));
  const filtered = $derived(categoryFilter(quickFilter(visible, quick), activeCats));
  function toggleCat(k: string) {
    catFilter = activeCats.includes(k) ? activeCats.filter((x) => x !== k) : [...activeCats, k];
  }
  const sorted = $derived(sortMessages(filtered, settings.sortBy, settings.sortAsc));
  // Unterhaltungen: gleiche Betreffe zusammen, nur bei Sortierung nach Datum.
  let expandedThreads = $state(new Set<string>());
  const threaded = $derived(settings.conversations && settings.sortBy === "date" ? threadMessages(sorted, expandedThreads, keyOf) : null);
  /** Was die Liste in dieser Reihenfolge zeigt (für Tastatur, Bereichsauswahl usw.). */
  const shown = $derived(threaded ? threaded.list : sorted);
  const groups = $derived(settings.sortBy === "date" && !settings.groupByDay
    ? (shown.length ? [{ key: "", label: "", items: shown }] : [])
    : groupMessages(shown, settings.sortBy, group, (m) => threaded?.info.get(keyOf(m))?.head ?? m));

  // Gruppen lassen sich einklappen, je Ordner und Sortierung getrennt, bis die App beendet wird.
  // Mit Filtertext gilt ein eigener Stand, damit kein Treffer in einer zugeklappten Gruppe verschwindet.
  let closedGroups = $state(new Set<string>());
  const groupScope = $derived(`${listKey}\u0000${settings.sortBy}\u0000${filter.trim() ? "filter" : ""}\u0000`);
  const groupClosed = (g: { key: string; label: string }) => !!g.label && closedGroups.has(groupScope + g.key);
  /** Mails in aufgeklappten Gruppen: Tastatur und Bereichsauswahl überspringen die übrigen. */
  const reachable = $derived(groups.flatMap((g) => (groupClosed(g) ? [] : g.items)));
  function setGroups(keys: string[], closed: boolean) {
    const next = new Set(closedGroups);
    for (const k of keys) if (closed) next.add(groupScope + k); else next.delete(groupScope + k);
    closedGroups = next;
    blockHeights = {};
    // Ist die Liste jetzt kürzer als ihr Bereich, gibt es nichts zu scrollen: hier nachladen.
    tick().then(() => { if (listEl && listEl.scrollHeight - listEl.scrollTop - listEl.clientHeight < 600) void loadLocalMore(); });
  }
  function groupMenu(e: MouseEvent) {
    e.preventDefault();
    const keys = groups.map((g) => g.key);
    ctx = { x: e.clientX, y: e.clientY, items: [
      { label: "Alle Gruppen einklappen", icon: ChevronRight, disabled: groups.every(groupClosed), action: () => setGroups(keys, true) },
      { label: "Alle Gruppen ausklappen", icon: ChevronDown, disabled: !groups.some(groupClosed), action: () => setGroups(keys, false) },
    ] };
  }

  // Virtuelle Liste: Gruppenköpfe und Mails als flache Folge, in Blöcken gerendert.
  // Nur Blöcke im sichtbaren Bereich (plus Puffer) stehen im DOM, siehe lib/vlist.ts.
  type ListItem = { group: string; id: string; closed: boolean; unread: boolean; key: string } | { m: MessageSummary; key: string };
  const flat = $derived(groups.flatMap((g): ListItem[] => {
    const closed = groupClosed(g);
    return [
      ...(g.label ? [{ group: g.label, id: g.key, closed, unread: closed && g.items.some((m) => !m.seen), key: `g\u0000${g.key}` }] : []),
      ...(closed ? [] : g.items.map((m) => ({ m, key: keyOf(m) }))),
    ];
  }));
  const blocks = $derived(chunk(flat));
  const blockCounts = $derived(blocks.map((b) => b.length));
  const blockList = $derived(blocks.map((items, i) => ({ i, items })));
  let listEl = $state<HTMLElement | null>(null);
  let rowsEl = $state<HTMLElement | null>(null);
  let listScrollTop = $state(0);
  let listView = $state(900);
  let rowsW = $state(0);
  // Tabelle oder Karten: fest eingestellt oder nach der Breite der Liste.
  const table = $derived(showsTable(settings.listMode, rowsW));
  const cols = $derived(visibleColumns(settings.columns, { unified, results: !!results, accounts: accounts.length }));
  $effect(() => { void table; void settings.density; void settings.groupByDay; untrack(() => (blockHeights = {})); });
  /** Abstand der ersten Zeile vom Anfang des scrollbaren Bereichs (Suchleiste, Sortierung …). */
  let rowsTop = $state(0);
  let blockHeights = $state<Record<number, number>>({});
  const vwin = $derived(visibleWindow(blockCounts, blockHeights, listScrollTop - rowsTop, listView));
  // Neuer Ordner oder neue Suche: Messungen verwerfen, Liste blendet einmal ein.
  let listFresh = $state(true);
  $effect(() => {
    void listKey;
    untrack(() => (blockHeights = {}));
    listFresh = true;
    const t = setTimeout(() => (listFresh = false), 400);
    return () => clearTimeout(t);
  });
  function measureList() {
    if (!listEl) return;
    listScrollTop = listEl.scrollTop;
    listView = listEl.clientHeight;
    rowsW = listEl.clientWidth;
    if (rowsEl) rowsTop = rowsEl.getBoundingClientRect().top - listEl.getBoundingClientRect().top + listEl.scrollTop;
  }
  $effect(() => {
    if (!listEl) return;
    const el = listEl;
    const rows = rowsEl;
    const ro = new ResizeObserver(measureList);
    ro.observe(el);
    if (rows) ro.observe(rows);
    return () => ro.disconnect();
  });
  /** Gerenderten Block messen; die Höhe ersetzt die Schätzung für den Platzhalter. */
  function measureBlock(b: number) {
    return (el: HTMLElement) => {
      const ro = new ResizeObserver(() => {
        const h = el.offsetHeight;
        if (h > 0 && blockHeights[b] !== h) blockHeights[b] = h;
      });
      ro.observe(el);
      return () => ro.disconnect();
    };
  }
  /** Zeile zu einer Mail sichtbar machen, auch wenn ihr Block gerade nicht gerendert ist. */
  async function revealRow(key: string): Promise<HTMLElement | null> {
    const find = () => document.querySelector<HTMLElement>(`.rows .row[data-key="${CSS.escape(key)}"]`);
    let row = find();
    if (!row && listEl) {
      const i = flat.findIndex((x) => x.key === key);
      if (i < 0) return null;
      const b = Math.floor(i / BLOCK);
      const avg = averageItemHeight(blockCounts, blockHeights);
      listEl.scrollTop = rowsTop + blockOffset(blockCounts, blockHeights, b) + (i % BLOCK) * avg - listEl.clientHeight / 2;
      measureList();
      await tick();
      row = find();
    }
    row?.scrollIntoView({ block: "nearest" });
    return row;
  }
  /** Schnellaktionen und Auswahlkästchen nur für die Zeile unter der Maus bzw. mit Fokus. */
  let hoverKey = $state<string | null>(null);
  let focusKey = $state<string | null>(null);
  function toggleThread(t: string) {
    const next = new Set(expandedThreads);
    if (next.has(t)) next.delete(t); else next.add(t);
    expandedThreads = next;
  }

  /** Listeneintrag der geöffneten Mail (aktueller Gelesen-/Kennzeichnungsstand). */
  const openCur = $derived(open ? messages.find((x) => keyOf(x) === keyOf(open!.summary)) ?? visible.find((x) => keyOf(x) === keyOf(open!.summary)) ?? open.summary : null);

  function setSort(by: SortBy) {
    if (by === settings.sortBy) return;
    settings.sortBy = by;
    settings.sortAsc = defaultAsc(by);
    save();
  }

  /** Klick auf einen Spaltenkopf: danach sortieren, beim zweiten Klick andersherum. */
  function sortColumn(by: SortBy) {
    if (by !== settings.sortBy) return setSort(by);
    settings.sortAsc = !settings.sortAsc;
    save();
  }

  function shortDate(iso: string): string {
    return listDate(new Date(iso));
  }

  function show(e: unknown) {
    notice = String(e);
  }

  async function loadFolders(accountId: string) {
    const seq = (folderSeq[accountId] = (folderSeq[accountId] ?? 0) + 1);
    const list = await api.listFolders(accountId);
    if (seq !== folderSeq[accountId]) return;
    folders[accountId] = list;
    if (list.length) initHiddenFolders(accountId, list.filter((f) => f.role === "junk" || f.role === "trash" || (f.role === "other" && f.name === SNOOZE_FOLDER)).map((f) => f.path));
    if (!current && !unified) {
      const inbox = folders[accountId].find((f) => f.role === "inbox");
      if (inbox) await selectFolder(accountId, inbox.path);
    }
  }

  const inboxes = () =>
    accounts.flatMap((a) => {
      const p = folders[a.id]?.find((f) => f.role === "inbox")?.path;
      return p ? [{ account: a.id, folder: p }] : [];
    });

  // Antworten können sich überholen: Nur die zuletzt angefragte Liste darf angezeigt werden.
  let listSeq = 0;
  const folderSeq: Record<string, number> = {};
  async function loadMessages() {
    if (results) return;
    const seq = ++listSeq;
    if (unified) {
      const lists = await Promise.all(inboxes().map((i) => api.listMessages(i.account, i.folder, 0, listLimit)));
      if (unified && !results && seq === listSeq) {
        messages = lists.flat().sort((a, b) => b.date.localeCompare(a.date));
        localMore = lists.some((l) => l.length >= listLimit);
      }
      return;
    }
    if (!current) return;
    const { account, folder } = current;
    if (folder === api.OUTBOX) {
      messages = outboxRows(account);
      return;
    }
    const list = await api.listMessages(account, folder, 0, listLimit);
    if (seq !== listSeq) return;
    if (current?.account === account && current.folder === folder) localMore = list.length >= listLimit;
    if (!results && current?.account === account && current.folder === folder) messages = list;
    if (isSnoozeFolder(account, folder)) {
      const labels = await api.snoozeLabels(account, folder).catch(() => []);
      if (current?.account === account && current.folder === folder) snoozeAt = Object.fromEntries(labels.map(([id, t]) => [id, t * 1000]));
    }
  }

  // Wiedervorlage: eigenes Uhrensymbol am Ordner, und jede Mail zeigt, wann sie zurückkommt.
  const SNOOZE_FOLDER = "Wiedervorlage";
  const isSnoozeFolder = (account: string, path: string) =>
    folders[account]?.find((f) => f.path === path)?.name === SNOOZE_FOLDER;
  /** Nachrichten-ID → Zeitpunkt (ms) der Wiedervorlage, für den angezeigten Ordner. */
  let snoozeAt = $state<Record<string, number>>({});
  function snoozeLabel(ms: number): string {
    const d = new Date(ms);
    const now = new Date();
    const time = d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
    const day = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
    const today = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    const diff = Math.round((day - today) / 86_400_000);
    if (diff === 0) return `Heute ${time}`;
    if (diff === 1) return `Morgen ${time}`;
    if (diff > 1 && diff < 7) return `${d.toLocaleDateString("de-DE", { weekday: "short" })} ${time}`;
    return `${d.toLocaleDateString("de-DE", { day: "2-digit", month: "2-digit", year: d.getFullYear() === now.getFullYear() ? undefined : "numeric" })} ${time}`;
  }

  // Liste seitenweise: Lokal gespeicherte Mails (im eingestellten Offline-Zeitraum) lädt die
  // Liste beim Scrollen von selbst nach. Der Knopf „Ältere Nachrichten laden“ erscheint erst,
  // wenn lokal nichts mehr da ist, und holt dann Mails außerhalb des Zeitraums vom Server.
  let listLimit = $state(200);
  let olderDone = $state(false);
  let loadingMore = $state(false);
  /** Die letzte Abfrage war voll: lokal liegen vermutlich weitere Mails. */
  let localMore = $state(false);
  const currentFolderInfo = $derived(current ? folders[current.account]?.find((f) => f.path === current!.folder) : undefined);
  /** Offline-Zeitraum „alles“: Der Abgleich holt ohnehin jede Mail, ein Knopf wäre überflüssig. */
  const keepsAll = $derived(!!current && accounts.find((a) => a.id === current!.account)?.offline_months === 0);
  const canLoadMore = $derived(!!current && !unified && !results && !olderDone && !localMore && !keepsAll
    && (currentFolderInfo?.total ?? 0) > messages.length);
  async function loadLocalMore() {
    if (!localMore || loadingMore || results) return;
    loadingMore = true;
    try {
      listLimit += 200;
      const cur = current;
      if (unified || !cur || cur.folder === api.OUTBOX) {
        await loadMessages();
        return;
      }
      // Nur die nächste Seite holen und anhängen, statt die ganze Liste neu zu laden:
      // Bei tausenden Mails entstünde sonst bei jedem Nachladen eine komplette Kopie,
      // die die WebView lange im Speicher hält.
      const { account, folder } = cur;
      const more = await api.listMessages(account, folder, messages.length, 200);
      if (results || current?.account !== account || current.folder !== folder) return;
      const have = new Set(messages.map(keyOf));
      messages = [...messages, ...more.filter((m) => !have.has(keyOf(m)))];
      localMore = more.length >= 200;
    } catch (e) {
      show(e);
    } finally {
      loadingMore = false;
    }
  }
  /** Kurz vor dem Ende der Liste die nächsten lokal gespeicherten Mails anhängen. */
  function listScroll(e: Event) {
    const el = e.currentTarget as HTMLElement;
    measureList();
    if (el.scrollHeight - el.scrollTop - el.clientHeight < 600) void loadLocalMore();
  }
  async function loadMore() {
    if (!current || loadingMore) return;
    const { account, folder } = current;
    loadingMore = true;
    try {
      listLimit += 200;
      await loadMessages();
      if (messages.length < listLimit) {
        const older = await api.loadOlder(account, folder);
        if (current?.account !== account || current.folder !== folder) return;
        if (!older.length) olderDone = true;
        await loadMessages();
      }
    } catch (e) {
      show(e);
    } finally {
      loadingMore = false;
    }
  }

  /** In Gesendet und Entwürfen zeigt die Liste wie Outlook die Empfänger statt des Absenders. */
  const showsRecipients = (m: MessageSummary) => {
    if (m.folder === api.OUTBOX) return true;
    const role = folders[m.account_id]?.find((f) => f.path === m.folder)?.role;
    return (role === "sent" || role === "drafts") && !!m.to?.length;
  };
  const recipientLine = (m: MessageSummary) => {
    const names = (m.to ?? []).map((a) => a.name ?? a.email);
    return `${names.slice(0, 2).join(", ")}${names.length > 2 ? ` +${names.length - 2}` : ""}`;
  };

  const folderName = (account: string, path: string) => {
    if (path === api.OUTBOX) return "Postausgang";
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
    clearChecked();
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

  async function selectUnified() {
    showView("mail");
    clearChecked();
    results = null;
    listLimit = 200;
    olderDone = false;
    unified = true;
    current = null;
    fullView = false;
    selectedId = null;
    open = null;
    messages = [];
    await fillList();
    refreshCurrent(true);
  }

  const folderClosed = (account: string, path: string) => settings.closedFolders[account]?.includes(path) ?? false;
  function toggleFolderOpen(account: string, path: string, open?: boolean) {
    const list = settings.closedFolders[account] ?? [];
    const closed = list.includes(path);
    if (open === !closed) return;
    settings.closedFolders[account] = closed ? list.filter((p) => p !== path) : [...list, path];
    save();
  }

  function toggleAccount(id: string) {
    settings.collapsed = settings.collapsed.includes(id) ? settings.collapsed.filter((x) => x !== id) : [...settings.collapsed, id];
    save();
  }

  const unifiedUnread = $derived(
    accounts.reduce((n, a) => n + (folders[a.id]?.find((f) => f.role === "inbox")?.unread ?? 0), 0),
  );
  // Brief-Symbol an der Taskleiste und Punkt am Tray-Symbol zeigen „Es ist etwas Neues da“:
  // Neue ungelesene Mails zählen hoch, sobald eine Mail gelesen (oder weggeräumt) wird,
  // verschwindet die Anzeige bis zur nächsten neuen Mail.
  let freshMail = $state(0);
  let lastUnread = 0;
  $effect(() => {
    const u = unifiedUnread;
    untrack(() => {
      if (u < lastUnread) freshMail = 0;
      else if (u > lastUnread) freshMail += u - lastUnread;
      lastUnread = u;
    });
  });
  $effect(() => { api.setUnread(freshMail).catch(() => {}); });

  async function selectFolder(account: string, folder: string) {
    // Nicht beim ersten Laden im Hintergrund die Einstellungen schließen.
    if (current || unified) showView("mail");
    clearChecked();
    results = null;
    listLimit = 200;
    olderDone = false;
    unified = false;
    current = { account, folder };
    snoozeAt = {};
    fullView = false;
    selectedId = null;
    open = null;
    messages = [];
    await fillList();
    refreshCurrent(true);
  }

  // Den angezeigten Ordner mit dem Server abgleichen: beim Öffnen, wenn das Fenster
  // wieder in den Vordergrund kommt, und alle zwei Minuten. So kommen Änderungen
  // aus anderen Programmen (gelesen, gekennzeichnet) auch ohne IDLE-Meldung an.
  let lastRefresh = 0;
  function refreshCurrent(force = false) {
    if ((!current && !unified) || !status?.ready || document.hidden) return;
    if (!force && Date.now() - lastRefresh < 30_000) return;
    lastRefresh = Date.now();
    if (current?.folder === api.OUTBOX) return;
    for (const t of current ? [current] : inboxes()) api.syncFolder(t.account, t.folder).catch(() => {});
  }
  // Den angezeigten Ordner per IDLE beobachten lassen (der Posteingang läuft ohnehin).
  $effect(() => {
    const t = !unified && !results && status?.ready && current?.folder !== api.OUTBOX ? current : null;
    api.watchFolder(t?.account ?? null, t?.folder ?? null).catch(() => {});
  });
  $effect(() => {
    const t = setInterval(() => refreshCurrent(true), 120_000);
    return () => clearInterval(t);
  });

  // Gelesen erst, wenn man eine andere Mail oder einen anderen Ordner wählt (siehe seen.ts).
  const seenLater = new SeenOnLeave<MessageSummary>((m) => {
    // Die Liste kann inzwischen neu geladen sein: dann auch den neuen Eintrag umstellen.
    const now = messages.find((x) => keyOf(x) === keyOf(m));
    if (now) now.seen = true;
    api.setSeen(m.account_id, m.folder, m.id, true)
      .then(() => loadFolders(m.account_id))
      .catch(show);
  });
  // Ordner, Suche oder Filter gewechselt: die zuletzt geöffnete Mail jetzt als gelesen markieren.
  $effect(() => {
    void current; void unified; void results; void quick;
    return () => seenLater.flush();
  });

  async function selectMessage(m: MessageSummary, full = false) {
    if (full || paneOff) {
      compose = null;
      fullView = true;
    }
    if (selectedId === keyOf(m) && open) {
      if (full && open.draft) editDraft();
      return;
    }
    const key = keyOf(m);
    selectedId = key;
    saved = null;
    loadingMessage = true;
    try {
      if (isOutbox(m)) {
        const waiting = await api.getOutboxMessage(m.account_id, outboxNo(m));
        if (selectedId === key) open = waiting;
        return;
      }
      const loaded = await api.getMessage(m.account_id, m.folder, m.id, imagesTrusted(m.from.email));
      // Inzwischen ist eine andere Mail gewählt: Deren Inhalt nicht überschreiben.
      if (selectedId !== key) return;
      open = loaded;
      if (full && open.draft) editDraft();
      seenLater.open(m);
    } catch (e) {
      show(e);
    } finally {
      if (selectedId === key || !selectedId) loadingMessage = false;
    }
  }

  const selected = $derived(messages.find((m) => keyOf(m) === selectedId) ?? visible.find((m) => keyOf(m) === selectedId) ?? null);

  // ----- Mehrfachauswahl (Strg+Klick, Umschalt+Klick, Strg+A, Kästchen am Avatar) -----
  let checked = $state<string[]>([]);
  let anchor: string | null = null;
  const checkedSet = $derived(new Set(checked));
  const checkedMsgs = $derived(visible.filter((m) => checkedSet.has(keyOf(m))));
  const multi = $derived(checkedMsgs.length > 1);
  /** Die Auswahl steht im Lesebereich; ohne ihn (oder solange dort der Editor ist) über der Liste. */
  const bulkInReader = $derived(checkedMsgs.length > 0 && !paneOff && !compose && !fullView);

  function clearChecked() {
    checked = [];
    anchor = null;
  }

  function toggleChecked(m: MessageSummary) {
    if (isOutbox(m)) return;
    const k = keyOf(m);
    const base = checked.length ? checked : selectedId && selectedId !== k ? [selectedId] : [];
    checked = base.includes(k) ? base.filter((x) => x !== k) : [...base, k];
    anchor = k;
  }

  function rangeTo(m: MessageSummary) {
    const keys = reachable.map(keyOf);
    const from = keys.indexOf(anchor ?? selectedId ?? keyOf(m));
    const to = keys.indexOf(keyOf(m));
    if (from < 0 || to < 0) return toggleChecked(m);
    checked = keys.slice(Math.min(from, to), Math.max(from, to) + 1);
  }

  function rowClick(e: MouseEvent, m: MessageSummary) {
    if (e.ctrlKey || e.metaKey) toggleChecked(m);
    else if (e.shiftKey) rangeTo(m);
    else {
      clearChecked();
      anchor = keyOf(m);
      // Eine neue Mail ist offen: Mail trotzdem öffnen. Der Editor schließt sich und
      // legt den Entwurf dabei automatisch in „Entwürfe“ ab (siehe Composer.svelte).
      if (compose) compose = null;
      selectMessage(m);
    }
  }

  function checkAll() {
    if (current?.folder === api.OUTBOX) return;
    checked = visible.map(keyOf);
  }

  /** Nimmt mehrere Nachrichten aus der Liste. */
  function takeOutMany(ms: MessageSummary[]) {
    const keys = new Set(ms.map(keyOf));
    messages = messages.filter((x) => !keys.has(keyOf(x)));
    if (textHits) textHits.list = textHits.list.filter((x) => !keys.has(keyOf(x)));
    if (selectedId && keys.has(selectedId)) {
      open = null;
      selectedId = null;
      if (fullView) closeFull();
    }
    clearChecked();
  }

  const plural = (n: number) => (n === 1 ? "1 Nachricht" : `${n} Nachrichten`);

  /** Führt eine verschiebende Aktion für alle aus; sammelt die Rückgängig-Daten. */
  async function bulkMove(ms: MessageSummary[], op: (m: MessageSummary) => Promise<api.Moved>, done: (n: number, last: api.Moved | null) => string) {
    if (!ms.length) return;
    takeOutMany(ms);
    const moved: api.Moved[] = [];
    let failed: unknown = null;
    for (const m of ms) {
      try {
        moved.push(await op(m));
      } catch (e) {
        failed = e;
      }
    }
    for (const a of new Set(ms.map((m) => m.account_id))) await loadFolders(a).catch(() => {});
    if (moved.length) report(done(moved.length, moved[moved.length - 1]), moved);
    if (failed) {
      show(failed);
      await loadMessages();
    }
  }

  async function bulkSeen(ms: MessageSummary[], seen: boolean) {
    for (const m of ms) seenLater.forget(m);
    const todo = ms.filter((m) => m.seen !== seen);
    for (const m of todo) m.seen = seen;
    try {
      for (const m of todo) await api.setSeen(m.account_id, m.folder, m.id, seen);
    } catch (e) {
      show(e);
      await loadMessages();
    }
    for (const a of new Set(todo.map((m) => m.account_id))) await loadFolders(a).catch(() => {});
  }

  async function bulkFlag(ms: MessageSummary[], flagged: boolean) {
    const todo = ms.filter((m) => m.flagged !== flagged);
    for (const m of todo) m.flagged = flagged;
    try {
      for (const m of todo) await api.setFlagged(m.account_id, m.folder, m.id, flagged);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  const bulkDelete = (ms: MessageSummary[]) =>
    bulkMove(ms, (m) => api.deleteMessage(m.account_id, m.folder, m.id),
      (n, last) => last?.target ? `${plural(n)} in „Gelöschte Elemente“ verschoben.` : `${plural(n)} endgültig gelöscht.`);

  const bulkArchive = (ms: MessageSummary[]) =>
    bulkMove(ms.filter((m) => m.folder !== archivePath(m.account_id)), (m) => api.archiveMessage(m.account_id, m.folder, m.id),
      (n) => `${plural(n)} archiviert.`);

  const bulkJunk = (ms: MessageSummary[]) => {
    const back = ms.every((m) => m.folder === junkPath(m.account_id));
    return bulkMove(ms.filter((m) => junkPath(m.account_id)), (m) => api.junkMessage(m.account_id, m.folder, m.id),
      (n) => back ? `${plural(n)} als „Kein Junk“ in den Posteingang verschoben.` : `${plural(n)} in „Junk-E-Mail“ verschoben.`);
  };

  const bulkMoveTo = (ms: MessageSummary[], target: string) =>
    bulkMove(ms.filter((m) => m.folder !== target), (m) => api.moveMessage(m.account_id, m.folder, m.id, target),
      (n) => `${plural(n)} nach „${folderName(ms[0].account_id, target)}“ verschoben.`);

  async function bulkCopyTo(ms: MessageSummary[], target: string) {
    try {
      for (const m of ms) await api.copyMessage(m.account_id, m.folder, m.id, target);
      notice = `${plural(ms.length)} nach „${folderName(ms[0].account_id, target)}“ kopiert.`;
      api.syncFolder(ms[0].account_id, target).catch(() => {});
    } catch (e) {
      show(e);
    }
  }

  function bulkPick(ms: MessageSummary[], copy: boolean) {
    const account = ms[0]?.account_id;
    if (!account) return;
    if (ms.some((m) => m.account_id !== account)) {
      notice = "Verschieben und Kopieren gehen nur innerhalb eines Kontos. Bitte nur Nachrichten eines Kontos auswählen.";
      return;
    }
    const sameFolder = ms.every((m) => m.folder === ms[0].folder);
    picker = {
      title: `${plural(ms.length)} ${copy ? "kopieren" : "verschieben"} nach`,
      account,
      exclude: copy || !sameFolder ? [] : [ms[0].folder],
      allowTop: false,
      action: copy ? "Kopieren" : "Verschieben",
      onpick: (p) => {
        picker = null;
        if (p) (copy ? bulkCopyTo : bulkMoveTo)(ms, p);
      },
    };
  }

  function bulkMenu(at: { x: number; y: number }, ms: MessageSummary[]) {
    const anyUnread = ms.some((m) => !m.seen);
    const anyUnflagged = ms.some((m) => !m.flagged);
    const isJunk = ms.every((m) => m.folder === junkPath(m.account_id));
    ctx = {
      ...at,
      items: [
        { label: anyUnread ? "Als gelesen markieren" : "Als ungelesen markieren", icon: anyUnread ? MailOpen : Mail, action: () => bulkSeen(ms, anyUnread) },
        { label: anyUnflagged ? "Markieren" : "Markierung entfernen", icon: Flag, action: () => bulkFlag(ms, anyUnflagged) },
        "sep",
        { label: "Archivieren", icon: Archive, action: () => bulkArchive(ms), hint: "Rücktaste",
          disabled: ms.every((m) => m.folder === archivePath(m.account_id)) },
        { label: "Verschieben …", icon: FolderInput, action: () => bulkPick(ms, false) },
        { label: "Kopieren …", icon: Copy, action: () => bulkPick(ms, true) },
        { label: isJunk ? "Kein Junk" : "Junk", icon: Ban, action: () => bulkJunk(ms), disabled: ms.every((m) => !junkPath(m.account_id)) },
        { label: "Tag", icon: Tag, disabled: !ms.every((m) => isImap(m.account_id)), submenu: bulkTags(ms) },
        "sep",
        { label: `${plural(ms.length)} löschen`, icon: Trash2, action: () => bulkDelete(ms), danger: true, hint: "Entf" },
        "sep",
        { label: "Auswahl aufheben", icon: X, action: clearChecked, hint: "Esc" },
      ],
    };
  }

  /** Tags für die ganze Auswahl: gesetzt, wenn jede Mail den Tag hat; ein Klick gilt dann für alle. */
  const bulkTags = (ms: MessageSummary[]) => settings.categories.map((c) => {
    const all = ms.every((m) => hasCategory(m.keywords, c));
    return { label: c.name, color: c.color, checked: all, action: async () => {
      for (const m of ms) if (hasCategory(m.keywords, c) === all) await toggleCategory(m, c);
    } };
  });

  interface BulkAction { id: string; label: string; icon: typeof Archive; run: (e: MouseEvent) => void; disabled?: boolean; menu?: boolean }
  /** Alle Aktionen für mehrere Mails; Auswahl und Reihenfolge stehen unter „Ansicht“. */
  function bulkActions(ms: MessageSummary[]): BulkAction[] {
    const back = ms.every((m) => m.folder === junkPath(m.account_id));
    const all: BulkAction[] = [
      { id: "read", label: "Gelesen", icon: MailOpen, run: () => bulkSeen(ms, true), disabled: ms.every((m) => m.seen) },
      { id: "unread", label: "Ungelesen", icon: Mail, run: () => bulkSeen(ms, false), disabled: ms.every((m) => !m.seen) },
      { id: "flag", label: "Markieren", icon: Flag, run: () => bulkFlag(ms, true), disabled: ms.every((m) => m.flagged) },
      { id: "unflag", label: "Markierung entfernen", icon: FlagOff, run: () => bulkFlag(ms, false), disabled: ms.every((m) => !m.flagged) },
      { id: "archive", label: "Archivieren", icon: Archive, run: () => bulkArchive(ms), disabled: ms.every((m) => m.folder === archivePath(m.account_id)) },
      { id: "move", label: "Verschieben", icon: FolderInput, run: () => bulkPick(ms, false) },
      { id: "copy", label: "Kopieren", icon: Copy, run: () => bulkPick(ms, true) },
      { id: "category", label: "Tag", icon: Tag, run: (e) => menuBelow(e, bulkTags(ms)), disabled: !ms.every((m) => isImap(m.account_id)), menu: true },
      { id: "junk", label: back ? "Kein Junk" : "Junk", icon: Ban, run: () => bulkJunk(ms), disabled: ms.every((m) => !junkPath(m.account_id)) },
      { id: "delete", label: "Löschen", icon: Trash2, run: () => bulkDelete(ms) },
    ];
    return all;
  }
  const inBulkMenu = (ms: MessageSummary[]) => {
    const all = bulkActions(ms);
    return bulkMenuConf.items.flatMap((id) => all.find((a) => a.id === id) ?? []);
  };
  function bulkMore(e: MouseEvent, ms: MessageSummary[]) {
    const items: (MenuItem | "sep")[] = bulkActions(ms).filter((a) => !bulkMenuConf.items.includes(a.id)).map((a) => a.id === "category"
      ? { label: a.label, icon: a.icon, disabled: a.disabled, submenu: bulkTags(ms) }
      : { label: a.label, icon: a.icon, disabled: a.disabled, danger: a.id === "delete", action: () => a.run(e) });
    menuBelow(e, [...items, ...(items.length ? ["sep" as const] : []), { label: "Alle auswählen", icon: SquareCheck, hint: "Strg+A", action: checkAll }]);
  }

  async function toggleSeen(m: MessageSummary) {
    if (isOutbox(m)) return;
    seenLater.forget(m);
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
    if (isOutbox(m)) return;
    const flagged = !m.flagged;
    m.flagged = flagged;
    try {
      await api.setFlagged(m.account_id, m.folder, m.id, flagged);
    } catch (e) {
      m.flagged = !flagged;
      show(e);
    }
  }

  // Tag umschalten: sofort anzeigen, bei Fehler (z. B. Server ohne
  // Schlüsselwörter) zurücknehmen.
  async function toggleCategory(m: MessageSummary, c: Category) {
    if (isOutbox(m)) return;
    const on = !hasCategory(m.keywords, c);
    const before = m.keywords ?? [];
    const next = [...before.filter((k) => k.toLowerCase() !== c.keyword.toLowerCase()), ...(on ? [c.keyword] : [])];
    const apply = (list: string[]) => {
      m.keywords = list;
      if (open && keyOf(open.summary) === keyOf(m)) open.summary.keywords = list;
    };
    apply(next);
    try {
      const local = await api.setKeyword(m.account_id, m.folder, m.id, c.keyword, on);
      // Erster lokal gespeicherter Tag eines Kontos: einmal erklären, warum.
      if (local && on && !settings.localTagsNoticed.includes(m.account_id)) {
        settings.localTagsNoticed = [...settings.localTagsNoticed, m.account_id];
        save();
        notice = "Dieses Konto (z. B. Microsoft/Outlook.com) unterstützt keine Tags auf dem Server. Briefkarsten speichert Tags hier daher nur lokal auf diesem Gerät. Auf anderen Geräten und nach dem Verschieben in einen anderen Ordner sind sie nicht sichtbar.";
      }
    } catch (e) {
      apply(before);
      show(e);
    }
  }

  const categoryMenu = (m: MessageSummary) => [
    ...settings.categories.map((c) => {
      const on = hasCategory(m.keywords, c);
      return { label: c.name, color: c.color, checked: on, hint: on ? "✓" : "", action: () => toggleCategory(m, c) };
    }),
    { label: "Tags verwalten …", action: () => (settingsTab = "categories") },
  ];

  const domainOf = (email: string) => email.slice(email.lastIndexOf("@")).toLowerCase();

  function trustSender(entry: string) {
    trustImages(entry);
    notice = `Externe Bilder von ${entry} werden ab jetzt immer geladen. Ändern lässt sich das unter Einstellungen › Datenschutz.`;
    loadRemote();
  }

  /** Nimmt eine Nachricht aus der Liste und wählt die nächste. */
  function takeOut(m: MessageSummary) {
    const list = reachable;
    const i = list.findIndex((x) => x === m);
    const next = i < 0 ? null : (list[i + 1] ?? list[i - 1] ?? null);
    messages = messages.filter((x) => x !== m);
    if (textHits) textHits.list = textHits.list.filter((x) => keyOf(x) !== keyOf(m));
    if (selectedId === keyOf(m)) {
      open = null;
      selectedId = null;
      if (next && !fullView) selectMessage(next);
      else if (fullView) closeFull();
    }
  }

  async function moveTo(m: MessageSummary, target: string) {
    if (isOutbox(m)) return;
    if (target === m.folder) return;
    takeOut(m);
    try {
      const moved = await api.moveMessage(m.account_id, m.folder, m.id, target);
      report(`Verschoben nach „${folderName(m.account_id, target)}“.`, moved);
      await loadFolders(m.account_id);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  async function copyTo(m: MessageSummary, target: string) {
    try {
      await api.copyMessage(m.account_id, m.folder, m.id, target);
      notice = `Kopiert nach „${folderName(m.account_id, target)}“.`;
      api.syncFolder(m.account_id, target).catch(() => {});
    } catch (e) {
      show(e);
    }
  }

  const junkPath = (account: string) => folders[account]?.find((f) => f.role === "junk")?.path;

  const archivePath = (account: string) => folders[account]?.find((f) => f.role === "archive")?.path;

  async function archive(m: MessageSummary) {
    if (isOutbox(m)) return;
    if (m.folder === archivePath(m.account_id)) {
      notice = "Die Nachricht liegt schon im Archiv.";
      return;
    }
    takeOut(m);
    try {
      const moved = await api.archiveMessage(m.account_id, m.folder, m.id);
      await loadFolders(m.account_id);
      report(`Archiviert in „${folderName(m.account_id, moved.target ?? "")}“.`, moved);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  async function snooze(m: MessageSummary, at: Date, unlessReply = false) {
    if (isOutbox(m)) return;
    takeOut(m);
    try {
      await api.snoozeMessage(m.account_id, m.folder, m.id, Math.floor(at.getTime() / 1000), unlessReply);
      await loadFolders(m.account_id);
      const when = at.toLocaleString("de-DE", { weekday: "short", day: "numeric", month: "numeric", hour: "2-digit", minute: "2-digit" });
      notice = unlessReply
        ? `Kommt bis ${when} keine Antwort, liegt die Nachricht dann im Posteingang. Mit Antwort geht sie still zurück in „${folderName(m.account_id, m.folder)}“.`
        : `Bis ${when} in der Wiedervorlage. Danach liegt sie wieder in „${folderName(m.account_id, m.folder)}“.`;
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  const isImap = (accountId: string) => accounts.find((a) => a.id === accountId)?.incoming.protocol === "imap";

  async function junk(m: MessageSummary) {
    if (isOutbox(m)) return;
    const back = m.folder === junkPath(m.account_id);
    takeOut(m);
    try {
      const moved = await api.junkMessage(m.account_id, m.folder, m.id);
      report(back ? "Als „Kein Junk“ in den Posteingang verschoben." : "In „Junk-E-Mail“ verschoben.", moved);
      await loadFolders(m.account_id);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  /** Absender blockieren (nach Rückfrage): künftige Mails landen in allen Konten gelesen in Junk. */
  function blockSender(m: MessageSummary) {
    const email = m.from.email;
    if (!email) return;
    const domain = email.slice(email.lastIndexOf("@"));
    prompt = {
      title: "Absender blockieren",
      text: `Neue Mails von ${email} landen dann in allen Konten gelesen im Junk-Ordner, ohne Benachrichtigung. `
        + "Vorhandene Mails von dieser Adresse wandern aus den Posteingängen ebenfalls dorthin. "
        + "In den Einstellungen unter „Datenschutz“ lässt sich das wieder aufheben.",
      action: "Blockieren",
      danger: true,
      onsubmit: async () => {
        const n = await api.blockSender(email);
        report(n ? `${email} blockiert, ${n === 1 ? "eine Mail" : `${n} Mails`} in Junk verschoben.` : `${email} blockiert.`, null);
        await loadMessages();
      },
      alt: { label: `Ganze Domain ${domain}`, onclick: async () => {
        const n = await api.blockSender(domain);
        report(n ? `${domain} blockiert, ${n === 1 ? "eine Mail" : `${n} Mails`} in Junk verschoben.` : `${domain} blockiert.`, null);
        await loadMessages();
      } },
    };
  }

  // Abbestellte Mails (Konto/Ordner/ID), damit die Leiste danach verschwindet.
  let unsubscribed = $state<string[]>([]);
  const unsubKey = (m: MessageSummary) => `${m.account_id}\u0001${m.folder}\u0001${m.id}`;

  /** Newsletter abbestellen, nach Rückfrage. Bevorzugt Ein-Klick, dann Abmelde-Mail, sonst Webseite. */
  function unsubscribe(m: MessageSummary, u: Unsubscribe) {
    const sender = m.from.name ?? m.from.email;
    const how = u.one_click
      ? "Briefkarsten meldet dich direkt beim Absender ab, ohne eine Webseite zu öffnen."
      : u.mailto
        ? `Briefkarsten schickt dazu eine kurze Abmelde-Mail an ${u.mailto}.`
        : `Der Absender bietet nur eine Webseite zum Abmelden an. Sie öffnet sich im Browser:\n\n${u.https}`;
    prompt = {
      title: "Newsletter abbestellen",
      text: `Keine weiteren Mails von ${sender} über diesen Verteiler erhalten? ${how}`,
      action: u.one_click || u.mailto ? "Abbestellen" : "Webseite öffnen",
      onsubmit: async () => {
        const r = await api.unsubscribe(m.account_id, m.folder, m.id);
        if (r.kind === "open") {
          await api.openLink(r.url);
          return;
        }
        unsubscribed = [...unsubscribed, unsubKey(m)];
        report(r.how === "mail" ? `Abmelde-Mail an ${u.mailto} wird gesendet.` : `Bei ${sender} abgemeldet.`, null);
      },
    };
  }

  // ----- Kontextmenüs, Ordnerauswahl, Eingabedialoge -----
  let ctx = $state<{ x: number; y: number; items: (MenuItem | "sep")[] } | null>(null);
  let picker = $state<{
    title: string; account: string; exclude: string[]; allowTop: boolean; action: string; onpick: (p: string | null) => void;
  } | null>(null);
  // Quelltext-Ansicht einer Mail (Kopfzeilen und Rohdaten).
  let sourceOf = $state<MessageSummary | null>(null);

  let prompt = $state<{
    title: string; text?: string; value?: string; action: string; danger?: boolean; label?: string; secret?: boolean; onsubmit: (v: string) => Promise<void>;
    alt?: { label: string; onclick: () => Promise<void> };
    /** Kleine Zeile mit Link unter dem Text (z. B. Quellenangabe). */
    note?: { text: string; onclick: () => void };
  } | null>(null);

  function pickFolder(m: MessageSummary, copy: boolean) {
    picker = {
      title: copy ? "Kopieren nach" : "Verschieben nach",
      account: m.account_id,
      exclude: copy ? [] : [m.folder],
      allowTop: false,
      action: copy ? "Kopieren" : "Verschieben",
      onpick: (p) => {
        picker = null;
        if (p) (copy ? copyTo : moveTo)(m, p);
      },
    };
  }

  // Druckt die Mail; im Systemdialog lässt sie sich auch als PDF speichern.
  async function printMail(m: MessageSummary) {
    await selectMessage(m);
    if (open && keyOf(open.summary) === keyOf(m)) await printMessage(open).catch(show);
  }

  /** Alle Befehle für eine Mail, für das Rechtsklickmenü und „Mehr“ im Lesebereich. */
  function mailItems(m: MessageSummary): Record<string, MenuItem> {
    const isJunk = m.folder === junkPath(m.account_id);
    const reply = (mode: ComposeMode) => async () => {
      await selectMessage(m);
      startCompose(mode);
    };
    return {
      reply: { label: "Antworten", icon: Reply, action: reply("reply") },
      replyAll: { label: "Allen antworten", icon: ReplyAll, action: reply("reply_all") },
      forward: { label: "Weiterleiten", icon: Forward, action: reply("forward") },
      unread: { label: m.seen ? "Als ungelesen markieren" : "Als gelesen markieren", icon: m.seen ? Mail : MailOpen, action: () => toggleSeen(m) },
      flag: { label: m.flagged ? "Markierung entfernen" : "Markieren", icon: Flag, action: () => toggleFlag(m) },
      snooze: { label: "Wiedervorlage", icon: AlarmClock, disabled: !isImap(m.account_id) || folderName(m.account_id, m.folder) === "Wiedervorlage",
        submenu: [...snoozeOptions().map((o) => ({ label: o.label, hint: o.hint, action: () => snooze(m, o.at) })),
          ...replyReminderOptions().map((o) => ({ label: o.label, hint: o.hint, action: () => snooze(m, o.at, true) }))] },
      category: { label: "Tag", icon: Tag, disabled: !isImap(m.account_id), submenu: categoryMenu(m),
        swatches: categoriesOf(m.keywords, settings.categories).map((c) => c.color) },
      archive: { label: "Archivieren", icon: Archive, action: () => archive(m), hint: "Rücktaste",
        disabled: m.folder === archivePath(m.account_id) },
      move: { label: "Verschieben …", icon: FolderInput, action: () => pickFolder(m, false) },
      copy: { label: "Kopieren …", icon: Copy, action: () => pickFolder(m, true) },
      print: { label: "Drucken / als PDF …", icon: Printer, action: () => printMail(m), hint: "Strg+P" },
      source: { label: "Quellcode anzeigen", icon: CodeXml, action: () => (sourceOf = m), hint: "Strg+U" },
      junk: { label: isJunk ? "Kein Junk" : "Junk", icon: Ban, action: () => junk(m), disabled: !junkPath(m.account_id) },
      block: { label: "Absender blockieren …", icon: UserX, action: () => blockSender(m), disabled: isOutbox(m) || !m.from.email },
      delete: { label: "Löschen", icon: Trash2, action: () => remove(m), danger: true, hint: "Entf" },
    };
  }

  async function mailMenu(e: MouseEvent, m: MessageSummary) {
    e.preventDefault();
    if (isOutbox(m)) return;
    const at = { x: e.clientX, y: e.clientY };
    if (multi && checkedSet.has(keyOf(m))) return bulkMenu(at, checkedMsgs);
    clearChecked();
    if (selectedId !== keyOf(m)) selectMessage(m);
    const defs = mailItems(m);
    const order = menuConf(settings.menus, "context").items;
    if (!order.length) return;
    ctx = { ...at, items: order.flatMap((id, i): (MenuItem | "sep")[] => (sepBefore("context", order, i) ? ["sep", defs[id]] : [defs[id]])) };
  }

  /** „Mehr“ im Lesebereich: alles, was dort nicht schon als Knopf steht. */
  function moreMenu(e: MouseEvent, m: MessageSummary) {
    const defs = mailItems(m);
    const shown = new Set(readerMenu.items);
    // Der Knopf „Antworten“ hat die beiden anderen Antworten schon in seinem Pfeil.
    if (shown.has("reply")) { shown.add("replyAll"); shown.add("forward"); }
    const items: (MenuItem | "sep")[] = [];
    let last = 0;
    for (const { id, group } of menuDef("context").items) {
      if (shown.has(id)) continue;
      if (items.length && group !== last) items.push("sep");
      last = group;
      items.push(defs[id]);
    }
    if (showMailTheme && !shown.has("mailTheme")) items.push("sep", { label: openLight ? "Mail dunkel anzeigen" : "Mail hell anzeigen", icon: openLight ? Moon : Sun, action: toggleMailLight });
    menuBelow(e, items);
  }

  const parentOf = (f: Folder) => {
    const d = f.delimiter;
    const i = d ? f.path.lastIndexOf(d) : -1;
    return i > 0 ? f.path.slice(0, i) : null;
  };

  function newFolder(account: string, parent: string | null) {
    prompt = {
      title: parent ? `Neuer Ordner in „${folderName(account, parent)}“` : "Neuer Ordner",
      value: "",
      action: "Anlegen",
      onsubmit: async (name) => {
        await api.createFolder(account, parent, name);
        await loadFolders(account);
      },
    };
  }

  /** Nach Umbenennen/Verschieben/Löschen: angezeigten Ordner nachziehen. */
  async function afterFolderChange(account: string, oldPath: string, newPath: string | null) {
    const delimiter = folders[account]?.find((f) => f.path === oldPath)?.delimiter;
    if (newPath && newPath !== oldPath) moveFolderSettings(account, oldPath, newPath, delimiter);
    await loadFolders(account);
    if (current?.account === account && current.folder === oldPath) {
      const inbox = folders[account]?.find((f) => f.role === "inbox")?.path;
      const next = newPath ?? inbox;
      if (next) await selectFolder(account, next);
    }
  }

  function folderMenu(e: MouseEvent, account: string, f: Folder) {
    e.preventDefault();
    const own = f.role === "other";
    ctx = {
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: "Neuer Unterordner …", icon: FolderPlus, action: () => newFolder(account, f.path) },
        "sep",
        {
          label: "Umbenennen …", icon: FolderPen, disabled: f.role === "inbox",
          action: () =>
            (prompt = {
              title: `„${folderName(account, f.path)}“ umbenennen`,
              value: f.name,
              action: "Umbenennen",
              onsubmit: async (name) => {
                if (name === f.name) return;
                const to = await api.renameFolder(account, f.path, parentOf(f), name);
                await afterFolderChange(account, f.path, to);
              },
            }),
        },
        {
          label: "Verschieben …", icon: FolderTree, disabled: f.role === "inbox",
          action: () =>
            (picker = {
              title: `„${folderName(account, f.path)}“ verschieben nach`,
              account,
              exclude: [f.path],
              allowTop: true,
              action: "Verschieben",
              onpick: async (p) => {
                picker = null;
                if (p === parentOf(f)) return;
                try {
                  const to = await api.renameFolder(account, f.path, p, f.name);
                  await afterFolderChange(account, f.path, to);
                } catch (err) {
                  show(err);
                }
              },
            }),
        },
        { label: "Jetzt abgleichen", icon: RotateCw, action: () => api.syncFolder(account, f.path).catch(show) },
        // Zähler wie in Outlook je Ordner wählbar: ungelesene oder alle Elemente [n].
        folderCountMode(account, f.path, f.role) === "total"
          ? { label: "Anzahl ungelesener Elemente anzeigen", icon: Mail, action: () => setFolderCountMode(account, f.path, f.role, "unread") }
          : { label: "Gesamtanzahl der Elemente anzeigen", icon: Hash, action: () => setFolderCountMode(account, f.path, f.role, "total") },
        folderHidden(account, f.path, null)
          ? { label: "Wieder einblenden", icon: Eye, action: () => setFolderHidden(account, f.path, false) }
          : folderHidden(account, f.path, f.delimiter)
            ? { label: "Elternordner ist ausgeblendet", icon: EyeOff, disabled: true, action: () => {} }
            : { label: "Ausblenden (unter „Mehr“)", icon: EyeOff, disabled: f.role === "inbox", action: () => setFolderHidden(account, f.path, true) },
        orderMenu(account, f.path),
        {
          label: "Ordnerfarbe", value: settings.folderColors[account]?.[f.path] ?? null,
          colors: ACCENTS.map((c) => ({ id: c.id, color: c.color, name: c.name })),
          pick: (id) => setFolderColor(account, f.path, id as Accent | null),
        },
        "sep",
        {
          label: "Alle als gelesen markieren", icon: MailCheck, disabled: f.unread === 0,
          action: async () => {
            try {
              await api.markFolderSeen(account, f.path);
            } catch (err) {
              show(err);
            }
            await refreshAfter(account, f.path);
          },
        },
        ...(f.role === "trash" || f.role === "junk"
          ? [{
              label: "Ordner leeren …", icon: BrushCleaning, danger: true, disabled: f.total === 0,
              action: () =>
                (prompt = {
                  title: `„${folderName(account, f.path)}“ leeren?`,
                  text: `Alle ${f.total > 0 ? f.total + " " : ""}Nachrichten in diesem Ordner werden auf dem Server endgültig gelöscht. Das lässt sich nicht rückgängig machen.`,
                  action: "Endgültig löschen",
                  danger: true,
                  onsubmit: async () => {
                    await api.emptyFolder(account, f.path);
                    if (open && open.summary.account_id === account && open.summary.folder === f.path) open = null;
                    clearChecked();
                    await refreshAfter(account, f.path);
                  },
                }),
            }]
          : []),
        "sep",
        {
          label: "Ordner löschen …", icon: FolderX, danger: true, disabled: !own,
          action: () =>
            (prompt = {
              title: `Ordner „${folderName(account, f.path)}“ löschen?`,
              text: "Der Ordner, seine Unterordner und alle darin enthaltenen Nachrichten werden auf dem Server endgültig gelöscht. Das lässt sich nicht rückgängig machen.",
              action: "Endgültig löschen",
              danger: true,
              onsubmit: async () => {
                await api.deleteFolder(account, f.path);
                await afterFolderChange(account, f.path, null);
              },
            }),
        },
      ],
    };
  }

  function toggleMore(id: string) {
    settings.moreOpen = settings.moreOpen.includes(id) ? settings.moreOpen.filter((x) => x !== id) : [...settings.moreOpen, id];
    save();
  }

  // Akzentfarbe je Konto: das angezeigte Konto (in „Alle Posteingänge“ das der geöffneten Mail).
  $effect(() => {
    void settings.accountAccent;
    void JSON.stringify(settings.accountColors);
    void settings.accent;
    // Kalender und Kontakte behalten die Farbe des zuletzt angezeigten Kontos.
    if (view !== "mail") return;
    setActiveAccount(unified ? (open?.summary.account_id ?? null) : (current?.account ?? null));
  });

  // Nach „alle gelesen“ oder „leeren“: Zähler und, falls angezeigt, die Liste neu laden.
  async function refreshAfter(account: string, path: string) {
    await loadFolders(account).catch(show);
    if (unified || (current?.account === account && current.folder === path)) await loadMessages().catch(show);
  }

  function accountMenu(e: MouseEvent, a: Account) {
    e.preventDefault();
    // Oberste Ebene, nicht im Stammordner: Gmail erlaubt unter [Gmail] keine eigenen Ordner.
    ctx = {
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: "Neuer Ordner …", icon: FolderPlus, action: () => newFolder(a.id, null) },
        { label: "Alle Ordner abgleichen", icon: RotateCw, action: () => sync() },
        ...(a.incoming.protocol === "imap" ? [{ label: "Regeln …", icon: ListFilterIcon, action: () => (settingsTab = "rules") }] : []),
        ...(a.incoming.protocol === "imap" ? [{ label: "PST-Datei importieren …", icon: FileUp, action: () => (pstDialog = { account: a.id }) }] : []),
      ],
    };
  }

  // ----- Ziehen und Ablegen: Mail auf einen Ordner (Strg = kopieren) -----
  let dragged = $state<MessageSummary | null>(null);
  // Beim Ziehen einer ausgewählten Nachricht: alle ausgewählten.
  let draggedMany: MessageSummary[] = [];
  let dropTarget = $state<string | null>(null);

  // Statt des großen Bildes der ganzen Zeile folgt dem Zeiger ein eigenes Element, das von
  // Zeilengröße auf ein kleines Kärtchen (Absenderbild und Absender in einer Zeile) schrumpft.
  // So bleiben die Zielordner sichtbar.
  let ghost = $state<{ x: number; y: number; w: number; h: number; dx: number; dy: number; small: boolean; m: MessageSummary; count: number } | null>(null);
  const blankDrag = typeof Image === "function" ? Object.assign(new Image(), { src: "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7" }) : null;

  function dragStart(e: DragEvent, m: MessageSummary) {
    if (isOutbox(m)) return e.preventDefault();
    dragged = m;
    draggedMany = multi && checkedSet.has(keyOf(m)) ? checkedMsgs.filter((x) => x.account_id === m.account_id) : [];
    e.dataTransfer?.setData("text/plain", m.subject);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "copyMove";
    const row = (e.currentTarget as HTMLElement | null)?.getBoundingClientRect();
    if (row && blankDrag && e.dataTransfer) {
      e.dataTransfer.setDragImage(blankDrag, 0, 0);
      ghost = { x: e.clientX, y: e.clientY, w: row.width, h: row.height, dx: e.clientX - row.left, dy: e.clientY - row.top, small: false, m, count: Math.max(1, draggedMany.length) };
      requestAnimationFrame(() => requestAnimationFrame(() => ghost && (ghost.small = true)));
    }
  }

  function dragMove(e: DragEvent) {
    // Manche Systeme melden zum Schluss 0/0; die letzte Lage behalten.
    if (!ghost || (e.clientX === 0 && e.clientY === 0)) return;
    ghost.x = e.clientX;
    ghost.y = e.clientY;
  }

  // ----- Ordnerleiste einklappen: schmale Leiste mit Ordner-Symbolen -----
  const RAIL = 48;
  // In schmalen Fenstern klappt die Leiste von selbst ein; aufklappen geht dort nur vorübergehend.
  let railOpen = $state(false);
  const narrow = $derived(winW < NARROW);
  const rail = $derived(settings.foldersCollapsed || (narrow && !railOpen));
  $effect(() => { if (!narrow) railOpen = false; });
  function setRail(on: boolean) {
    railOpen = !on;
    if (narrow && !settings.foldersCollapsed) return;
    settings.foldersCollapsed = on;
    if (!on && settings.folderWidth < 180) settings.folderWidth = 220;
    save();
  }
  /** Klick auf ein Konto: breit klappt es auf und zu, schmal öffnet es den Posteingang. */
  function openAccount(id: string) {
    if (!rail) return toggleAccount(id);
    const inbox = folders[id]?.find((f) => f.role === "inbox")?.path;
    if (inbox) selectFolder(id, inbox);
  }
  /** Schmal stehen nur die Ordner des angezeigten Kontos in der Leiste. */
  const railAccount = $derived(unified ? null : (current?.account ?? null));
  // Hinweis-Pfeile, wenn in der schmalen Leiste oben oder unten noch Symbole versteckt sind.
  let railUp = $state(false);
  let railDown = $state(false);
  function railScroll() {
    if (!folderNav || !rail) { railUp = railDown = false; return; }
    railUp = folderNav.scrollTop > 2;
    railDown = folderNav.scrollTop + folderNav.clientHeight < folderNav.scrollHeight - 2;
  }
  $effect(() => {
    void [rail, covered, railAccount, accounts.length, ...Object.values(folders).map((l) => l?.length)];
    if (!folderNav) return;
    const nav = folderNav;
    const ro = new ResizeObserver(() => railScroll());
    ro.observe(nav);
    requestAnimationFrame(railScroll);
    return () => ro.disconnect();
  });

  // ----- Konten in der Ordnerleiste per Ziehen umsortieren -----
  let acctDrag = $state<string | null>(null);
  /** Einfügestelle: vor dem Konto mit diesem Index (accounts.length = ans Ende). */
  let acctDropAt = $state<number | null>(null);

  function acctDragStart(e: DragEvent, id: string) {
    if (accounts.length < 2) return e.preventDefault();
    acctDrag = id;
    e.dataTransfer?.setData("text/plain", accounts.find((a) => a.id === id)?.email ?? "");
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }

  function acctDragOver(e: DragEvent) {
    if (!acctDrag || !folderNav) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    const heads = [...folderNav.querySelectorAll<HTMLElement>(".acct")];
    const i = heads.findIndex((h) => { const r = h.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
    acctDropAt = i < 0 ? accounts.length : i;
  }

  async function acctDrop(e: DragEvent) {
    if (!acctDrag) return;
    e.preventDefault();
    const id = acctDrag, at = acctDropAt;
    acctDrag = null;
    acctDropAt = null;
    if (at === null) return;
    const from = accounts.findIndex((a) => a.id === id);
    const next = accounts.filter((a) => a.id !== id);
    next.splice(at > from ? at - 1 : at, 0, accounts[from]);
    if (next.every((a, i) => a.id === accounts[i].id)) return;
    accounts = next;
    try { await api.reorderAccounts(next.map((a) => a.id)); } catch (err) { show(err); await reloadAll(); }
  }

  // ----- Ordner innerhalb ihres Kontos per Ziehen anordnen -----
  let folderDrag = $state<{ account: string; path: string } | null>(null);
  /** Einfügestelle: vor oder hinter einem Geschwisterordner, oder „Mehr“ (ausblenden). */
  let folderDropAt = $state<{ target: string; after: boolean; hide: boolean; y: number; left: number } | "more" | null>(null);

  /** Alle Ordner eines Kontos samt Postausgang in der eingestellten Reihenfolge. */
  function folderTree(id: string): FolderView[] {
    const list = arrange(folders[id] ?? [], rootOf(id));
    if (!list.length) return list;
    const out: Folder = { account_id: id, path: api.OUTBOX, name: "Postausgang", role: "other", unread: outboxOf(id).length, total: 0, delimiter: null };
    return orderFolders(withOutbox(list, { folder: out, label: "Postausgang", depth: 0 }), settings.folderOrder[id]);
  }
  const viewHidden = (id: string, v: FolderView) =>
    v.folder.path === api.OUTBOX ? !settings.outboxShown.includes(id) : folderHidden(id, v.folder.path, v.folder.delimiter);
  function setViewHidden(id: string, path: string, hidden: boolean) {
    if (path === api.OUTBOX) setOutboxHidden(id, hidden);
    else setFolderHidden(id, path, hidden);
  }
  /** Kurzhinweis einer Ordnerzeile: schmal der Name, breit nur ein Pfad, der mehr verrät als der Name. */
  function rowTitle(v: FolderView): string | undefined {
    if (rail) return v.label;
    if (v.folder.path === api.OUTBOX) return "Hier warten Mails, die noch nicht gesendet wurden";
    if (v.folder.role !== "other") return v.label;
    return decodeUtf7(v.folder.path);
  }

  function folderDragStart(e: DragEvent, account: string, v: FolderView) {
    e.stopPropagation();
    folderDrag = { account, path: v.folder.path };
    e.dataTransfer?.setData("text/plain", v.label);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }

  function folderDragOver(e: DragEvent) {
    if (!folderDrag || !folderNav) return;
    const { account, path } = folderDrag;
    const over = e.target as Element;
    const inbox = folders[account]?.find((f) => f.path === path)?.role === "inbox";
    folderDropAt = null;
    if (over.closest<HTMLElement>("[data-more]")?.dataset.more === account && !inbox) {
      e.preventDefault();
      folderDropAt = "more";
      return;
    }
    const row = over.closest<HTMLElement>("[data-folder]");
    if (!row || row.dataset.account !== account) return;
    const views = folderTree(account);
    const target = siblingAt(views, path, row.dataset.folder!);
    const hide = row.dataset.hidden === "1";
    if (!target || target === path || (hide && inbox)) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    // Ein aufgeklappter Ordner zählt samt Unterordnern als ein Block.
    const block = [...folderNav.querySelectorAll<HTMLElement>("[data-folder]")].filter((r) =>
      r.dataset.account === account && r.dataset.hidden === row.dataset.hidden && siblingAt(views, path, r.dataset.folder!) === target);
    const top = block[0].getBoundingClientRect().top, bottom = block[block.length - 1].getBoundingClientRect().bottom;
    const after = e.clientY > (top + bottom) / 2;
    const nav = folderNav.getBoundingClientRect();
    const depth = views.find((v) => v.folder.path === path)?.depth ?? 0;
    folderDropAt = { target, after, hide, y: (after ? bottom : top) - nav.top + folderNav.scrollTop - 1, left: 8 + depth * 20 };
  }

  function folderDrop(e: DragEvent) {
    if (!folderDrag) return;
    e.preventDefault();
    const { account, path } = folderDrag, at = folderDropAt;
    folderDrag = null;
    folderDropAt = null;
    if (!at) return;
    const views = folderTree(account);
    const v = views.find((x) => x.folder.path === path);
    if (!v) return;
    const hide = at === "more" || at.hide;
    if (viewHidden(account, v) !== hide) setViewHidden(account, path, hide);
    if (at !== "more") setFolderOrder(account, moveFolder(views, path, at.target, at.after));
  }

  /** Dasselbe ohne Ziehen: ein Platz nach oben oder unten, unter den Ordnern, die im selben Abschnitt stehen. */
  function orderMenu(account: string, path: string): MenuItem {
    const views = folderTree(account);
    const at = (p: string) => views.find((v) => v.folder.path === p)!;
    const hidden = viewHidden(account, at(path));
    const level = siblings(views, path).filter((p) => viewHidden(account, at(p)) === hidden);
    const i = level.indexOf(path);
    const move = (to: number) => () => setFolderOrder(account, moveFolder(views, path, level[to], to > i));
    return {
      label: "Anordnen", icon: ArrowDownUp,
      submenu: [
        ...(i > 0 ? [{ label: "Nach oben", action: move(i - 1) }, { label: "Ganz nach oben", action: move(0) }] : []),
        ...(i < level.length - 1 ? [{ label: "Nach unten", action: move(i + 1) }, { label: "Ganz nach unten", action: move(level.length - 1) }] : []),
        { label: "Standard für alle Ordner", action: () => setFolderOrder(account, null) },
      ],
    };
  }

  function outboxMenu(e: MouseEvent, account: string) {
    e.preventDefault();
    const hidden = !settings.outboxShown.includes(account);
    ctx = {
      x: e.clientX, y: e.clientY,
      items: [
        hidden
          ? { label: "Immer einblenden", icon: Eye, action: () => setOutboxHidden(account, false) }
          : { label: "Ausblenden (unter „Mehr“)", icon: EyeOff, action: () => setOutboxHidden(account, true) },
        orderMenu(account, api.OUTBOX),
      ],
    };
  }

  function dragOver(e: DragEvent, account: string, path: string) {
    if (!dragged || dragged.account_id !== account || dragged.folder === path || path === api.OUTBOX) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = e.ctrlKey ? "copy" : "move";
    dropTarget = `${account}\u0000${path}`;
  }

  function drop(e: DragEvent, path: string) {
    if (!dragged) return;
    e.preventDefault();
    const m = dragged;
    const many = draggedMany;
    dragged = null;
    draggedMany = [];
    dropTarget = null;
    if (many.length > 1) (e.ctrlKey ? bulkCopyTo : bulkMoveTo)(many, path);
    else if (m) (e.ctrlKey ? copyTo : moveTo)(m, path);
  }

  async function remove(m: MessageSummary) {
    if (isOutbox(m)) return cancelOutbox(m);
    takeOut(m);
    try {
      const moved = await api.deleteMessage(m.account_id, m.folder, m.id);
      report(moved.target ? "In „Gelöschte Elemente“ verschoben." : "Endgültig gelöscht.", moved);
      await loadFolders(m.account_id);
    } catch (e) {
      show(e);
      await loadMessages();
    }
  }

  // Befehle für das Suchfeld (Strg+F, Strg+K), jedes Mal frisch aus dem aktuellen Zustand gebaut.
  function paletteCommands(): Command[] {
    const cmds: Command[] = [];
    const shortcuts: Partial<Record<ActionId, string>> = { delete: "Entf", archive: "Rücktaste", print: "Strg+P" };
    for (const item of ACTIONS) {
      cmds.push({ id: `do:${item.id}`, label: item.label, group: "Befehle", shortcut: shortcuts[item.id],
        disabled: actionDisabled(item.id), run: () => runAction(item.id) });
    }
    cmds.push({ id: "go:calendar", label: "Kalender", group: "Gehe zu", keywords: "termine", run: () => (view = "calendar") });
    cmds.push({ id: "go:contacts", label: "Kontakte", group: "Gehe zu", keywords: "adressbuch personen", run: () => (view = "contacts") });
    if (selected) {
      const m = selected;
      cmds.push({ id: "do:junk", label: "Als Junk markieren", group: "Befehle", keywords: "spam", run: () => junk(m) });
      cmds.push({ id: "do:move", label: "Verschieben …", group: "Befehle", run: () => pickFolder(m, false) });
      cmds.push({ id: "do:copy", label: "Kopieren …", group: "Befehle", run: () => pickFolder(m, true) });
      if (isImap(m.account_id)) {
        for (const c of settings.categories) {
          cmds.push({ id: `cat:${c.keyword}`, label: `${hasCategory(m.keywords, c) ? "Tag entfernen" : "Tag"}: ${c.name}`,
            group: "Tags", keywords: "markierung farbe label schlagwort", run: () => toggleCategory(m, c) });
        }
      }
      cmds.push({ id: "do:source", label: "Quellcode anzeigen", group: "Befehle", shortcut: "Strg+U",
        keywords: "quelltext header kopfzeilen roh eml", run: () => (sourceOf = m) });
    }
    const multi = accounts.length > 1;
    if (multi) cmds.push({ id: "go:unified", label: "Alle Posteingänge", group: "Gehe zu", run: () => selectUnified() });
    for (const a of accounts) {
      for (const f of folders[a.id] ?? []) {
        const name = folderName(a.id, f.path);
        cmds.push({ id: `go:${a.id}:${f.path}`, label: multi ? `${name} · ${a.email}` : name,
          group: "Gehe zu", keywords: `ordner ${decodeUtf7(f.path)}`, run: () => selectFolder(a.id, f.path) });
      }
    }
    if (selected) {
      const m = selected;
      for (const f of folders[m.account_id] ?? []) {
        if (f.path === m.folder) continue;
        cmds.push({ id: `mv:${f.path}`, label: `Verschieben nach ${folderName(m.account_id, f.path)}`, group: "Verschieben",
          keywords: decodeUtf7(f.path), run: () => moveTo(m, f.path) });
      }
    }
    const theme = (t: typeof settings.theme) => () => { settings.theme = t; applyAppearance(); save(); };
    cmds.push(
      { id: "set:light", label: "Heller Modus", group: "Darstellung", keywords: "hell tag theme", run: theme("light") },
      { id: "set:dark", label: "Dunkler Modus", group: "Darstellung", keywords: "dunkel nacht theme", run: theme("dark") },
      { id: "set:system", label: "Modus wie System", group: "Darstellung", keywords: "theme automatisch", run: theme("system") },
      { id: "set:day", label: settings.dayColumn ? "Tagesspalte ausblenden" : "Tagesspalte einblenden", group: "Darstellung", keywords: "kalender termine kontakt spalte", run: toggleDay },
      { id: "set:auto", label: "Mailliste automatisch", group: "Darstellung", keywords: "ansicht karten tabelle", run: () => setListMode("auto") },
      { id: "set:cards", label: "Mailliste als Karten", group: "Darstellung", keywords: "ansicht", run: () => setListMode("cards") },
      { id: "set:table", label: "Mailliste als Tabelle", group: "Darstellung", keywords: "ansicht spalten", run: () => setListMode("table") },
      { id: "do:quit", label: "Briefkarsten beenden", group: "Befehle", keywords: "schließen ende", run: () => void requestQuit() },
      { id: "set:general", label: "Allgemeine Einstellungen", group: "Einstellungen", keywords: "benachrichtigungen senden rückgängig updates", run: () => (settingsTab = "general") },
      { id: "set:appearance", label: "Darstellung anpassen", group: "Einstellungen", keywords: "farbe akzent schrift avatare tabelle karten lesebereich fensterleiste titelleiste", run: () => (settingsTab = "appearance") },
      { id: "set:menus", label: "Ansicht anpassen", group: "Einstellungen", keywords: "menüs knöpfe rechtsklick spalten tabelle", run: () => (settingsTab = "menus") },
      { id: "set:privacy", label: "Datenschutz", group: "Einstellungen", keywords: "bilder links prüfen safe browsing phishing", run: () => (settingsTab = "privacy") },
      { id: "set:accounts", label: "Konten verwalten", group: "Einstellungen", run: () => (settingsTab = "accounts") },
      { id: "set:categories", label: "Tags verwalten", group: "Einstellungen", keywords: "farbe markierung label schlagwort", run: () => (settingsTab = "categories") },
      { id: "set:rules", label: "Regeln verwalten", group: "Einstellungen", keywords: "filter sortieren automatisch verschieben", run: () => (settingsTab = "rules") },
      { id: "set:add", label: "Konto hinzufügen", group: "Einstellungen", disabled: !status?.ready, run: () => (showDialog = true) },
      { id: "do:game", label: "Starte Briefkarsten Simulator", group: "Befehle", keywords: "spiel minispiel postbote game", run: () => (game = true) },
      { id: "do:pst", label: "PST-Datei importieren …", group: "Befehle", keywords: "outlook import datendatei archiv", disabled: !status?.ready, run: () => (pstDialog = {}) },
    );
    return cmds;
  }

  // Entf löscht, Rücktaste archiviert die ausgewählte Nachricht, außer beim Tippen.
  function globalKeys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z" && toast?.undo.length && !compose
      && !(e.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) {
      e.preventDefault();
      undoLast();
      return;
    }
    if (game) return;
    if (isSearchKey(e)) {
      e.preventDefault();
      if (!compose && !showDialog && !editAccount && !prompt && !picker) {
        view = "mail";
        settingsTab = null;
        fullView = false;
        clearChecked();
        void tick().then(() => { searchField?.focus(); searchField?.select(); });
      }
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "p") {
      // Nie den Druck der ganzen App-Oberfläche zulassen.
      e.preventDefault();
      if (selected && view === "mail" && !compose && !settingsTab && !showDialog) printMail(selected);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "u") {
      e.preventDefault();
      if (selected && view === "mail" && !compose && !settingsTab && !showDialog && !isOutbox(selected)) sourceOf = selected;
      return;
    }
    if (!(e.target as HTMLElement).closest("input, textarea, select, [contenteditable]")) secret(e);
    const busy = compose || pop || settingsTab || showDialog || editAccount || ctx || picker || prompt || view !== "mail";
    const inField = (e.target as HTMLElement).closest("input, textarea, select, [contenteditable]");
    if (!busy && !inField && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a" && visible.length && !fullView) {
      e.preventDefault();
      checkAll();
      return;
    }
    if (!busy && !inField && arrowNav(e)) {
      e.preventDefault();
      return;
    }
    if (e.key === "Escape" && checked.length && !busy) {
      clearChecked();
      return;
    }
    if (multi && !busy && !inField && (e.key === "Delete" || e.key === "Backspace")) {
      e.preventDefault();
      if (e.key === "Delete") bulkDelete(checkedMsgs);
      else bulkArchive(checkedMsgs);
      return;
    }
    if ((e.key !== "Delete" && e.key !== "Backspace") || !selected || compose || settingsTab || showDialog || editAccount || ctx || picker || prompt || view !== "mail") return;
    const t = e.target as HTMLElement;
    if (t.closest("input, textarea, select, [contenteditable]")) return;
    e.preventDefault();
    if (e.key === "Delete") remove(selected);
    else archive(selected);
  }

  /** Pfeil hoch/runter: in der Ordnerleiste den Ordner wechseln, sonst die Mail in der Liste.
   *  Im Lesebereich bleibt es beim Scrollen. */
  function arrowNav(e: KeyboardEvent): boolean {
    if ((e.key !== "ArrowDown" && e.key !== "ArrowUp") || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return false;
    const t = e.target as HTMLElement;
    if (t.closest(".reader, .searchmenu, .day-column, [role=dialog]")) return false;
    const dir = e.key === "ArrowDown" ? 1 : -1;
    if (t.closest(".folders")) {
      const items = [...(folderNav?.querySelectorAll<HTMLButtonElement>(".folder") ?? [])];
      let i = items.indexOf(t.closest(".folder") as HTMLButtonElement);
      if (i < 0) i = items.findIndex((b) => b.classList.contains("active"));
      const next = items[i + dir];
      if (next) {
        next.click();
        next.focus();
      }
      return true;
    }
    if (fullView || !reachable.length) return false;
    const i = reachable.findIndex((m) => keyOf(m) === selectedId);
    const next = i < 0 ? reachable[0] : reachable[i + dir];
    if (!next) return true;
    if (checked.length) clearChecked();
    if (paneOff) selectedId = keyOf(next);
    else selectMessage(next);
    tick().then(() => revealRow(keyOf(next))).then((row) => row?.focus({ preventScroll: true }));
    return true;
  }

  const actionDisabled = (id: ActionId) =>
    selected && isOutbox(selected) && id !== "new" && id !== "sync" ? id !== "delete"
    : multi && (id === "delete" || id === "flag" || id === "unread") ? false
    : multi && id === "archive" ? checkedMsgs.every((m) => m.folder === archivePath(m.account_id))
    : multi && (id === "reply" || id === "replyAll" || id === "forward") ? true
    : id === "new" ? !accounts.length
    : id === "sync" ? !status?.ready
    : multi && (id === "category" || id === "snooze" || id === "print") ? true
    : id === "category" || id === "snooze" ? !selected || !isImap(selected.account_id)
      || (id === "snooze" && folderName(selected.account_id, selected.folder) === "Wiedervorlage")
    : id === "print" ? !selected
    : id === "delete" || id === "flag" || id === "unread" ? !selected
    : id === "archive" ? !selected || selected.folder === archivePath(selected.account_id)
    : !open;

  // Knöpfe mit Auswahlliste öffnen ein Menü unter dem Knopf.
  // Anpassbare Menüs (Einstellungen → Menüs).
  /** Beschriftete Knöpfe links im Lesebereich; alle anderen stehen als Symbole rechts. */
  const MAIN_ACTIONS = ["reply", "replyAll", "forward"];
  const readerMenu = $derived(menuConf(settings.menus, "reader"));

  // Dunkler Modus der App (für den Sonne/Mond-Knopf über HTML-Mails).
  const darkMedia = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
  let sysDark = $state(darkMedia?.matches ?? false);
  $effect(() => {
    if (!darkMedia) return;
    const on = (e: MediaQueryListEvent) => (sysDark = e.matches);
    darkMedia.addEventListener("change", on);
    return () => darkMedia.removeEventListener("change", on);
  });
  // Kleine Fenster an Knöpfen: Ansicht, Filter und Sortierung, Spalten.
  let pop = $state<{ kind: "view" | "filter" | "columns" | "schedule"; m?: MessageSummary; at: { left: number; right: number; top: number; bottom: number } } | null>(null);
  function openPop(kind: "view" | "filter", e: MouseEvent) {
    e.preventDefault();
    pop = pop?.kind === kind ? null : { kind, at: (e.currentTarget as HTMLElement).getBoundingClientRect() };
  }
  const popKeep = (e: MouseEvent) => { if (pop) e.stopPropagation(); };
  function setListMode(m: typeof settings.listMode) { settings.listMode = m; save(); }
  function setPane(p: ReadingPane) {
    settings.readingPane = p;
    save();
    // Eine offene Mail wandert in den Lesebereich zurück, statt über der Liste zu bleiben.
    if (p !== "off") fullView = false;
  }
  function toggleDay() { settings.dayColumn = !settings.dayColumn; save(); }
  const PANES: { id: ReadingPane; label: string }[] = [{ id: "right", label: "Rechts" }, { id: "bottom", label: "Unten" }, { id: "off", label: "Aus" }];
  const LIST_MODES: { id: typeof settings.listMode; label: string }[] = [{ id: "auto", label: "Automatisch" }, { id: "cards", label: "Karten" }, { id: "table", label: "Tabelle" }];
  /** Gesendet, Entwürfe und Postausgang zeigen Empfänger statt Absender. */
  const listRecipients = $derived(!results && !!current && (current.folder === api.OUTBOX || ["sent", "drafts"].includes(currentFolderInfo?.role ?? "")));
  const listTitle = $derived(results ? "Suchergebnisse" : unified ? "Alle Posteingänge" : current ? folderName(current.account, current.folder) : "Posteingang");
  const unreadShown = $derived(visible.filter((m) => !m.seen).length);
  /** Ungelesene des ganzen Ordners, nicht nur der schon geladenen Mails. */
  const unreadCount = $derived(results || filter.trim() ? unreadShown : unified ? unifiedUnread : (currentFolderInfo?.unread ?? unreadShown));
  // Die Tagesspalte weicht, wenn sonst für Liste und Mail kein Platz bleibt.
  const showDay = $derived(settings.dayColumn && winW >= 900);

  const appDark = $derived(settings.theme === "dark" || (settings.theme === "system" && sysDark));
  /** Die geöffnete Mail wird gerade abgedunkelt bzw. auf Wunsch hell gezeigt. */
  const openLight = $derived(!!open && settings.mailLight.includes(mailKey(open)));
  const showMailTheme = $derived(!!open?.html && appDark && !settings.mailWhite);
  function toggleMailLight() {
    if (!open) return;
    settings.mailLight = toggleLight(settings.mailLight, mailKey(open));
    save();
  }
  const hoverMenu = $derived(menuConf(settings.menus, "hover"));
  const bulkMenuConf = $derived(menuConf(settings.menus, "bulk"));
  const sepBefore = (id: MenuId, items: string[], i: number) => i > 0 && groupOf(id, items[i]) !== groupOf(id, items[i - 1]);
  function snoozeMenuFor(e: MouseEvent, m: MessageSummary) {
    menuBelow(e, snoozeOptions().map((o) => ({ label: o.label, hint: o.hint, icon: AlarmClock, action: () => snooze(m, o.at) })));
  }
  function categoryMenuFor(e: MouseEvent, m: MessageSummary) {
    menuBelow(e, categoryMenu(m).map((s) => ("color" in s
      ? { label: s.label, color: s.color, checked: s.checked, action: s.action }
      : { label: s.label, icon: Tag, action: s.action })));
  }

  function menuBelow(e: MouseEvent | undefined, items: (MenuItem | "sep")[]) {
    const r = (e?.currentTarget as HTMLElement | undefined)?.getBoundingClientRect();
    ctx = { x: r ? r.left : window.innerWidth / 2 - 100, y: r ? r.bottom + 4 : 80, items };
    e?.stopPropagation();
  }

  function runAction(id: ActionId, e?: MouseEvent) {
    if (id === "category" && selected) {
      const m = selected;
      return menuBelow(e, categoryMenu(m).map((s) => ("color" in s
        ? { label: s.label, color: s.color, checked: s.checked, action: s.action }
        : { label: s.label, icon: Tag, action: s.action })));
    }
    if (id === "snooze" && selected) {
      const m = selected;
      return menuBelow(e, snoozeOptions().map((o) => ({ label: o.label, hint: o.hint, icon: AlarmClock, action: () => snooze(m, o.at) })));
    }
    if (id === "print") {
      if (selected) printMail(selected);
      return;
    }
    if (id === "new") startCompose("new");
    else if (id === "reply") startCompose("reply");
    else if (id === "replyAll") startCompose("reply_all");
    else if (id === "forward") startCompose("forward");
    else if (id === "sync") sync();
    else if (multi) {
      const ms = checkedMsgs;
      if (id === "delete") bulkDelete(ms);
      else if (id === "archive") bulkArchive(ms);
      else if (id === "flag") bulkFlag(ms, ms.some((m) => !m.flagged));
      else bulkSeen(ms, ms.some((m) => m.seen) ? false : true);
    }
    else if (selected) {
      if (id === "delete") remove(selected);
      else if (id === "archive") archive(selected);
      else if (id === "flag") toggleFlag(selected);
      else toggleSeen(selected);
    }
  }

  async function reloadAll() {
    accounts = await api.listAccounts();
    for (const a of accounts) await loadFolders(a.id);
    await loadOutbox();
  }

  // Postausgang: Mails, die ohne Verbindung noch nicht gesendet wurden.
  let outbox = $state<api.OutboxEntry[]>([]);
  const outboxOf = (id: string) => outbox.filter((o) => o.account_id === id);
  async function loadOutbox() {
    outbox = await api.listOutbox().catch(() => outbox);
    if (current?.folder === api.OUTBOX && !results) {
      messages = outboxRows(current.account);
      // Gesendet oder abgebrochen: Leseansicht leeren.
      if (open && isOutbox(open.summary) && !messages.some((m) => m.id === open!.summary.id)) {
        open = null;
        selectedId = null;
      }
    }
  }
  const isOutbox = (m: MessageSummary) => m.folder === api.OUTBOX;
  const outboxNo = (m: MessageSummary) => Number(m.id.slice("outbox:".length));
  /** Wartende Mails als Listeneinträge (Empfänger, Betreff, Zeit, ggf. letzter Fehler). */
  function outboxRows(account: string): MessageSummary[] {
    const a = accounts.find((x) => x.id === account);
    return outboxOf(account).map((o) => {
      const first = o.recipients[0] ?? "?";
      return {
        id: `outbox:${o.id}`, account_id: o.account_id, folder: api.OUTBOX,
        from: { name: a?.display_name ?? null, email: a?.email ?? "" },
        subject: o.subject, preview: o.last_error.startsWith("Möglicherweise gesendet") ? o.last_error
          : o.last_error ? `Nicht gesendet: ${o.last_error}`
          : o.send_at * 1000 > Date.now() + 60_000 ? "Wartet im Postausgang bis zum geplanten Zeitpunkt"
          : o.send_at * 1000 > Date.now() ? "Wird gleich gesendet" : "Wartet auf Verbindung zum Postausgangsserver",
        date: new Date(o.created * 1000).toISOString(), seen: true, flagged: false, has_attachments: false,
        avatar: { kind: "initials", text: first.slice(0, 1).toUpperCase(), color: "#8a8886" },
        to: o.recipients.map((email) => ({ name: null, email })), keywords: [],
      };
    });
  }
  /** Geplanter Sendezeitpunkt einer Mail im Postausgang; die kurze Wartezeit nach „Senden“ zählt nicht. */
  function plannedFor(m: MessageSummary): Date | null {
    if (!isOutbox(m)) return null;
    const o = outbox.find((x) => x.account_id === m.account_id && x.id === outboxNo(m));
    return o && o.send_at * 1000 > Date.now() + 60_000 ? new Date(o.send_at * 1000) : null;
  }
  function openSchedule(e: Event, m: MessageSummary) {
    e.preventDefault();
    e.stopPropagation();
    pop = { kind: "schedule", m, at: (e.currentTarget as HTMLElement).getBoundingClientRect() };
  }
  async function reschedule(m: MessageSummary, d: Date) {
    pop = null;
    try {
      await api.scheduleOutbox(m.account_id, outboxNo(m), Math.floor(d.getTime() / 1000));
      notice = `Die Nachricht wird jetzt ${sendTime(d)} gesendet.`;
    } catch (e) {
      show(e);
    }
    await loadOutbox();
  }
  /** Mail aus dem Postausgang: jetzt senden. */
  async function sendOutboxNow(m: MessageSummary) {
    outboxBusy = true;
    try {
      const warning = await api.sendOutboxItem(m.account_id, outboxNo(m));
      notice = warning ?? "Nachricht liegt im Postausgang und wird gesendet.";
    } catch (e) {
      show(e);
    } finally {
      outboxBusy = false;
      await loadOutbox();
    }
  }
  /** Mail aus dem Postausgang: nicht senden, sondern entfernen. */
  async function cancelOutbox(m: MessageSummary) {
    outboxBusy = true;
    try {
      await api.removeOutbox(m.account_id, outboxNo(m));
      notice = "Senden abgebrochen. Die Nachricht wurde aus dem Postausgang entfernt.";
    } catch (e) {
      show(e);
    } finally {
      outboxBusy = false;
      await loadOutbox();
    }
  }
  /** Mail aus dem Postausgang im Editor weiterbearbeiten. Solange der Editor offen ist,
   *  wird sie nicht nebenher gesendet; nach dem Senden verschwindet sie aus dem Postausgang. */
  async function editOutbox() {
    if (!open || !isOutbox(open.summary)) return;
    const m = open.summary;
    const n = outboxNo(m);
    try {
      await api.holdOutbox(m.account_id, n, true);
      const files = await api.attachmentFiles(m.account_id, m.folder, m.id);
      compose = { ...initFromDraft(open), draftId: null, replaceId: null, files, outbox: { accountId: m.account_id, id: n }, plannedFor: plannedFor(m)?.getTime() ?? null };
      composeKey += 1;
      if (paneOff) fullView = true;
    } catch (e) {
      api.holdOutbox(m.account_id, n, false).catch(() => {});
      show(e);
    }
  }
  let outboxBusy = $state(false);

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

  /** Einstellungen, die das Backend kennen muss. */
  function pushSettings() {
    api.setNotifications(settings.notifications, settings.avatars !== "initials").catch(() => {});
    api.setBackground(settings.background).catch(() => {});
  }

  /** Kopieren großer Zwischenspeicher dauert; so lange steht unten ein Hinweis. */
  let takingOver = $state(false);

  /** Konten und Einstellungen aus der Testausgabe „Briefkarsten Neu“ oder einem gewählten Ordner. Beim Start (`again` falsch) still,
   *  wenn es nichts zu tun gibt; aus den Einstellungen heraus mit Ordnerauswahl, falls nichts zu finden ist. */
  async function takeOver(again = false, dir: string | null = null, password: string | null = null): Promise<void> {
    if (takingOver) return;
    takingOver = true;
    let r: api.TakeOverReport | null;
    try {
      r = await api.takeOver(again, dir, password);
    } finally {
      takingOver = false;
    }
    if (!r) {
      if (!again) return;
      const picked = await api.chooseOldDir();
      return picked ? takeOver(true, picked) : undefined;
    }
    if (r.locked) {
      prompt = {
        title: `Konten aus ${takeOverSource(r)} übernehmen`,
        text: "Die Zugangsdaten liegen dort in einem Tresor. Mit dessen Master-Passwort holt Briefkarsten Konten und Einstellungen herüber. Später geht das unter Einstellungen › Konten.",
        label: "Master-Passwort des Tresors", value: "", secret: true, action: "Übernehmen",
        onsubmit: (p) => takeOver(true, r.path, p),
      };
      if (!again) await api.takeOverDone();
      return;
    }
    if (r.settings) replaceSettings(r.test && (!again || password !== null) ? adoptTestSettings(settings, r.settings, r.ids) : mergeOldSettings(DEFAULTS, settings, r.settings, r.ids));
    pushSettings();
    await api.takeOverDone();
    await reloadAll();
    const text = takeOverText(r);
    if (text) show(text);
    else if (again) show("Es ist schon alles übernommen.");
  }

  async function init() {
    status = await api.appStatus();
    pushSettings();
    api.setOwnTitlebar(settings.titlebar !== "system").catch(() => {});
    // „Beenden“ im Infobereich hat die Oberfläche geöffnet, damit sie nachfragt.
    if (await api.takeQuitRequest().catch(() => false)) void requestQuit();
    if (!status.ready) return;
    await reloadAll();
    await takeOver().catch(show);
    if (accounts.length === 0 && !prompt) showDialog = true;
  }

  // Statusanzeige neben der Suche: Ordner, deren Mails gerade in Paketen nachgeladen werden,
  // und je Konto, ob ein Abgleich läuft oder zuletzt ein Fehler kam.
  let loading = $state<LoadProgress[]>([]);
  /** Der erste Abgleich des Ordners läuft noch, lokal ist nichts da. */
  const firstSync = $derived(!!current && loading.some((p) => p.account_id === current!.account && p.folder === current!.folder));
  let syncInfo = $state<Record<string, AcctSync>>({});

  // Ereignisse sofort abonnieren; vor dem Entsperren kommen einfach keine.
  $effect(() => {
    const offs = [
      api.on<{ account_id: string; folder: string | null }>("mail://changed", async (c) => {
        if (!status?.ready) return;
        await loadFolders(c.account_id);
        if (current?.account === c.account_id && (c.folder === null || c.folder === current.folder)) await loadMessages();
        else if (unified) await loadMessages();
      }),
      api.on<SyncError>("mail://error", (e) => {
        // Jede Meldung nur einmal; offline und Ordnerfehler zeigt nur die Statusanzeige.
        const msg = noticeFor(syncInfo, accounts.map((a) => a.id), e);
        syncInfo = onSyncError(syncInfo, e);
        if (msg) show(msg);
      }),
      api.on<{ account_id: string }>("mail://online", (e) => { syncInfo = onOnline(syncInfo, e.account_id); }),
      api.on<{ account_id: string; running: boolean }>("mail://sync", (e) => { syncInfo = onSync(syncInfo, e.account_id, e.running); }),
      api.on<{ account_id: string }>("mail://outbox", () => { if (status?.ready) loadOutbox(); }),
      api.on<LoadProgress>("mail://progress", (p) => {
        const i = loading.findIndex((x) => x.account_id === p.account_id && x.folder === p.folder);
        if (p.done >= p.total) loading = loading.filter((_, j) => j !== i);
        else if (i < 0) loading = [...loading, p];
        else loading[i] = p;
      }),
    ];
    offs.push(api.on("app://quit-request", () => void requestQuit()));
    init().catch(show);
    return () => offs.forEach((p) => p.then((off) => off()));
  });

  // Beenden (Hauptmenü, Tray, Fenster schließen): offene Editoren als Entwurf speichern und
  // bei offenen Editoren oder Mails im Postausgang nachfragen (siehe quit.ts).
  let quitAsk = $state<{ lines: string[]; countdown: boolean } | null>(null);
  let quitBusy = false;
  async function requestQuit() {
    if (quitAsk || quitBusy) return;
    quitBusy = true;
    try {
      const detached = await detachedComposers().catch(() => []);
      const editors = openComposerCount() + detached.length;
      if (editors) {
        await saveOpenComposers();
        await saveDetached(detached);
      }
      const outbox = (await api.listOutbox().catch(() => [])).length;
      const q = quitQuestion(editors, outbox);
      if (q) quitAsk = q;
      else await api.quitApp();
    } finally {
      quitBusy = false;
    }
  }
  // Fenster schließen: Läuft die App im Hintergrund weiter, nur die Entwürfe sichern (die
  // Oberfläche wird entfernt); sonst ist Schließen gleich Beenden, mit derselben Rückfrage.
  $effect(() => {
    if (!api.inTauri || new URLSearchParams(location.search).has("compose")) return;
    let stop: (() => void) | undefined;
    void import("@tauri-apps/api/window").then(({ getCurrentWindow }) =>
      getCurrentWindow().onCloseRequested(async (e) => {
        if (settings.background) { await saveOpenComposers(); return; }
        e.preventDefault();
        await requestQuit();
      })).then((un) => (stop = un));
    return () => stop?.();
  });
</script>

<svelte:window ondragovercapture={dragMove} ondrop={() => (ghost = null)} onfocus={() => refreshCurrent()} bind:innerWidth={winW}
  onkeydown={(e) => {
    globalKeys(e);
    if (e.key !== "Escape") return;
    if (game) return;
    if (ctx || picker || prompt || showDialog || editAccount || pstDialog || sourceOf || quitAsk) return;
    if (settingsTab) settingsTab = null;
    else if (fullView && !compose && !settingsTab && !showDialog && !ctx && !picker && !prompt) closeFull();
  }} />

<!-- Postausgang je Konto, direkt unter „Gesendet“: Mails, die noch auf eine Verbindung warten. -->
{#snippet folderRow(account: string, v: TreeRow, dim: boolean)}
  {@const isOut = v.folder.path === api.OUTBOX}
  {@const Icon = isOut ? OutboxIcon : v.folder.name === SNOOZE_FOLDER && v.folder.role === "other" ? AlarmClock : icons[v.folder.role]}
  <button class="folder" class:active={!covered && current?.account === account && current.folder === v.folder.path}
    class:dim class:dragging={folderDrag?.account === account && folderDrag.path === v.folder.path}
    data-account={account} data-folder={v.folder.path} data-hidden={dim ? "1" : undefined}
    draggable={!rail} ondragstart={(e) => folderDragStart(e, account, v)} ondragend={() => { folderDrag = null; folderDropAt = null; }}
    class:drop={dropTarget === `${account}\u0000${v.folder.path}`}
    oncontextmenu={(e) => (isOut ? outboxMenu(e, account) : folderMenu(e, account, v.folder))}
    ondragover={(e) => dragOver(e, account, v.folder.path)}
    ondragleave={() => (dropTarget = null)}
    ondrop={(e) => drop(e, v.folder.path)}
    style:padding-left={rail ? null : `${12 + v.depth * 20}px`} onclick={() => selectFolder(account, v.folder.path)} title={rowTitle(v)}
    aria-expanded={v.parent ? !v.closed : undefined}
    onkeydown={(e) => {
      if (!v.parent || (e.key !== "ArrowLeft" && e.key !== "ArrowRight")) return;
      e.preventDefault();
      toggleFolderOpen(account, v.folder.path, e.key === "ArrowRight");
    }}>
    {#if v.parent && !rail}
      <!-- Tastatur: Pfeil links/rechts auf dem Ordner klappt ein und aus. -->
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <span class="twisty" style:left="{v.depth * 20 - 2}px" role="button" tabindex="-1"
        aria-label={v.closed ? "Unterordner einblenden" : "Unterordner ausblenden"}
        onclick={(e) => { e.stopPropagation(); toggleFolderOpen(account, v.folder.path); }}
>
        {#if v.closed}<ChevronRight size={12} />{:else}<ChevronDown size={12} />{/if}
      </span>
    {/if}
    <span class="icon" style:color={folderColor(account, v.folder.path)}><Icon size={18} strokeWidth={1.75} /></span>
    {#if !rail}<span class="name">{v.label}</span>{/if}
    {#if folderCountMode(account, v.folder.path, v.folder.role) === "total"}
      {#if v.folder.total > 0}<span class="count total" title="Anzahl aller Elemente">{v.folder.total}</span>{/if}
    {:else if v.folder.unread + v.childUnread > 0}<span class="count" title={v.childUnread ? "Mit eingeklappten Unterordnern" : undefined}>{v.folder.unread + v.childUnread}</span>{/if}
  </button>
{/snippet}

{#snippet reader()}
  <article class="reader panel" aria-label={compose ? "Editor" : "Lesebereich"}>
    {#if compose}
      {#key composeKey}
        <Composer init={compose} {accounts} title={composeTitle(compose)} extra={dayToggle} onclose={closeCompose} onsent={sent} ondiscarded={draftGone} onsaved={draftStored}
          maximized={composeMax} onmaximize={paneOff ? undefined : () => (composeMax = !composeMax)} ondetach={detachCompose} />
      {/key}
    {:else if bulkInReader}
      {@const ms = checkedMsgs}
      <div class="readbar"><span class="space"></span>{@render dayToggle()}</div>
      <div class="bulk" role="group" aria-label="Aktionen für die Auswahl">
        <h2 aria-live="polite">{ms.length} ausgewählt</h2>
        <div class="tiles">
          {#each inBulkMenu(ms) as a (a.id)}
            <button class="tile" class:danger={a.id === "delete"} onclick={a.run} disabled={a.disabled} aria-haspopup={a.menu ? "menu" : undefined}><a.icon size={24} strokeWidth={1.75} /><span>{a.label}</span></button>
          {/each}
          <button class="tile" onclick={(e) => bulkMore(e, ms)} aria-haspopup="menu"><Ellipsis size={24} strokeWidth={1.75} /><span>Mehr</span></button>
        </div>
        <button class="btn ghost" onclick={clearChecked} title="Auswahl aufheben (Esc)"><X size={17} />Auswahl aufheben</button>
        <p class="hint">Strg+Klick wählt einzelne Nachrichten, Umschalt+Klick einen Bereich, Strg+A alle.</p>
      </div>
    {:else if slowMessage}
      <div class="skel mail" role="status" aria-label="Nachricht wird geladen">
        <i class="title"></i>
        <div class="skelrow"><i class="round"></i><span><i style:width="34%"></i><i style:width="52%"></i></span></div>
        {#each [94, 88, 97, 72, 0, 91, 83, 58] as w, i (i)}<i style:width="{w}%"></i>{/each}
      </div>
    {:else if open}
      {#key keyOf(open.summary)}
      <div class="enter">
      <div class="readbar" role="toolbar" aria-label="Aktionen für diese Mail">
        {#if fullView}<button class="ib back" onclick={closeFull} title="Zurück zur Liste (Esc)" aria-label="Zurück zur Liste"><ArrowLeft size={19} /></button>{/if}
        {#if openCur && isOutbox(openCur)}{@const cur = openCur}
        <button class="btn primary" onclick={() => sendOutboxNow(cur)} disabled={outboxBusy}><Send size={17} />Jetzt senden</button>
        <button class="btn" onclick={editOutbox} disabled={outboxBusy} title="Im Editor bearbeiten">Bearbeiten</button>
        <button class="btn ghost" onclick={() => cancelOutbox(cur)} disabled={outboxBusy} title="Nicht senden und aus dem Postausgang entfernen">Senden abbrechen</button>
        <span class="space"></span>
        {:else if openCur}{@const cur = openCur}
        {#each readerMenu.items.filter((id) => MAIN_ACTIONS.includes(id)) as id (id)}
          {@const txt = readerMenu.text.includes(id)}
          {#if id === "reply"}
            <span class="btnsplit">
              <button class="btn primary" onclick={() => startCompose("reply")} title="Antworten" aria-label="Antworten"><Reply size={17} />{#if txt}Antworten{/if}</button>
              <button class="btn primary" title="Mehr Antworten" aria-label="Allen antworten oder weiterleiten" aria-haspopup="menu" onclick={(e) => menuBelow(e, [
                { label: "Antworten", icon: Reply, action: () => startCompose("reply") },
                { label: "Allen antworten", icon: ReplyAll, action: () => startCompose("reply_all") },
                { label: "Weiterleiten", icon: Forward, action: () => startCompose("forward") }])}><ChevronDown size={15} /></button>
            </span>
          {:else if id === "replyAll"}<button class="btn" class:wideonly={txt} onclick={() => startCompose("reply_all")} title="Allen antworten" aria-label="Allen antworten"><ReplyAll size={17} />{#if txt}Allen antworten{/if}</button>
          {:else}<button class="btn" class:wideonly={txt} onclick={() => startCompose("forward")} title="Weiterleiten" aria-label="Weiterleiten"><Forward size={17} />{#if txt}Weiterleiten{/if}</button>{/if}
        {/each}
        <span class="space"></span>
        {#each readerMenu.items.filter((id) => !MAIN_ACTIONS.includes(id)) as id (id)}
          {@const txt = readerMenu.text.includes(id)}
          {#if id === "archive"}{#if cur.folder !== archivePath(cur.account_id)}<button class="ib" class:txt onclick={() => archive(cur)} title="Archivieren (Rücktaste)" aria-label="Archivieren"><Archive size={18} />{#if txt}Archivieren{/if}</button>{/if}
          {:else if id === "delete"}<button class="ib danger" class:txt onclick={() => remove(cur)} title="Löschen (Entf)" aria-label="Löschen"><Trash2 size={18} />{#if txt}Löschen{/if}</button>
          {:else if id === "flag"}<button class="ib flag" class:txt class:set={cur.flagged} onclick={() => toggleFlag(cur)} title={cur.flagged ? "Markierung entfernen" : "Markieren"}
            aria-label={cur.flagged ? "Markierung entfernen" : "Markieren"} aria-pressed={cur.flagged}><Flag size={18} />{#if txt}{cur.flagged ? "Markiert" : "Markieren"}{/if}</button>
          {:else if id === "unread"}<button class="ib" class:txt onclick={() => toggleSeen(cur)} title={cur.seen ? "Als ungelesen markieren" : "Als gelesen markieren"} aria-label={cur.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}>
            {#if cur.seen}<Mail size={18} />{#if txt}Ungelesen{/if}{:else}<MailOpen size={18} />{#if txt}Gelesen{/if}{/if}</button>
          {:else if id === "category"}<button class="ib" class:txt onclick={(e) => categoryMenuFor(e, cur)} disabled={!isImap(cur.account_id)} title="Tag" aria-label="Tag" aria-haspopup="menu"><Tag size={18} />{#if txt}Tag{/if}</button>
          {:else if id === "snooze"}<button class="ib" class:txt onclick={(e) => snoozeMenuFor(e, cur)} disabled={!isImap(cur.account_id) || isSnoozeFolder(cur.account_id, cur.folder)} title="Wiedervorlage" aria-label="Wiedervorlage" aria-haspopup="menu"><AlarmClock size={18} />{#if txt}Wiedervorlage{/if}</button>
          {:else if id === "print"}<button class="ib" class:txt onclick={() => printMail(cur)} title="Drucken / als PDF speichern (Strg+P)" aria-label="Drucken"><Printer size={18} />{#if txt}Drucken{/if}</button>
          {:else if id === "mailTheme"}{#if showMailTheme}
            <button class="ib" class:txt onclick={toggleMailLight} aria-pressed={openLight}
              title={openLight ? "Mail wieder dunkel anzeigen" : "Diese Mail hell anzeigen"} aria-label={openLight ? "Mail wieder dunkel anzeigen" : "Diese Mail hell anzeigen"}>
              {#if openLight}<Moon size={18} />{#if txt}Dunkel{/if}{:else}<Sun size={18} />{#if txt}Hell{/if}{/if}</button>{/if}
          {/if}
        {/each}
        <button class="ib" onclick={(e) => moreMenu(e, cur)} title="Mehr" aria-label="Mehr" aria-haspopup="menu"><Ellipsis size={18} /></button>
        {/if}
        {@render dayToggle()}
      </div>
      <!-- Kopfbereich bleibt stehen, nur der Mailtext darunter scrollt. -->
      <div class="mailhead">
      <h1>{open.summary.subject || "(kein Betreff)"}</h1>
      <div class="sender">
        <Avatar avatar={open.summary.avatar} size={44} offline={isJunk(open.summary)} />
        <div class="who">
          <div class="from">{open.summary.from.name ?? open.summary.from.email}
            {#if open.summary.from.name || open.phishing?.length}<span class="addr" class:phish={!!open.phishing?.length && !phishTrusted(open.summary.from.email)}>{open.summary.from.email}</span>{/if}</div>
          <time class="sentat" title={new Date(open.summary.date).toLocaleString("de-DE", { dateStyle: "full", timeStyle: "medium" })}>{mailDate(open.summary.date)}</time>
          <div class="addr">An {open.to.map((a) => a.name ?? a.email).join(", ") || "unbekannt"}</div>
          {#if open.cc.length}<div class="addr">Cc {open.cc.map((a) => a.name ?? a.email).join(", ")}</div>{/if}
        </div>
        {#if openCur}{@const cats = categoriesOf(open.summary.keywords, settings.categories)}
          {#if cats.length}
            <div class="catchips" aria-label="Tags">
              {#each cats as c (c.keyword)}
                <button class="catchip" style:--cat={c.color} title="Tag „{c.name}“ entfernen" onclick={() => openCur && toggleCategory(openCur, c)}>{c.name}<X size={12} /></button>
              {/each}
            </div>
          {/if}
        {/if}
      </div>
      {#if open.phishing?.length && !phishTrusted(open.summary.from.email)}
        {@const o = open}
        <div class="note bad" role="alert">
          <ShieldAlert size={20} />
          <div class="what"><strong>Vorsicht, diese Nachricht könnte gefälscht sein (Phishing)</strong>
            <ul>{#each o.phishing ?? [] as t (t)}<li>{t}</li>{/each}</ul>
            {#if phishDetails}
              <div class="details">
                <div>Absender: {o.summary.from.name ? `${o.summary.from.name} ` : ""}&lt;{o.summary.from.email}&gt;</div>
                <div>Prüfung des eigenen Servers: {o.auth_results ?? "keine Angabe in der Mail"}</div>
              </div>
            {/if}</div>
          <div class="acts">
            {#if junkPath(o.summary.account_id) && o.summary.folder !== junkPath(o.summary.account_id)}
              <button onclick={() => junk(o.summary)}>In Junk verschieben</button>{/if}
            <button onclick={() => blockSender(o.summary)}>Blockieren</button>
            <button onclick={() => trustPhish(o.summary.from.email)}>Absender vertrauen</button>
            <button onclick={() => (phishDetails = !phishDetails)} aria-expanded={phishDetails}>{phishDetails ? "Weniger" : "Details"}</button>
          </div>
        </div>
      {/if}
      {#if !open.phishing?.length && open.spam?.length && !phishTrusted(open.summary.from.email) && !openIsSpam}
        {@const o = open}
        <div class="note caution" role="alert">
          <ShieldAlert size={20} />
          <div class="what"><strong>Diese Nachricht sieht nach Spam aus</strong>
            <ul>{#each o.spam ?? [] as t (t)}<li>{t}</li>{/each}</ul></div>
          <div class="acts">
            {#if junkPath(o.summary.account_id) && o.summary.folder !== junkPath(o.summary.account_id)}
              <button onclick={() => junk(o.summary)}>In Junk verschieben</button>{/if}
            <button onclick={() => blockSender(o.summary)}>Blockieren</button>
            <button onclick={() => trustPhish(o.summary.from.email)}>Absender vertrauen</button>
          </div>
        </div>
      {/if}
      {#each open.invites ?? [] as ev (ev.uid || ev.start)}
        <div class="note" class:bad={ev.cancelled}>
          <CalendarIcon size={20} />
          <div class="what">
            <strong>{ev.cancelled ? "Abgesagt: " : ""}{ev.title}</strong>
            <span class="sub">{describeEvent(ev)}{ev.location ? ` · ${ev.location}` : ""}{ev.recurring ? " · Serie (nur erster Termin)" : ""}</span>
          </div>
          {#if ev.id}
            <button onclick={() => showView("calendar")}><CalendarCheck size={15} /> Im Kalender</button>
          {:else if !ev.cancelled}
            <button onclick={() => takeInvite(ev)}>In Kalender übernehmen</button>
          {/if}
        </div>
      {/each}
      {#if open.unsubscribe && !open.phishing?.length && !unsubscribed.includes(unsubKey(open.summary))}
        {@const o = open}{@const u = open.unsubscribe}
        <div class="note">
          <MailX size={20} /> <span class="what">Diese Mail kommt über einen Verteiler.</span>
          <button onclick={() => unsubscribe(o.summary, u)}>Abbestellen</button>
        </div>
      {/if}
      {#if open.attachments.length}
        <div class="attachments" aria-label="Anhänge">
          {#each open.attachments as a (a.part)}
            <span class="att">
              <button class="att-open" onclick={() => askAtt(a)} title="Öffnen oder speichern …">
                <Paperclip size={18} /><span class="att-txt"><span class="att-name">{a.name}</span><span class="att-size">{formatSize(a.size)}</span></span>
              </button>
              <button class="att-save" onclick={() => saveAtt(a.part)} title="Speichern unter …" aria-label="{a.name} speichern"><Download size={17} /></button>
            </span>
          {/each}
        </div>
        {#if saved}
          <div class="note" role="status">
            <Check size={20} /><span class="what">Gespeichert unter {saved.path}
            {#if saved.risky}<strong>Vorsicht: Diese Datei kann ein Programm sein.</strong>{/if}</span>
            <button onclick={() => saved && api.revealFile(saved.path).catch(show)}><FolderOpen size={14} /> Im Ordner zeigen</button>
          </div>
        {/if}
      {/if}
      {#if isOutbox(open.summary)}
        <div class="note">
          <OutboxIcon size={20} /> <span class="what">{#if plannedFor(open.summary)}<strong>Geplant für {sendTime(plannedFor(open.summary)!)}</strong>Bis dahin bleibt die Nachricht im Postausgang.{:else}Diese Nachricht wartet im Postausgang und wird automatisch gesendet, sobald die Verbindung steht.{/if}</span>
          <button onclick={(e) => openSchedule(e, open!.summary)} disabled={outboxBusy} aria-haspopup="dialog">{plannedFor(open.summary) ? "Zeitpunkt ändern" : "Später senden"}</button>
        </div>
      {:else if open.draft}
        <div class="note">
          <FilePen size={20} /> <span class="what">Das ist ein Entwurf.</span>
          <button onclick={editDraft}>Weiter bearbeiten</button>
        </div>
      {/if}
      {#if open.blocked_remote}
        <div class="note">
          <ImageIcon size={20} /> <span class="what">Externe Bilder wurden zum Schutz deiner Privatsphäre nicht geladen.</span>
          <div class="acts">
            <button onclick={loadRemote}>Bilder laden</button>
            <button title="Bilder dieses Absenders oder seiner Domain ab jetzt immer laden" aria-haspopup="menu" onclick={(e) => { const from = open!.summary.from.email; menuBelow(e, [
              { label: `Immer für ${from}`, action: () => trustSender(from) },
              { label: `Immer für ${domainOf(from)}`, action: () => trustSender(domainOf(from)) }]); }}>Immer laden<ChevronDown size={14} /></button>
          </div>
        </div>
      {/if}
      </div>
      <div class="mailbody">
      {#if open.html}
        {#key open.html}<HtmlView html={open.html} spam={openIsSpam} suspicious={openSuspicious} onlink={followLink} zoom={settings.mailZoom} light={openLight}
          oncontext={(x, y) => open && mailMenu({ preventDefault() {}, clientX: x, clientY: y } as MouseEvent, open.summary)} />{/key}
      {:else}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <pre class="body" style:font-size={settings.mailZoom === 100 ? null : `${settings.mailZoom}%`}
          oncontextmenu={(e) => { if (open && !getSelection()?.toString()) mailMenu(e, open.summary); }}>{open.text_body ?? ""}</pre>
      {/if}
      </div>
      <!-- Zoom für den Mailtext, unten rechts wie in Outlook. Bei 100 % nur eine kleine Lupe,
           der Regler klappt beim Überfahren (oder per Tab) auf. -->
      <div class="mailzoom" class:compact={settings.mailZoom === 100} role="group" aria-label="Zoom für den Mailtext">
        {#if settings.mailZoom === 100}<button class="lens" title="Zoom" aria-label="Zoom anpassen"><ZoomIn size={15} /></button>{/if}
        <span class="ctl">
        <button onclick={() => setMailZoom(settings.mailZoom - MAIL_ZOOM.step)} disabled={settings.mailZoom <= MAIL_ZOOM.min}
          title="Verkleinern" aria-label="Verkleinern"><Minus size={14} /></button>
        <input type="range" min={MAIL_ZOOM.min} max={MAIL_ZOOM.max} step={MAIL_ZOOM.step} value={settings.mailZoom}
          oninput={(e) => setMailZoom(Number(e.currentTarget.value))} aria-label="Zoom" />
        <button onclick={() => setMailZoom(settings.mailZoom + MAIL_ZOOM.step)} disabled={settings.mailZoom >= MAIL_ZOOM.max}
          title="Vergrößern" aria-label="Vergrößern"><Plus size={14} /></button>
        <button class="pct" onclick={() => setMailZoom(100)} title="Auf 100 % zurücksetzen">{settings.mailZoom} %</button>
        </span>
      </div>
      </div>
      {/key}
    {:else}
      <div class="readbar"><span class="space"></span>{@render dayToggle()}</div>
      <div class="placeholder"><MailOpen size={44} strokeWidth={1.25} />Wähle eine Nachricht aus, um sie zu lesen.</div>
    {/if}
  </article>
{/snippet}

<!-- Tagesspalte ein- und ausblenden; steht rechts oben im Lesebereich oder im Kopf der Liste. -->
{#snippet dayToggle()}
  <button class="ib" class:on={showDay} onclick={toggleDay} disabled={winW < 900} aria-pressed={showDay}
    title={winW < 900 ? "Für die Tagesspalte ist das Fenster zu schmal" : showDay ? "Tagesspalte ausblenden" : "Tagesspalte einblenden"} aria-label="Tagesspalte"><PanelRight size={18} /></button>
{/snippet}

{#snippet bulkBar()}
  {@const ms = checkedMsgs}
  <div class="pickbar" role="toolbar" aria-label="Aktionen für die Auswahl">
    <h1 aria-live="polite">{ms.length} ausgewählt</h1>
    {#each inBulkMenu(ms) as a (a.id)}
      {@const txt = rowsW >= 900}
      <button class="ib" class:danger={a.id === "delete"} class:txt onclick={a.run} disabled={a.disabled} title={txt ? undefined : a.label} aria-label={a.label} aria-haspopup={a.menu ? "menu" : undefined}><a.icon size={18} />{#if txt}{a.label}{/if}</button>
    {/each}
    <button class="ib" onclick={(e) => bulkMore(e, ms)} title="Mehr" aria-label="Mehr" aria-haspopup="menu"><Ellipsis size={18} /></button>
    <button class="ib" onclick={clearChecked} title="Auswahl aufheben (Esc)" aria-label="Auswahl aufheben"><X size={18} /></button>
  </div>
{/snippet}

{#snippet avatarPick(m: MessageSummary, size: number, lit: boolean, isChecked: boolean, ai: number, dot: boolean)}
  <span class="pickwrap" style:--ring={ai >= 0 ? accountTint(m.account_id, ai) : null} title={ai >= 0 ? accounts[ai].email : undefined}>
    <Avatar avatar={showsRecipients(m) ? (m.to_avatar ?? m.avatar) : m.avatar} {size} offline={isJunk(m)} />
    {#if dot && ai >= 0}<span class="acctdot"></span>{/if}
    <span class="rowpick" role="checkbox" aria-checked={isChecked} aria-label="Auswählen" tabindex="-1"
      onclick={(e) => { e.stopPropagation(); toggleChecked(m); }}
      onkeydown={(e) => { if (e.key === " ") { e.preventDefault(); e.stopPropagation(); toggleChecked(m); } }}
      ondblclick={(e) => e.stopPropagation()}>
      {#if isChecked}<SquareCheck size={20} />{:else if lit || checked.length}<Square size={20} />{/if}
    </span>
  </span>
{/snippet}

{#snippet threadToggle(ti: { thread: string; count: number } | undefined, open_: boolean)}
  {#if ti && ti.count > 1}
    <span class="threadtoggle" role="button" tabindex="-1" aria-expanded={open_}
      aria-label={open_ ? "Unterhaltung zuklappen" : `Unterhaltung mit ${ti.count} Mails aufklappen`}
      onclick={(e) => { e.stopPropagation(); toggleThread(ti.thread); }}
      onkeydown={(e) => { if (e.key === " ") { e.preventDefault(); e.stopPropagation(); toggleThread(ti.thread); } }}
      ondblclick={(e) => e.stopPropagation()}>
      {#if open_}<ChevronDown size={13} />{:else}<ChevronRight size={13} />{/if}{ti.count}</span>
  {/if}
{/snippet}

{#snippet senderName(m: MessageSummary)}{#if showsRecipients(m)}{recipientLine(m)}{:else}{#if suspicious(m)}<span class="phish-tag" title="Möglicher Phishing-Versuch"><ShieldAlert size={14} /></span>{/if}{m.from.name ?? m.from.email}{/if}{/snippet}

{#snippet importanceMark(m: MessageSummary)}
  {#if m.importance === "high"}<span class="imp-high" role="img" title="Wichtigkeit: hoch" aria-label="Wichtigkeit hoch">!</span>
  {:else if m.importance === "low"}<span class="imp-low" title="Wichtigkeit: niedrig"><ArrowDown size={14} aria-label="Wichtigkeit niedrig" /></span>{/if}
{/snippet}

<!-- Eine Zeile der Tabelle: jede Angabe steht nur in ihrer eigenen Spalte. -->
<!-- Geplanter Sendezeitpunkt im Postausgang; ein Klick ändert ihn. -->
{#snippet plannedChip(m: MessageSummary)}
  {@const at = plannedFor(m)}
  {#if at}
    <span class="snoozechip planned" role="button" tabindex="-1" title="Zeitpunkt ändern" aria-haspopup="dialog"
      onclick={(e) => openSchedule(e, m)} onkeydown={(e) => { if (e.key === " " || e.key === "Enter") openSchedule(e, m); }}><AlarmClock size={13} /> Geplant: {sendTime(at).replace(" Uhr", "")}</span>
  {/if}
{/snippet}

{#snippet tableCell(id: ColumnId, m: MessageSummary, unread: boolean, ti: { thread: string; count: number } | undefined, open_: boolean)}
  {#if id === "unread"}<span class="cell mid">{#if unread}<span class="unreaddot" role="img" title="Ungelesen" aria-label="Ungelesen"></span>{/if}</span>
  {:else if id === "from"}<span class="cell from" title={showsRecipients(m) ? recipientLine(m) : m.from.email}>{@render senderName(m)}</span>
  {:else if id === "subject"}<span class="cell subject">{@render threadToggle(ti, open_)}<span class="el" title={m.subject}>{m.subject || "(kein Betreff)"}</span>{#if !settings.columns.some((c) => c.id === "preview" && c.on)}{@render plannedChip(m)}{/if}</span>
  {:else if id === "preview"}<span class="cell preview">{#if plannedFor(m)}{@render plannedChip(m)}{:else}{m.preview}{/if}</span>
  {:else if id === "tags"}<span class="cell tags">{#each categoriesOf(m.keywords, settings.categories) as c (c.keyword)}<span class="tagpill" style:--cat={c.color} title={c.name}>{c.name}</span>{/each}</span>
  {:else if id === "flag"}<span class="cell mid">{#if m.flagged}<span class="flagged" title="Markiert"><Flag size={15} aria-label="Markiert" /></span>{/if}</span>
  {:else if id === "importance"}<span class="cell mid">{@render importanceMark(m)}</span>
  {:else if id === "attachment"}<span class="cell mid">{#if m.has_attachments}<Paperclip size={15} aria-label="Mit Anhang" />{/if}</span>
  {:else if id === "account"}{@const ai = accounts.findIndex((a) => a.id === m.account_id)}<span class="cell account" title={accounts[ai]?.email} style:--ring={accountTint(m.account_id, Math.max(0, ai))}><span class="dot"></span>{accounts[ai]?.display_name ?? ""}</span>
  {:else if id === "folder"}<span class="cell folder">{folderName(m.account_id, m.folder)}</span>
  {:else}<span class="cell date">{#if snoozeAt[m.id] && current && m.folder === current.folder}<span class="snoozechip" title="Kommt am {new Date(snoozeAt[m.id]).toLocaleString('de-DE')} zurück"><AlarmClock size={13} />{snoozeLabel(snoozeAt[m.id])}</span>{:else}<span title={mailDate(m.date)}>{shortDate(m.date)}</span>{/if}</span>
  {/if}
{/snippet}

{#snippet searchTools()}
  <div class="listtools">
    <SearchBox bind:value={filter} bind:field={searchField} commands={paletteCommands}
      where={current ? folderName(current.account, current.folder) : null} keep={results?.query ?? ""}
      onsearch={search} oninput={searchInput}
      onescape={() => { if (!results) return false; filter = ""; endSearch(); return true; }}>
      {#snippet extra()}
        <button type="button" class="ib" class:on={quick !== "all" || activeCats.length > 0 || pop?.kind === "filter"} title="Filtern und sortieren" aria-label="Filtern und sortieren"
          aria-haspopup="dialog" onmousedown={popKeep} onclick={(e) => openPop("filter", e)}><ListFilterIcon size={18} /></button>
      {/snippet}
    </SearchBox>
    <button class="ib boxed" class:on={pop?.kind === "view"} title="Ansicht ändern" aria-label="Ansicht ändern" aria-haspopup="dialog"
      onmousedown={popKeep} onclick={(e) => openPop("view", e)}><LayoutPanelLeft size={19} /></button>
    {#if paneOff || (pane === "bottom")}{@render dayToggle()}{/if}
  </div>
{/snippet}

<div class="shell">
  <TitleBar title="Briefkarsten" />
  <UpdateBar busy={!!compose} />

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
      <div class="sidebar" class:rail style:width="{rail ? RAIL : Math.max(190, settings.folderWidth)}px">
      <div class="sidetop">
        <button class="btn primary" onclick={() => startCompose("new")} disabled={!accounts.length} title="Neue Mail" aria-label="Neue Mail"><Pencil size={rail ? 19 : 17} />{#if !rail}Neue Mail{/if}</button>
        <button class="ib menu" class:on={!!settingsTab} onclick={(e) => menuBelow(e, [
          { label: rail ? "Ordnerleiste ausklappen" : "Ordnerleiste einklappen", icon: PanelLeft, action: () => setRail(!rail) },
          { label: "Konto hinzufügen", icon: UserPlus, disabled: !status?.ready, action: () => (showDialog = true) },
          { label: "PST-Datei importieren …", icon: FileUp, disabled: !status?.ready, action: () => (pstDialog = {}) },
          { label: "Einstellungen", icon: SettingsIcon, action: () => (settingsTab = "general") },
          { label: "Darstellung", icon: Palette, action: () => (settingsTab = "appearance") },
          "sep",
          { label: "Beenden", icon: Power, action: () => void requestQuit() }])} title="Menü" aria-label="Menü" aria-haspopup="menu"><MenuIcon size={19} /></button>
      </div>
      {#if rail && railUp}<button class="rail-hint" onclick={() => folderNav?.scrollBy({ top: -160, behavior: "smooth" })} aria-label="Weitere Ordner oben" title="Weitere Ordner oben"><ChevronUp size={14} /></button>{/if}
      <nav class="folders" class:marked={marker !== null && !rail} aria-label="Ordner" bind:this={folderNav} onscroll={railScroll}
        ondragover={(e) => { acctDragOver(e); folderDragOver(e); }} ondrop={(e) => { acctDrop(e); folderDrop(e); }}
        ondragleave={(e) => { if (!folderNav?.contains(e.relatedTarget as Node)) { acctDropAt = null; folderDropAt = null; } }}>
        {#if folderDropAt && folderDropAt !== "more"}<div class="folder-ins" style:top="{folderDropAt.y}px" style:left="{folderDropAt.left}px" aria-hidden="true"></div>{/if}
        {#if marker && !rail}<div class="marker" class:ready={markerReady} style:top="{marker.top}px" style:height="{marker.height}px" aria-hidden="true"></div>{/if}
        {#if accounts.length > 1}
          <button class="folder" class:active={unified && !covered} onclick={selectUnified} title="Alle Posteingänge">
            <span class="icon"><Layers size={18} strokeWidth={1.75} /></span>
            {#if !rail}<span class="name">Alle Posteingänge</span>{/if}
            {#if unifiedUnread > 0}<span class="count">{unifiedUnread}</span>{/if}
          </button>
        {/if}
        {#each accounts as a, ai (a.id)}
          {@const closed = rail ? railAccount !== a.id : settings.collapsed.includes(a.id)}
          {#if acctDrag && acctDropAt === ai}<div class="acct-ins" aria-hidden="true"></div>{/if}
          <button class="acct" title={rail ? `${a.display_name} (${a.email})` : accounts.length > 1 ? `${a.email} (zum Umsortieren ziehen)` : a.email} aria-expanded={!closed} onclick={() => openAccount(a.id)}
            aria-label={a.display_name}
            style:--acct={accountTint(a.id, ai)} class:dragging={acctDrag === a.id}
            draggable={accounts.length > 1} ondragstart={(e) => acctDragStart(e, a.id)} ondragend={() => { acctDrag = null; acctDropAt = null; }}
            oncontextmenu={(e) => accountMenu(e, a)}>
            {#if rail}
              {@const n = folders[a.id]?.find((f) => f.role === "inbox")?.unread ?? 0}
              <span class="letter">{(a.display_name || a.email).slice(0, 1).toUpperCase()}</span>
              {#if closed && n}<span class="count">{n}</span>{/if}
            {:else}
              <span class="dot"></span><span class="acct-name">{a.display_name}</span>
              <span class="chev">{#if closed}<ChevronRight size={15} />{:else}<ChevronDown size={15} />{/if}</span>
            {/if}</button>
          {@const all = closed ? [] : folderTree(a.id)}
          {@const isClosed = (p: string) => folderClosed(a.id, p)}
          {@const moreOpen = !rail && settings.moreOpen.includes(a.id)}
          <!-- Wartet im ausgeblendeten Postausgang eine Mail oder ist er geöffnet, steht er an seinem Platz
               bei den anderen Ordnern. Ist „Mehr“ aufgeklappt, bleibt er dort. -->
          {@const peek = !moreOpen && (outboxOf(a.id).length > 0 || (current?.account === a.id && current.folder === api.OUTBOX))}
          {@const away = (v: FolderView) => viewHidden(a.id, v) && !(peek && v.folder.path === api.OUTBOX)}
          {@const shown = collapseTree(all.filter((v) => !away(v)), isClosed)}
          {@const hidden = collapseTree(all.filter(away), isClosed)}
          {#each shown.filter((v) => !rail || v.depth === 0) as v (v.folder.path)}{@render folderRow(a.id, v, false)}{/each}
          {#if hidden.length && !rail}
            <button class="more-toggle" class:drop={folderDropAt === "more" && folderDrag?.account === a.id} data-more={a.id} aria-expanded={moreOpen} onclick={() => toggleMore(a.id)}
              title={moreOpen ? undefined : hidden.map((v) => v.label).join(", ")}>
              {#if moreOpen}<ChevronUp size={18} strokeWidth={1.75} />{:else}<ChevronDown size={18} strokeWidth={1.75} />{/if} Mehr</button>
            {#if moreOpen}{#each hidden as v (v.folder.path)}{@render folderRow(a.id, v, true)}{/each}{/if}
          {/if}
        {:else}
          {#if !rail}<div class="empty">Noch kein Konto eingerichtet.</div>{/if}
        {/each}
        {#if acctDrag && acctDropAt === accounts.length}<div class="acct-ins" aria-hidden="true"></div>{/if}
      </nav>
      {#if rail && railDown}<button class="rail-hint" onclick={() => folderNav?.scrollBy({ top: 160, behavior: "smooth" })} aria-label="Weitere Ordner unten" title="Weitere Ordner unten"><ChevronDown size={14} /></button>{/if}
      <SyncStatus {accounts} info={syncInfo} {loading} {folderName} onretry={sync} compact={rail} />
      <div class="modules">
        <button class="ib" aria-pressed={view === "mail" && !settingsTab} onclick={() => showView("mail")} title="E-Mail" aria-label="E-Mail"><Mail size={20} /></button>
        <button class="ib" aria-pressed={view === "calendar" && !settingsTab} onclick={() => showView("calendar")} title="Kalender" aria-label="Kalender"><CalendarIcon size={20} /></button>
        <button class="ib" aria-pressed={view === "contacts" && !settingsTab} onclick={() => showView("contacts")} title="Kontakte" aria-label="Kontakte"><ContactsIcon size={20} /></button>
      </div>
      </div>
      <!-- Schmaler als etwa 130 Pixel gezogen, klappt die Leiste ein; aus der schmalen Leiste breiter gezogen, wieder aus. -->
      <Splitter label="Breite der Ordnerleiste" size={rail ? RAIL : settings.folderWidth} min={rail ? RAIL : 190} max={420}
        collapseAt={rail ? undefined : 130} oncollapse={() => setRail(true)}
        onchange={(v) => { if (!rail) settings.folderWidth = v; else if (v >= 180) { setRail(false); settings.folderWidth = v; } }} ondone={save} />

      <div class="stage" bind:clientWidth={stageW}>
        <div class="main {pane}" class:full={fullView || (composeMax && !!compose)} class:covered inert={covered}>
          <section class="list panel" aria-label="Nachrichten"
            style:width={pane === "right" ? `${listW}px` : null}
            style:height={pane === "bottom" ? `${Math.min(settings.listHeight, 900)}px` : null}>
            {#if checkedMsgs.length && !bulkInReader}
              {@render bulkBar()}
            {:else}
              {@const wide = rowsW >= 680}
              <div class="listhead" class:wide>
                {#if !wide}{@render searchTools()}{/if}
                <div class="listtitle">
                  <h1 class="el" title={listTitle}>{listTitle}</h1>
                  {#each settings.categories.filter((c) => activeCats.includes(c.keyword)) as c (c.keyword)}
                    <button class="chip on" title="Filter entfernen" onclick={() => toggleCat(c.keyword)}><span class="dot" style:background={c.color}></span>{c.name}<X size={13} /></button>
                  {/each}
                  {#if quick === "flagged"}<button class="chip on" title="Filter entfernen" onclick={() => (quick = "all")}>Markiert<X size={13} /></button>{/if}
                  {#if quick === "unread"}<button class="chip on" title="Filter entfernen" onclick={() => (quick = "all")}>Ungelesen<X size={13} /></button>
                  {:else if unreadCount && !results}<button class="chip" title="Nur ungelesene Mails zeigen" onclick={() => (quick = "unread")}>{unreadCount} ungelesen</button>{/if}
                </div>
                {#if wide}{@render searchTools()}{/if}
              </div>
            {/if}
            {#if results}
              <div class="searchbar" role="status">
                <Search size={16} />
                <span>{messages.length} Treffer für „{results.query}“ {results.where}</span>
                <button onclick={() => { filter = ""; endSearch(); }}><X size={14} /> Suche beenden</button>
              </div>
            {:else if filter.trim()}
              <div class="searchbar">
                <button disabled={!current || searching} onclick={() => search(true)}>
                  {searching ? "Suche läuft …" : `Auf dem Server in „${current ? folderName(current.account, current.folder) : ""}“ suchen`}</button>
                <button disabled={searching} onclick={() => search(false)}>In allen Ordnern suchen</button>
              </div>
            {/if}
            <div class="rows" class:table class:fresh={listFresh} onscroll={listScroll} bind:this={listEl}>
            {#if messages.length && !shown.length && (quick !== "all" || activeCats.length)}
              <div class="hint emptyfilter">Keine Mails für diesen Filter.
                <button class="btn" onclick={() => { quick = "all"; catFilter = []; }}>Alle Mails zeigen</button></div>
            {/if}
            {#key listKey}
            {#if flat.length}
            <div style:--cols={table ? gridTemplate(cols) : null} style:min-width={table ? `${minTableWidth(cols) + 28 + 22 + 16}px` : null}>
            {#if table}
              <TableHead {cols} recipients={listRecipients} onsort={sortColumn}
                onmenu={(e) => (pop = { kind: "columns", at: { left: e.clientX, right: e.clientX, top: e.clientY, bottom: e.clientY } })} />
            {/if}
            <div class="vrows" bind:this={rowsEl} style:padding-top="{vwin.top}px" style:padding-bottom="{vwin.bottom}px">
            {#each blockList.slice(vwin.first, vwin.last + 1) as blk (blk.i)}
              <div class="vblock" {@attach measureBlock(blk.i)}>
              {#each blk.items as it (it.key)}
                {#if "group" in it}<button class="group" aria-expanded={!it.closed} title={it.closed ? "Gruppe ausklappen" : "Gruppe einklappen"}
                  onclick={() => setGroups([it.id], !it.closed)} oncontextmenu={groupMenu}>
                  {#if it.closed}<ChevronRight size={14} />{:else}<ChevronDown size={14} />{/if}<span class="el">{it.group}</span>
                  {#if it.unread}<span class="unreaddot" role="img" title="Enthält ungelesene Mails" aria-label="Enthält ungelesene Mails"></span>{/if}</button>{:else}
                {@const m = it.m}
                {@const k = it.key}
                {@const lit = hoverKey === k || focusKey === k}
                {@const isChecked = checkedSet.has(keyOf(m))}
                {@const ai = unified || results ? accounts.findIndex((x) => x.id === m.account_id) : -1}
                {@const ti = threaded?.info.get(keyOf(m))}
                {@const open_ = ti ? expandedThreads.has(ti.thread) : false}
                {@const unread = !m.seen || (!!ti && !open_ && ti.unread > 0)}
                <div class="rowwrap" class:threadchild={ti?.child} role="presentation"
                  onmouseenter={() => (hoverKey = k)} onmouseleave={() => { if (hoverKey === k) hoverKey = null; }}
                  onfocusin={() => (focusKey = k)} onfocusout={() => { if (focusKey === k) focusKey = null; }}>
                  <button class="row" class:card={!table} class:trow={table} data-key={keyOf(m)} class:unread class:selected={checked.length ? isChecked : keyOf(m) === selectedId}
                    class:picking={checked.length > 0}
                    draggable="true" ondragstart={(e) => dragStart(e, m)} ondragend={() => { dragged = null; draggedMany = []; dropTarget = null; ghost = null; }}
                    oncontextmenu={(e) => mailMenu(e, m)}
                    onclick={(e) => rowClick(e, m)} ondblclick={(e) => !e.ctrlKey && !e.shiftKey && !e.metaKey && selectMessage(m, true)}
                    onkeydown={(e) => e.key === "Enter" && selectMessage(m, true)}>
                    {#if table}
                      {@render avatarPick(m, 26, lit, isChecked, ai, false)}
                      {#each cols as c (c.id)}{@render tableCell(c.id, m, unread, ti, open_)}{/each}
                    {:else}
                      {@render avatarPick(m, 40, lit, isChecked, accounts.length > 1 ? ai : -1, true)}
                      <span class="text">
                        <span class="line"><span class="from">{@render senderName(m)}</span>
                          {#if unread}<span class="unreaddot" title="Ungelesen"></span>{/if}
                          <span class="when">{shortDate(m.date)}</span></span>
                        <span class="line"><span class="subject">{m.subject || "(kein Betreff)"}</span>
                          <span class="meta">
                            {@render threadToggle(ti, open_)}
                            {@render importanceMark(m)}
                            {#if m.has_attachments}<Paperclip size={14} aria-label="Anhang" />{/if}
                            {#if m.flagged}<span class="flagged"><Flag size={14} aria-label="Markiert" /></span>{/if}
                            {#if m.keywords?.length}{@const cats = categoriesOf(m.keywords, settings.categories)}
                              {#if cats.length}<span class="catdots" role="img" title={cats.map((c) => c.name).join(", ")} aria-label="Tags: {cats.map((c) => c.name).join(', ')}">
                                {#each cats as c (c.keyword)}<span style:background={c.color}></span>{/each}</span>{/if}
                            {/if}
                          </span></span>
                        {#if results}<span class="where">{accounts.length > 1 ? `${accounts.find((a) => a.id === m.account_id)?.display_name ?? ""} · ` : ""}{folderName(m.account_id, m.folder)}</span>{/if}
                        <span class="preview">{m.preview}</span>
                        {@render plannedChip(m)}
                        {#if snoozeAt[m.id] && current && m.folder === current.folder}
                          <span class="snoozechip" title="Kommt am {new Date(snoozeAt[m.id]).toLocaleString('de-DE')} zurück">
                            <AlarmClock size={13} /> {snoozeLabel(snoozeAt[m.id])}</span>
                        {/if}
                      </span>
                    {/if}
                  </button>
                  {#if lit && !checked.length}
                  <span class="actions">
                    {#if isOutbox(m)}
                    <button onclick={() => sendOutboxNow(m)} disabled={outboxBusy} title="Jetzt senden" aria-label="Jetzt senden"><Send size={16} /></button>
                    {#if !plannedFor(m)}<button onclick={(e) => openSchedule(e, m)} disabled={outboxBusy} title="Zeitpunkt festlegen" aria-label="Zeitpunkt festlegen" aria-haspopup="dialog"><AlarmClock size={16} /></button>{/if}
                    <button onclick={() => cancelOutbox(m)} disabled={outboxBusy} title="Senden abbrechen" aria-label="Senden abbrechen"><X size={16} /></button>
                    {:else}
                    {#each hoverMenu.items as id (id)}
                      {@const txt = hoverMenu.text.includes(id)}
                      {#if id === "unread"}<button onclick={() => toggleSeen(m)} title={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}
                        aria-label={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}>
                        {#if m.seen}<Mail size={16} />{#if txt}<span>Ungelesen</span>{/if}{:else}<MailOpen size={16} />{#if txt}<span>Gelesen</span>{/if}{/if}</button>
                      {:else if id === "flag"}<button class:on={m.flagged} onclick={() => toggleFlag(m)} title={m.flagged ? "Markierung entfernen" : "Markieren"}
                        aria-label={m.flagged ? "Markierung entfernen" : "Markieren"}><Flag size={16} />{#if txt}<span>Markieren</span>{/if}</button>
                      {:else if id === "category"}{#if isImap(m.account_id)}<button onclick={(e) => categoryMenuFor(e, m)} title="Tag" aria-label="Tag" aria-haspopup="menu"><Tag size={16} />{#if txt}<span>Tag</span>{/if}</button>{/if}
                      {:else if id === "snooze"}{#if isImap(m.account_id) && !isSnoozeFolder(m.account_id, m.folder)}<button onclick={(e) => snoozeMenuFor(e, m)} title="Wiedervorlage" aria-label="Wiedervorlage" aria-haspopup="menu"><AlarmClock size={16} />{#if txt}<span>Wiedervorlage</span>{/if}</button>{/if}
                      {:else if id === "archive"}{#if m.folder !== archivePath(m.account_id)}<button onclick={() => archive(m)} title="Archivieren (Rücktaste)" aria-label="Archivieren"><Archive size={16} />{#if txt}<span>Archivieren</span>{/if}</button>{/if}
                      {:else if id === "delete"}<button onclick={() => remove(m)} title="Löschen (Entf)" aria-label="Löschen"><Trash2 size={16} />{#if txt}<span>Löschen</span>{/if}</button>
                      {/if}
                    {/each}
                    {/if}
                  </span>
                  {/if}
                </div>
                {/if}
              {/each}
              </div>
            {/each}
            </div>
            </div>
            {:else if !messages.length && !results && (loadingList || firstSync)}
              <div class="skel" role="status" aria-label="Mails werden geladen">
                {#each { length: 9 } as _, i (i)}
                  {#if table}<div class="skelrow line"><i class="round small"></i><i style:width="18%"></i><i style:width="{[42, 31, 48, 36, 27][i % 5]}%"></i></div>
                  {:else}<div class="skelrow card"><i class="round"></i><span><i style:width="{[46, 58, 39][i % 3]}%"></i><i style:width="{[82, 68, 90, 74][i % 4]}%"></i><i style:width="{[94, 78, 86][i % 3]}%"></i></span></div>{/if}
                {/each}
              </div>
            {:else if !messages.length || (quick === "all" && !activeCats.length)}
              <div class="empty">{results || filter.trim() ? "Keine Treffer." : current?.folder === api.OUTBOX ? "Der Postausgang ist leer. Hier warten Mails, die ohne Verbindung noch nicht gesendet werden konnten." : current || unified ? "In diesem Ordner sind keine Mails." : ""}</div>
            {/if}
            {/key}
            {#if canLoadMore && messages.length}
              <button class="more" onclick={loadMore} disabled={loadingMore}>
                {loadingMore ? "Wird geladen …" : `Ältere Nachrichten vom Server laden (${(currentFolderInfo?.total ?? 0) - messages.length} außerhalb des Offline-Zeitraums)`}
              </button>
            {/if}
            </div>
          </section>
          {#if pane === "right"}
            <Splitter label="Breite der Nachrichtenliste" size={listW} min={260} max={Math.max(260, Math.min(900, stageW - 400))}
              onchange={(v) => (settings.listWidth = v)} ondone={save} />
          {:else if pane === "bottom"}
            <Splitter vertical label="Höhe der Nachrichtenliste" size={settings.listHeight} min={180} max={900}
              onchange={(v) => (settings.listHeight = v)} ondone={save} />
          {/if}
          <!-- Mit offenem Editor bleibt der Bereich immer bestehen, sonst ginge der Text beim Verkleinern des Fensters verloren. -->
          {#if pane !== "off" || fullView || compose}{@render reader()}{/if}
        </div>
        {#if settingsTab}
          <div class="over">
            <SettingsView bind:tab={settingsTab} {accounts} {folders} onclose={() => (settingsTab = null)}
              onremoved={async () => { current = null; open = null; messages = []; await reloadAll(); }}
              onedit={(a) => (editAccount = a)} onchanged={reloadAll}
              onadd={() => (showDialog = true)} onpst={() => (pstDialog = {})} ontakeover={() => takeOver(true).catch(show)} />
          </div>
        {:else if view === "contacts"}
          <div class="over"><ContactsView onwrite={writeTo} /></div>
        {:else if view === "calendar"}
          <div class="over"><CalendarView /></div>
        {/if}
      </div>
      {#if showDay}
        <DayColumn person={open && !compose ? { name: open.summary.from.name, email: open.summary.from.email, avatar: open.summary.avatar } : null}
          refresh={view} onwrite={writeTo} oncalendar={() => showView("calendar")} onerror={show} />
      {/if}
    </div>
  {/if}
</div>

{#if pop?.kind === "view"}
  <Popover at={pop.at} label="Ansicht" width={320} onclose={() => (pop = null)}>
    <div class="head">Mailliste</div>
    <div class="block"><div class="seg fill" role="group" aria-label="Mailliste">
      {#each LIST_MODES as o (o.id)}<button aria-pressed={settings.listMode === o.id} onclick={() => setListMode(o.id)}>{o.label}</button>{/each}
    </div></div>
    <div class="head">Dichte der Mailliste</div>
    <div class="block"><div class="seg fill" role="group" aria-label="Dichte der Mailliste">
      {#each [["compact", "Kompakt"], ["normal", "Normal"], ["wide", "Luftig"]] as const as [d, l] (d)}<button aria-pressed={settings.density === d} onclick={() => { settings.density = d; applyAppearance(); save(); }}>{l}</button>{/each}
    </div></div>
    <div class="head">Lesebereich</div>
    <div class="block"><div class="seg fill" role="group" aria-label="Lesebereich">
      {#each PANES as o (o.id)}<button aria-pressed={settings.readingPane === o.id} onclick={() => setPane(o.id)}>{o.label}</button>{/each}
    </div></div>
    <label class="item"><span class="grow">Schmale Ordnerleiste</span><input type="checkbox" class="switch" checked={rail} onchange={(e) => setRail(e.currentTarget.checked)} /></label>
    <label class="item"><span class="grow">Tagesspalte</span><input type="checkbox" class="switch" checked={settings.dayColumn} onchange={toggleDay} /></label>
    <label class="item"><span class="grow">Dunkel</span><input type="checkbox" class="switch" checked={appDark}
      onchange={(e) => { settings.theme = e.currentTarget.checked ? "dark" : "light"; applyAppearance(); save(); }} /></label>
    {#if table}
      <div class="rule"></div>
      <div class="head">Spalten der Tabelle</div>
      <ColumnList />
    {/if}
    <div class="rule"></div>
    <button class="item" onclick={() => { pop = null; settingsTab = "appearance"; }}><span class="grow">Alle Einstellungen zur Darstellung</span><ChevronRight size={16} /></button>
  </Popover>
{:else if pop?.kind === "columns"}
  <Popover at={pop.at} label="Spalten" width={280} onclose={() => (pop = null)}>
    <div class="head">Spalten der Tabelle</div>
    <ColumnList />
  </Popover>
{:else if pop?.kind === "schedule" && pop.m}
  {@const m = pop.m}
  <Popover at={pop.at} label="Zeitpunkt zum Senden" width={300} onclose={() => (pop = null)}>
    <div class="head">Senden am</div>
    <div class="block"><SchedulePicker start={plannedFor(m) ?? new Date(Date.now() + 3600_000)} onpick={(d) => void reschedule(m, d)} /></div>
  </Popover>
{:else if pop?.kind === "filter"}
  {@const dl = directionLabels(settings.sortBy)}
  <Popover at={pop.at} label="Filtern und sortieren" width={300} onclose={() => (pop = null)}>
    <div class="head">Zeigen</div>
    <div class="block"><div class="seg fill" role="group" aria-label="Zeigen">
      {#each QUICK_FILTERS as q (q.id)}<button aria-pressed={quick === q.id} onclick={() => (quick = q.id)}>{q.label}</button>{/each}
    </div></div>
    {#if settings.categories.length}
      <div class="head">Mit Tag</div>
      <div class="block tagpick">
        {#each settings.categories as c (c.keyword)}
          <button class="chip" class:on={activeCats.includes(c.keyword)} aria-pressed={activeCats.includes(c.keyword)} onclick={() => toggleCat(c.keyword)}><span class="dot" style:background={c.color}></span>{c.name}</button>
        {/each}
      </div>
    {/if}
    <div class="rule"></div>
    <div class="head">Sortieren nach</div>
    {#each SORT_OPTIONS as o (o.id)}
      <button class="item" role="menuitemradio" aria-checked={settings.sortBy === o.id} onclick={() => setSort(o.id)}>
        <span class="grow">{o.label}</span><span class="tick">{#if settings.sortBy === o.id}<Check size={16} />{/if}</span></button>
    {/each}
    <div class="block"><div class="seg fill" role="group" aria-label="Richtung">
      {#each [false, true] as asc (asc)}<button aria-pressed={settings.sortAsc === asc} onclick={() => { settings.sortAsc = asc; save(); }}>{dl[asc ? 1 : 0]}</button>{/each}
    </div></div>
    <div class="rule"></div>
    <label class="item" title="Zwischenüberschriften wie „Heute“ und „Gestern“, bei Sortierung nach Datum"><span class="grow">Nach Tagen gruppieren</span>
      <input type="checkbox" class="switch" bind:checked={settings.groupByDay} onchange={save} disabled={settings.sortBy !== "date"} /></label>
    <label class="item" title="Mails mit gleichem Betreff zusammenfassen, bei Sortierung nach Datum"><span class="grow">Unterhaltungen zusammenfassen</span>
      <input type="checkbox" class="switch" bind:checked={settings.conversations} onchange={save} disabled={settings.sortBy !== "date"} /></label>
  </Popover>
{/if}

{#if showDialog}
  <AccountDialog vault={status?.secrets === "vault"} onclose={() => (showDialog = false)} onadded={added} />
{/if}

{#if editAccount}
  <AccountDialog vault={status?.secrets === "vault"} edit={editAccount} onclose={() => (editAccount = null)}
    onadded={async (a) => { editAccount = null; notice = `Konto ${a.email} gespeichert.`; await reloadAll(); }} />
{/if}

{#if quitAsk}
  <QuitDialog lines={quitAsk.lines} countdown={quitAsk.countdown} oncancel={() => (quitAsk = null)}
    onquit={() => { quitAsk = null; void api.quitApp(); }} />
{/if}

{#if ctx}
  <ContextMenu x={ctx.x} y={ctx.y} items={ctx.items} onclose={() => (ctx = null)} />
{/if}

{#if picker}
  <FolderPicker title={picker.title} folders={folders[picker.account] ?? []} root={rootOf(picker.account)}
    exclude={picker.exclude} allowTop={picker.allowTop} action={picker.action}
    onpick={picker.onpick} onclose={() => (picker = null)} />
{/if}

{#if sourceOf}
  {@const m = sourceOf}
  <SourceDialog subject={m.subject} load={() => api.messageSource(m.account_id, m.folder, m.id)} onclose={() => (sourceOf = null)} />
{/if}

{#if prompt}
  <PromptDialog title={prompt.title} text={prompt.text} value={prompt.value} action={prompt.action} danger={prompt.danger} label={prompt.label} secret={prompt.secret}
    alt={prompt.alt} note={prompt.note} onsubmit={prompt.onsubmit} onclose={() => (prompt = null)} />
{/if}


{#if pstDialog}
  <PstImportDialog {accounts} account={pstDialog.account} onstart={startPstImport} onclose={() => (pstDialog = null)} />
{/if}

{#if ghost}
  {@const g = ghost}
  <!-- Gezogene Mail: schrumpft von Zeilengröße auf ein kleines Kärtchen neben dem Zeiger. -->
  <div class="drag-ghost" class:small={g.small} aria-hidden="true"
    style:left="{g.x}px" style:top="{g.y}px" style:--w="{g.w}px" style:--h="{g.h}px" style:--dx="{-g.dx}px" style:--dy="{-g.dy}px">
    <Avatar avatar={g.m.avatar} size={20} />
    <span class="dg-from">{g.m.from.name || g.m.from.email}</span>
    {#if g.count > 1}<span class="dg-count">{g.count}</span>{/if}
  </div>
{/if}

{#if game}
  <Minigame onclose={() => (game = false)} />
{/if}

{#if notice}
  {#key notice}
    <div class="notice" role="status" onmouseenter={() => clearTimeout(noticeTimer)} onmouseleave={() => holdNotice(3000)}>
      <span>{notice}</span><button onclick={() => (notice = null)} aria-label="Schließen"><X size={14} /></button>
    </div>
  {/key}
{/if}

{#if takingOver}
  <div class="toast" role="status"><span>Konten und Einstellungen werden übernommen …</span></div>
{/if}

{#if toast}
  <div class="toast" role="status" transition:fly={{ y: 10, duration: calm() ? 0 : 220 }}>
    <span>{toast.text}</span>
    {#if toast.undo.length}<button onclick={undoLast} title="Strg+Z">Rückgängig</button>{/if}
    {#if toast.action}{@const a = toast.action}<button onclick={a.run}>{a.label}</button>{/if}
    <button class="x" onclick={() => (toast = null)} aria-label="Schließen"><X size={14} /></button>
  </div>
{/if}
