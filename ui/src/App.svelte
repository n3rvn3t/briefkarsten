<script lang="ts">
  import { tick, untrack } from "svelte";
  import CommandPalette from "./lib/CommandPalette.svelte";
  import { isPaletteKey } from "./lib/shortcuts";
  import { BLOCK, averageItemHeight, blockOffset, chunk, visibleWindow } from "./lib/vlist";
  import type { Command } from "./lib/palette";
  import Minigame from "./lib/Minigame.svelte";
  import { secretWatcher } from "./lib/minigame";
  import AccountDialog from "./lib/AccountDialog.svelte";
  import SecretsDialog from "./lib/SecretsDialog.svelte";
  import Avatar from "./lib/Avatar.svelte";
  import Composer from "./lib/Composer.svelte";
  import { initCompose, initFromDraft, type ComposeInit, type ComposeMode } from "./lib/compose";
  import SettingsDialog from "./lib/SettingsDialog.svelte";
  import QuitDialog from "./lib/QuitDialog.svelte";
  import { detachedComposers, openComposerCount, quitQuestion, saveDetached, saveOpenComposers } from "./lib/quit";
  import UpdateBar from "./lib/UpdateBar.svelte";
  import SyncStatus from "./lib/SyncStatus.svelte";
  import { onSync, onError as onSyncError, onOnline, noticeFor, type AcctSync, type LoadProgress, type SyncError } from "./lib/syncstatus";
  import Splitter from "./lib/Splitter.svelte";
  import { arrange, autoRoot, collapseEnd, collapseTree, decodeUtf7, ROLE_NAMES } from "./lib/folders";
  import {
    accountColor, accountTint, ACCENTS, applyAppearance, folderColor, folderCountMode, folderHidden, moveFolderSettings, RIBBON_ITEMS, save,
    setActiveAccount, setFolderColor, setFolderCountMode, setFolderHidden, settings, type Accent, type RibbonId,
  } from "./lib/settings.svelte";
  import * as api from "./lib/api";
  import MenuIcon from "@lucide/svelte/icons/menu";
  import UserPlus from "@lucide/svelte/icons/user-plus";
  import UserX from "@lucide/svelte/icons/user-x";
  import MailX from "@lucide/svelte/icons/mail-x";
  import SettingsIcon from "@lucide/svelte/icons/settings";
  import Palette from "@lucide/svelte/icons/palette";
  import Power from "@lucide/svelte/icons/power";
  import MailPlus from "@lucide/svelte/icons/mail-plus";
  import Reply from "@lucide/svelte/icons/reply";
  import ReplyAll from "@lucide/svelte/icons/reply-all";
  import Forward from "@lucide/svelte/icons/forward";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Search from "@lucide/svelte/icons/search";
  import ArrowDownWideNarrow from "@lucide/svelte/icons/arrow-down-wide-narrow";
  import ArrowUpNarrowWide from "@lucide/svelte/icons/arrow-up-narrow-wide";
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
  import Mails from "@lucide/svelte/icons/mails";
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
  import { addOperator, matches, OPERATORS, parseQuery } from "./lib/search";
  import { imagesTrusted, MAIL_ZOOM, signsReplies, trustImages } from "./lib/settings.svelte";
  import { groupOf, menuConf, type MenuId } from "./lib/menus";
  import Minus from "@lucide/svelte/icons/minus";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import { fly } from "svelte/transition";
  import Plus from "@lucide/svelte/icons/plus";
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
  import FileUp from "@lucide/svelte/icons/file-up";
  import FolderPen from "@lucide/svelte/icons/folder-pen";
  import FolderTree from "@lucide/svelte/icons/folder-tree";
  import FolderX from "@lucide/svelte/icons/folder-x";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import GripVertical from "@lucide/svelte/icons/grip-vertical";
  import ShieldAlert from "@lucide/svelte/icons/shield-alert";
  import ChevronsLeft from "@lucide/svelte/icons/chevrons-left";
  import ChevronsRight from "@lucide/svelte/icons/chevrons-right";
  import Printer from "@lucide/svelte/icons/printer";
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import { mailKey, toggleLight } from "./lib/mailtheme";
  import { printMessage } from "./lib/print";
  import { categoriesOf, hasCategory, type Category } from "./lib/categories";
  import Tag from "@lucide/svelte/icons/tag";
  import { noticeDuration } from "./lib/notice";
  import { listDate } from "./lib/dates";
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
  let filter = $state("");
  // Hilfe mit Suchoperatoren unter dem Suchfeld, solange es den Fokus hat.
  let searchHelp = $state<{ top: number; right: number } | null>(null);
  function openSearchHelp() {
    const r = searchField?.getBoundingClientRect();
    if (r) searchHelp = { top: r.bottom + 6, right: Math.max(8, window.innerWidth - r.right) };
  }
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
  let palette = $state(false);
  let searchField: HTMLInputElement | undefined = $state();
  let syncing = $state(false);
  let compose = $state<ComposeInit | null>(null);
  let menuOpen = $state(false);
  // PST-Import: Dialog offen (mit vorgewähltem Konto) und laufende Importe.
  let pstDialog = $state<{ account?: string } | null>(null);
  let pstRunning = $state(0);

  async function startPstImport(accountId: string, file: api.PstChosen) {
    pstDialog = null;
    pstRunning++;
    notice = `Import von „${file.name}“ läuft. Den Fortschritt zeigt der Kringel oben rechts neben der Suche.`;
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
  let settingsTab = $state<"general" | "appearance" | "ribbon" | "privacy" | "accounts" | "rules" | "categories" | null>(null);
  // Vollansicht: Nachricht oder Editor über Liste und Lesebereich.
  let fullView = $state(false);

  applyAppearance();
  const paneOff = $derived(settings.readingPane === "off");

  // Bereich: Mail oder Kontakte (unten in der Ordnerleiste umschaltbar).
  let view = $state<"mail" | "contacts" | "calendar">("mail");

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
    view = "mail";
    startCompose("new");
    if (compose) compose = { ...compose, to };
  }

  async function startCompose(mode: ComposeMode) {
    view = "mail";
    const accountId = (mode === "new" ? current?.account : open?.summary.account_id) ?? accounts[0]?.id;
    if (!accountId) return;
    const signature = mode === "new" || signsReplies(settings, accountId) ? settings.signatures[accountId] ?? null : null;
    const source = mode === "new" ? null : open;
    // Weiterleiten: die Anhänge der Mail mitschicken.
    const files = mode === "forward" && source?.attachments.length
      ? await api.attachmentFiles(source.summary.account_id, source.summary.folder, source.summary.id).catch((e) => { show(e); return []; })
      : [];
    compose = { ...initCompose(mode, accounts, accountId, source, signature), files };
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

  // Dateiendungen, die Programme oder Skripte sein können (wie RISKY im Backend).
  const RISKY_EXT = /\.(exe|msi|msp|desktop|bat|cmd|com|scr|pif|cpl|ps1|psm1|vbs|vbe|js|jse|wsf|wsh|hta|lnk|reg|jar|dll|sh|run|app|dmg|pkg|deb|rpm|appimage|iso|img|vhd|vhdx|docm|xlsm|pptm|one)$/i;

  // Klick auf einen Anhang: erst fragen, ob öffnen oder speichern.
  function askAtt(a: { part: number; name: string; size: number }) {
    if (!open) return;
    const risky = RISKY_EXT.test(a.name);
    const from = open.summary.from.name ? `${open.summary.from.name} <${open.summary.from.email}>` : open.summary.from.email;
    prompt = {
      title: `Anhang „${a.name}“`,
      text: `${formatSize(a.size)} von ${from}\n\n` + (risky
        ? "Vorsicht: Diese Datei kann ein Programm sein. Sie lässt sich nur speichern; prüfe sie vor dem Öffnen."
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
      const when = new Date(info.sendAt * 1000).toLocaleString("de-DE", { weekday: "short", day: "numeric", month: "numeric", hour: "2-digit", minute: "2-digit" });
      notice = `Geplant für ${when}. Bis dahin liegt die Nachricht im Postausgang.`;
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
    void [current?.account, current?.folder, unified, rail, accounts.length, settings.collapsed.length, settings.folderWidth, JSON.stringify(settings.hiddenFolders), settings.moreOpen.length, JSON.stringify(settings.closedFolders), ...Object.values(folders).map((l) => l?.length)];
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
  const visible = $derived(
    results ? messages : ((q) => messages.filter((m) => matches(q, m)))(parseQuery(filter)),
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
  let sortMenu = $state(false);
  let catFilter = $state<string[]>([]);
  let catMenu = $state(false);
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
  const groups = $derived(groupMessages(shown, settings.sortBy, group, (m) => threaded?.info.get(keyOf(m))?.head ?? m));

  // Virtuelle Liste: Gruppenköpfe und Mails als flache Folge, in Blöcken gerendert.
  // Nur Blöcke im sichtbaren Bereich (plus Puffer) stehen im DOM, siehe lib/vlist.ts.
  type ListItem = { group: string; key: string } | { m: MessageSummary; key: string };
  const flat = $derived(groups.flatMap((g): ListItem[] => [{ group: g.label, key: `g\u0000${g.key}` }, ...g.items.map((m) => ({ m, key: keyOf(m) }))]));
  const blocks = $derived(chunk(flat));
  const blockCounts = $derived(blocks.map((b) => b.length));
  const blockList = $derived(blocks.map((items, i) => ({ i, items })));
  let listEl = $state<HTMLElement | null>(null);
  let rowsEl = $state<HTMLElement | null>(null);
  let listScrollTop = $state(0);
  let listView = $state(900);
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
    const find = () => document.querySelector<HTMLElement>(`.list .row[data-key="${CSS.escape(key)}"]`);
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
  const openCur = $derived(open ? messages.find((x) => keyOf(x) === keyOf(open!.summary)) ?? open.summary : null);

  function setSort(by: SortBy) {
    if (by === settings.sortBy) return;
    settings.sortBy = by;
    settings.sortAsc = defaultAsc(by);
  }

  function shortDate(iso: string): string {
    return listDate(new Date(iso));
  }

  function show(e: unknown) {
    notice = String(e);
  }

  async function loadFolders(accountId: string) {
    folders[accountId] = await api.listFolders(accountId);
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

  async function loadMessages() {
    if (results) return;
    if (unified) {
      const lists = await Promise.all(inboxes().map((i) => api.listMessages(i.account, i.folder, 0, listLimit)));
      if (unified && !results) {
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
    return `An: ${names.slice(0, 2).join(", ")}${names.length > 2 ? ` +${names.length - 2}` : ""}`;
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
    view = "mail";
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
    await loadMessages().catch(show);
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
    view = "mail";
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
    await loadMessages().catch(show);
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
    selectedId = keyOf(m);
    saved = null;
    loadingMessage = true;
    try {
      if (isOutbox(m)) {
        open = await api.getOutboxMessage(m.account_id, outboxNo(m));
        return;
      }
      open = await api.getMessage(m.account_id, m.folder, m.id, imagesTrusted(m.from.email));
      if (full && open.draft) editDraft();
      seenLater.open(m);
    } catch (e) {
      show(e);
    } finally {
      loadingMessage = false;
    }
  }

  const selected = $derived(messages.find((m) => keyOf(m) === selectedId) ?? null);

  // ----- Mehrfachauswahl (Strg+Klick, Umschalt+Klick, Strg+A, Kästchen am Avatar) -----
  let checked = $state<string[]>([]);
  let anchor: string | null = null;
  const checkedSet = $derived(new Set(checked));
  const checkedMsgs = $derived(visible.filter((m) => checkedSet.has(keyOf(m))));
  const multi = $derived(checkedMsgs.length > 1);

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
    const keys = shown.map(keyOf);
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
        "sep",
        { label: `${plural(ms.length)} löschen`, icon: Trash2, action: () => bulkDelete(ms), danger: true, hint: "Entf" },
        "sep",
        { label: "Auswahl aufheben", icon: X, action: clearChecked, hint: "Esc" },
      ],
    };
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
    const list = shown;
    const i = list.findIndex((x) => x === m);
    const next = list[i + 1] ?? list[i - 1] ?? null;
    messages = messages.filter((x) => x !== m);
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
  let ctx = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  let picker = $state<{
    title: string; account: string; exclude: string[]; allowTop: boolean; action: string; onpick: (p: string | null) => void;
  } | null>(null);
  // Quelltext-Ansicht einer Mail (Kopfzeilen und Rohdaten).
  let sourceOf = $state<MessageSummary | null>(null);

  let prompt = $state<{
    title: string; text?: string; value?: string; action: string; danger?: boolean; onsubmit: (v: string) => Promise<void>;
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

  async function mailMenu(e: MouseEvent, m: MessageSummary) {
    e.preventDefault();
    if (isOutbox(m)) return;
    const at = { x: e.clientX, y: e.clientY };
    if (multi && checkedSet.has(keyOf(m))) return bulkMenu(at, checkedMsgs);
    clearChecked();
    if (selectedId !== keyOf(m)) selectMessage(m);
    const isJunk = m.folder === junkPath(m.account_id);
    const reply = (mode: ComposeMode) => async () => {
      await selectMessage(m);
      startCompose(mode);
    };
    const defs: Record<string, MenuItem> = {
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
    const order = menuConf(settings.menus, "context").items;
    if (!order.length) return;
    ctx = { ...at, items: order.flatMap((id, i): (MenuItem | "sep")[] => (sepBefore("context", order, i) ? ["sep", defs[id]] : [defs[id]])) };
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

  function quickMenu(e: MouseEvent) {
    e.preventDefault();
    const set = (icons: boolean) => { settings.quickIcons = icons; save(); };
    ctx = {
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: "Filter als Text", icon: settings.quickIcons ? undefined : Check, action: () => set(false), checked: !settings.quickIcons },
        { label: "Filter als Symbole", icon: settings.quickIcons ? Check : undefined, action: () => set(true), checked: settings.quickIcons },
      ],
    };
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
  const RAIL = 56;
  const rail = $derived(settings.foldersCollapsed);
  function setRail(on: boolean) {
    settings.foldersCollapsed = on;
    if (!on && settings.folderWidth < 150) settings.folderWidth = 230;
    save();
  }
  // Hinweis-Pfeile, wenn in der schmalen Leiste oben oder unten noch Symbole versteckt sind.
  let railUp = $state(false);
  let railDown = $state(false);
  function railScroll() {
    if (!folderNav || !rail) { railUp = railDown = false; return; }
    railUp = folderNav.scrollTop > 2;
    railDown = folderNav.scrollTop + folderNav.clientHeight < folderNav.scrollHeight - 2;
  }
  $effect(() => {
    void [rail, accounts.length, ...Object.values(folders).map((l) => l?.length)];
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

  function dragOver(e: DragEvent, account: string, path: string) {
    if (!dragged || dragged.account_id !== account || dragged.folder === path) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = e.ctrlKey ? "copy" : "move";
    dropTarget = `${account}\u0000${path}`;
  }

  function drop(e: DragEvent, path: string) {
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

  // Befehle für die Palette (Strg+K), jedes Mal frisch aus dem aktuellen Zustand gebaut.
  function paletteCommands(): Command[] {
    const cmds: Command[] = [];
    const shortcuts: Partial<Record<RibbonId, string>> = { delete: "Entf", archive: "Rücktaste", print: "Strg+P" };
    for (const item of RIBBON_ITEMS) {
      cmds.push({ id: `do:${item.id}`, label: item.label, group: "Befehle", shortcut: shortcuts[item.id],
        disabled: ribbonDisabled(item.id), run: () => ribbonAction(item.id) });
    }
    cmds.push({ id: "go:calendar", label: "Kalender", group: "Gehe zu", keywords: "termine", run: () => (view = "calendar") });
    cmds.push({ id: "go:contacts", label: "Kontakte", group: "Gehe zu", keywords: "adressbuch personen", run: () => (view = "contacts") });
    cmds.push({ id: "do:search", label: "Suchen", group: "Befehle", keywords: "finden filter", run: () => searchField?.focus() });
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
      { id: "set:general", label: "Allgemeine Einstellungen", group: "Einstellungen", keywords: "benachrichtigungen lesebereich signatur", run: () => (settingsTab = "general") },
      { id: "set:appearance", label: "Darstellung anpassen", group: "Einstellungen", keywords: "farbe akzent schrift avatare", run: () => (settingsTab = "appearance") },
      { id: "set:ribbon", label: "Menüs anpassen", group: "Einstellungen", run: () => (settingsTab = "ribbon") },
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
    if (isPaletteKey(e)) {
      e.preventDefault();
      if (!compose && !showDialog && !editAccount && !prompt && !picker) palette = !palette;
      return;
    }
    if (palette) return;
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
    const busy = compose || settingsTab || showDialog || editAccount || ctx || picker || prompt || view !== "mail";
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
    if (t.closest(".reader, .menu, .palette, [role=dialog]")) return false;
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
    if (fullView || !shown.length) return false;
    const i = shown.findIndex((m) => keyOf(m) === selectedId);
    const next = i < 0 ? shown[0] : shown[i + dir];
    if (!next) return true;
    if (checked.length) clearChecked();
    if (paneOff) selectedId = keyOf(next);
    else selectMessage(next);
    tick().then(() => revealRow(keyOf(next))).then((row) => row?.focus({ preventScroll: true }));
    return true;
  }

  const ribbonDisabled = (id: RibbonId) =>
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
    ribbonMenu(e, snoozeOptions().map((o) => ({ label: o.label, hint: o.hint, icon: AlarmClock, action: () => snooze(m, o.at) })));
  }
  function categoryMenuFor(e: MouseEvent, m: MessageSummary) {
    ribbonMenu(e, categoryMenu(m).map((s) => ("color" in s
      ? { label: s.label, color: s.color, checked: s.checked, action: s.action }
      : { label: s.label, icon: Tag, action: s.action })));
  }

  function ribbonMenu(e: MouseEvent | undefined, items: MenuItem[]) {
    const r = (e?.currentTarget as HTMLElement | undefined)?.getBoundingClientRect();
    ctx = { x: r ? r.left : window.innerWidth / 2 - 100, y: r ? r.bottom + 4 : 80, items };
  }

  function ribbonAction(id: RibbonId, e?: MouseEvent) {
    if (id === "category" && selected) {
      const m = selected;
      return ribbonMenu(e, categoryMenu(m).map((s) => ("color" in s
        ? { label: s.label, color: s.color, checked: s.checked, action: s.action }
        : { label: s.label, icon: Tag, action: s.action })));
    }
    if (id === "snooze" && selected) {
      const m = selected;
      return ribbonMenu(e, snoozeOptions().map((o) => ({ label: o.label, hint: o.hint, icon: AlarmClock, action: () => snooze(m, o.at) })));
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
          : o.send_at * 1000 > Date.now() + 60_000 ? `Geplant für ${new Date(o.send_at * 1000).toLocaleString("de-DE", { weekday: "short", day: "numeric", month: "numeric", hour: "2-digit", minute: "2-digit" })}`
          : o.send_at * 1000 > Date.now() ? "Wird gleich gesendet" : "Wartet auf Verbindung zum Postausgangsserver",
        date: new Date(o.created * 1000).toISOString(), seen: true, flagged: false, has_attachments: false,
        avatar: { kind: "initials", text: first.slice(0, 1).toUpperCase(), color: "#8a8886" },
        to: o.recipients.map((email) => ({ name: null, email })), keywords: [],
      };
    });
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
      compose = { ...initFromDraft(open), draftId: null, replaceId: null, files, outbox: { accountId: m.account_id, id: n } };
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

  async function init() {
    status = await api.appStatus();
    api.setNotifications(settings.notifications, settings.avatars !== "initials").catch(() => {});
    api.setBackground(settings.background).catch(() => {});
    // „Beenden“ im Infobereich hat die Oberfläche geöffnet, damit sie nachfragt.
    if (await api.takeQuitRequest().catch(() => false)) void requestQuit();
    if (!status.ready) return;
    await reloadAll();
    if (accounts.length === 0) showDialog = true;
  }

  // Statusanzeige neben der Suche: Ordner, deren Mails gerade in Paketen nachgeladen werden,
  // und je Konto, ob ein Abgleich läuft oder zuletzt ein Fehler kam.
  let loading = $state<LoadProgress[]>([]);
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

<svelte:window ondragovercapture={dragMove} ondrop={() => (ghost = null)} onfocus={() => refreshCurrent()} onclick={(e) => menuOpen && !(e.target as Element).closest(".menu") && (menuOpen = false)}
  onkeydown={(e) => {
    globalKeys(e);
    if (e.key !== "Escape") return;
    if (game) return;
    if (menuOpen) menuOpen = false;
    else if (fullView && !compose && !settingsTab && !showDialog && !ctx && !picker && !prompt) closeFull();
  }} />

<!-- Postausgang je Konto, direkt unter „Gesendet“: Mails, die noch auf eine Verbindung warten. -->
{#snippet outboxFolder(id: string)}
  {@const n = outboxOf(id).length}
  {@const tint = accountTint(id, accounts.findIndex((a) => a.id === id))}
  <button class="folder" class:active={current?.account === id && current.folder === api.OUTBOX} onclick={() => selectFolder(id, api.OUTBOX)}
    style:padding-left="17px" style:--acct={tint} title={n ? "Wartende Nachrichten ansehen oder jetzt senden" : "Hier landen Mails, die ohne Verbindung noch nicht gesendet wurden"}>
    <span class="icon" style:color={rail ? tint : null}><OutboxIcon size={16} strokeWidth={1.75} /></span>
    <span class="name">Postausgang</span>
    {#if n}<span class="count">{n}</span>{/if}
  </button>
{/snippet}

{#snippet reader()}
  <article class="reader" class:composing={compose} class:viewing={!compose && !multi && !!open}>
    {#if compose}
      {#key composeKey}
        <Composer init={compose} {accounts} onclose={closeCompose} onsent={sent} ondiscarded={draftGone} onsaved={draftStored}
          maximized={composeMax} onmaximize={paneOff ? undefined : () => (composeMax = !composeMax)} ondetach={detachCompose} />
      {/key}
    {:else if multi}
      {@const ms = checkedMsgs}
      <div class="bulk" aria-live="polite">
        <SquareCheck size={40} strokeWidth={1.5} />
        <h2>{plural(ms.length)} ausgewählt</h2>
        <div class="bulk-actions">
          {#each bulkMenuConf.items as id (id)}
            {@const txt = bulkMenuConf.text.includes(id)}
            {#if id === "read"}<button onclick={() => bulkSeen(ms, true)} disabled={ms.every((m) => m.seen)} title="Gelesen"><MailOpen size={16} />{#if txt} Gelesen{/if}</button>
            {:else if id === "unread"}<button onclick={() => bulkSeen(ms, false)} disabled={ms.every((m) => !m.seen)} title="Ungelesen"><Mail size={16} />{#if txt} Ungelesen{/if}</button>
            {:else if id === "flag"}<button onclick={() => bulkFlag(ms, true)} disabled={ms.every((m) => m.flagged)} title="Markieren"><Flag size={16} />{#if txt} Markieren{/if}</button>
            {:else if id === "unflag"}<button onclick={() => bulkFlag(ms, false)} disabled={ms.every((m) => !m.flagged)} title="Markierung entfernen"><Flag size={16} />{#if txt} Markierung entfernen{/if}</button>
            {:else if id === "archive"}<button onclick={() => bulkArchive(ms)} disabled={ms.every((m) => m.folder === archivePath(m.account_id))} title="Archivieren"><Archive size={16} />{#if txt} Archivieren{/if}</button>
            {:else if id === "move"}<button onclick={() => bulkPick(ms, false)} title="Verschieben"><FolderInput size={16} />{#if txt} Verschieben …{/if}</button>
            {:else if id === "copy"}<button onclick={() => bulkPick(ms, true)} title="Kopieren"><Copy size={16} />{#if txt} Kopieren …{/if}</button>
            {:else if id === "junk"}<button onclick={() => bulkJunk(ms)} disabled={ms.every((m) => !junkPath(m.account_id))} title="Junk"><Ban size={16} />
              {#if txt}{ms.every((m) => m.folder === junkPath(m.account_id)) ? "Kein Junk" : "Junk"}{/if}</button>
            {:else if id === "delete"}<button class="danger" onclick={() => bulkDelete(ms)} title="Löschen"><Trash2 size={16} />{#if txt} Löschen{/if}</button>
            {/if}
          {/each}
        </div>
        <button class="link" onclick={clearChecked}>Auswahl aufheben (Esc)</button>
        <p class="hint">Strg+Klick wählt einzelne Nachrichten, Umschalt+Klick einen Bereich, Strg+A alle.</p>
      </div>
    {:else if open}
      {#key keyOf(open.summary)}
      <div class="enter">
      <!-- Kopfbereich bleibt stehen, nur der Mailtext darunter scrollt. -->
      <div class="mailhead">
      <div class="quick" role="toolbar" aria-label="Schnellaktionen">
        {#if openCur && isOutbox(openCur)}{@const cur = openCur}
        <button onclick={() => sendOutboxNow(cur)} disabled={outboxBusy} title="Jetzt senden"><Send size={15} /><span>Jetzt senden</span></button>
        <button onclick={editOutbox} disabled={outboxBusy} title="Im Editor bearbeiten"><FilePen size={15} /><span>Bearbeiten</span></button>
        <button class="danger" onclick={() => cancelOutbox(cur)} disabled={outboxBusy} title="Nicht senden und aus dem Postausgang entfernen">
          <X size={15} /><span>Senden abbrechen</span></button>
        {:else if openCur}{@const cur = openCur}
        {#each readerMenu.items as id, i (id)}
          {@const txt = readerMenu.text.includes(id)}
          {#if sepBefore("reader", readerMenu.items, i) && (id !== "mailTheme" || showMailTheme)}<span class="sep"></span>{/if}
          {#if id === "reply"}<button onclick={() => startCompose("reply")} title="Antworten" aria-label="Antworten"><Reply size={15} />{#if txt}<span>Antworten</span>{/if}</button>
          {:else if id === "replyAll"}<button onclick={() => startCompose("reply_all")} title="Allen antworten" aria-label="Allen antworten"><ReplyAll size={15} />{#if txt}<span>Allen antworten</span>{/if}</button>
          {:else if id === "forward"}<button onclick={() => startCompose("forward")} title="Weiterleiten" aria-label="Weiterleiten"><Forward size={15} />{#if txt}<span>Weiterleiten</span>{/if}</button>
          {:else if id === "archive"}{#if cur.folder !== archivePath(cur.account_id)}<button onclick={() => archive(cur)} title="Archivieren" aria-label="Archivieren"><Archive size={15} />{#if txt}<span>Archivieren</span>{/if}</button>{/if}
          {:else if id === "delete"}<button class="danger" onclick={() => remove(cur)} title="Löschen" aria-label="Löschen"><Trash2 size={15} />{#if txt}<span>Löschen</span>{/if}</button>
          {:else if id === "flag"}<button class:on={cur.flagged} onclick={() => toggleFlag(cur)} title={cur.flagged ? "Markierung entfernen" : "Markieren"}
            aria-label={cur.flagged ? "Markierung entfernen" : "Markieren"} aria-pressed={cur.flagged}><Flag size={15} />{#if txt}<span>{cur.flagged ? "Markiert" : "Markieren"}</span>{/if}</button>
          {:else if id === "unread"}<button onclick={() => toggleSeen(cur)} title={cur.seen ? "Als ungelesen markieren" : "Als gelesen markieren"} aria-label={cur.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}>
            {#if cur.seen}<Mail size={15} />{#if txt}<span>Ungelesen</span>{/if}{:else}<MailOpen size={15} />{#if txt}<span>Gelesen</span>{/if}{/if}</button>
          {:else if id === "category"}<button onclick={(e) => categoryMenuFor(e, cur)} disabled={!isImap(cur.account_id)} title="Tag" aria-label="Tag"><Tag size={15} />{#if txt}<span>Tag</span>{/if}</button>
          {:else if id === "snooze"}<button onclick={(e) => snoozeMenuFor(e, cur)} disabled={!isImap(cur.account_id) || isSnoozeFolder(cur.account_id, cur.folder)} title="Wiedervorlage" aria-label="Wiedervorlage"><AlarmClock size={15} />{#if txt}<span>Wiedervorlage</span>{/if}</button>
          {:else if id === "print"}<button onclick={() => printMail(cur)} title="Drucken / als PDF speichern (Strg+P)" aria-label="Drucken"><Printer size={15} />{#if txt}<span>Drucken</span>{/if}</button>
          {:else if id === "mailTheme"}{#if showMailTheme}
            <button onclick={toggleMailLight} aria-pressed={openLight}
              title={openLight ? "Mail wieder dunkel anzeigen" : "Diese Mail hell anzeigen"} aria-label={openLight ? "Mail wieder dunkel anzeigen" : "Diese Mail hell anzeigen"}>
              {#if openLight}<Moon size={15} />{#if txt}<span>Dunkel</span>{/if}{:else}<Sun size={15} />{#if txt}<span>Hell</span>{/if}{/if}</button>{/if}
          {/if}
        {/each}
        {/if}
      </div>
      <h1>{open.summary.subject || "(kein Betreff)"}</h1>
      {#if openCur}{@const cats = categoriesOf(open.summary.keywords, settings.categories)}
        {#if cats.length}
          <div class="catchips" aria-label="Tags">
            {#each cats as c (c.keyword)}
              <button class="catchip" style:--cat={c.color} title="Tag „{c.name}“ entfernen" onclick={() => openCur && toggleCategory(openCur, c)}>
                <span class="dot"></span>{c.name}<X size={12} /></button>
            {/each}
          </div>
        {/if}
      {/if}
      <div class="sender">
        <Avatar avatar={open.summary.avatar} size={44} offline={isJunk(open.summary)} />
        <div>
          <div class="from">{open.summary.from.name ?? open.summary.from.email}
            <span class="addr" class:phish={!!open.phishing?.length && !phishTrusted(open.summary.from.email)}>&lt;{open.summary.from.email}&gt;</span></div>
          <div class="addr">An: {open.to.map((a) => a.name ?? a.email).join(", ")}</div>
          {#if open.cc.length}<div class="addr">Cc: {open.cc.map((a) => a.name ?? a.email).join(", ")}</div>{/if}
        </div>
        <div class="when">{new Date(open.summary.date).toLocaleString("de-DE")}</div>
      </div>
      {#if open.phishing?.length && !phishTrusted(open.summary.from.email)}
        {@const o = open}
        <div class="phish-box" role="alert">
          <span class="ic"><ShieldAlert size={20} /></span>
          <strong>Vorsicht, diese Nachricht könnte gefälscht sein (Phishing)</strong>
          <ul>{#each o.phishing ?? [] as r (r)}<li>{r}</li>{/each}</ul>
          {#if phishDetails}
            <div class="phish-details">
              <div>Absender: {o.summary.from.name ? `${o.summary.from.name} ` : ""}&lt;{o.summary.from.email}&gt;</div>
              <div>Prüfung des eigenen Servers: {o.auth_results ?? "keine Angabe in der Mail"}</div>
            </div>
          {/if}
          <div class="acts">
            {#if junkPath(o.summary.account_id) && o.summary.folder !== junkPath(o.summary.account_id)}
              <button class="danger" onclick={() => junk(o.summary)}>In Junk verschieben</button>{/if}
            <button onclick={() => blockSender(o.summary)}>Absender blockieren</button>
            <button onclick={() => trustPhish(o.summary.from.email)}>Absender vertrauen</button>
            <button onclick={() => (phishDetails = !phishDetails)} aria-expanded={phishDetails}>{phishDetails ? "Details ausblenden" : "Details"}</button>
          </div>
        </div>
      {/if}
      {#if !open.phishing?.length && open.spam?.length && !phishTrusted(open.summary.from.email) && !openIsSpam}
        {@const o = open}
        <div class="phish-box spam-box" role="alert">
          <span class="ic"><ShieldAlert size={20} /></span>
          <strong>Diese Nachricht sieht nach Spam aus</strong>
          <ul>{#each o.spam ?? [] as r (r)}<li>{r}</li>{/each}</ul>
          <div class="acts">
            {#if junkPath(o.summary.account_id) && o.summary.folder !== junkPath(o.summary.account_id)}
              <button class="danger" onclick={() => junk(o.summary)}>In Junk verschieben</button>{/if}
            <button onclick={() => blockSender(o.summary)}>Absender blockieren</button>
            <button onclick={() => trustPhish(o.summary.from.email)}>Absender vertrauen</button>
          </div>
        </div>
      {/if}
      {#if open.unsubscribe && !open.phishing?.length && !unsubscribed.includes(unsubKey(open.summary))}
        {@const o = open}{@const u = open.unsubscribe}
        <div class="remote-bar unsub-bar">
          <MailX size={15} /> <span class="remote-text">Diese Mail kommt über einen Verteiler.</span>
          <button onclick={() => unsubscribe(o.summary, u)}>Abbestellen</button>
        </div>
      {/if}
      {#each open.invites ?? [] as ev (ev.uid || ev.start)}
        <div class="invite" class:cancelled={ev.cancelled}>
          <CalendarIcon size={20} />
          <div class="what">
            <strong>{ev.cancelled ? "Abgesagt: " : ""}{ev.title}</strong>
            <span>{describeEvent(ev)}{ev.location ? ` · ${ev.location}` : ""}{ev.recurring ? " · Serie (nur erster Termin)" : ""}</span>
          </div>
          {#if ev.id}
            <button onclick={() => (view = "calendar")}><CalendarCheck size={15} /> Im Kalender</button>
          {:else if !ev.cancelled}
            <button class="take" onclick={() => takeInvite(ev)}>In Kalender übernehmen</button>
          {/if}
        </div>
      {/each}
      {#if open.attachments.length}
        <div class="attachments" aria-label="Anhänge">
          {#each open.attachments as a (a.part)}
            <span class="att">
              <button class="att-open" onclick={() => askAtt(a)} title="Öffnen oder speichern …">
                <Paperclip size={14} /><span class="att-name">{a.name}</span><span class="att-size">{formatSize(a.size)}</span>
              </button>
              <button class="att-save" onclick={() => saveAtt(a.part)} title="Speichern unter …" aria-label="{a.name} speichern"><Download size={14} /></button>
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
      {#if isOutbox(open.summary)}
        <div class="remote-bar">
          <OutboxIcon size={15} /> <span class="remote-text">Diese Nachricht wartet im Postausgang und wird automatisch gesendet, sobald die Verbindung steht.</span>
        </div>
      {:else if open.draft}
        <div class="remote-bar">
          <FilePen size={15} /> <span class="remote-text">Das ist ein Entwurf.</span>
          <button onclick={editDraft}>Weiter bearbeiten</button>
        </div>
      {/if}
      {#if open.blocked_remote}
        <div class="remote-bar">
          <ImageIcon size={15} /> <span class="remote-text">Externe Bilder wurden zum Schutz deiner Privatsphäre nicht geladen.</span>
          <button onclick={loadRemote}>Bilder laden</button>
          <button onclick={() => trustSender(open!.summary.from.email)}>Immer für {open.summary.from.email}</button>
          <button onclick={() => trustSender(domainOf(open!.summary.from.email))}>Immer für {domainOf(open.summary.from.email)}</button>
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
          <button role="menuitem" disabled={!status?.ready} onclick={() => { menuOpen = false; pstDialog = {}; }}>
            <FileUp size={16} /> PST-Datei importieren …</button>
          <button role="menuitem" onclick={() => { menuOpen = false; settingsTab = "general"; }}>
            <SettingsIcon size={16} /> Einstellungen</button>
          <button role="menuitem" onclick={() => { menuOpen = false; settingsTab = "appearance"; }}>
            <Palette size={16} /> Darstellung</button>
          <hr class="menu-sep" />
          <button role="menuitem" title="Briefkarsten ganz beenden, auch im Infobereich (Tray)" onclick={() => { menuOpen = false; void requestQuit(); }}>
            <Power size={16} /> Beenden</button>
        </div>
      {/if}
    </div>
    {#each settings.ribbon as id, i (id)}
      {@const item = RIBBON_ITEMS.find((x) => x.id === id)!}
      {@const prev = RIBBON_ITEMS.find((x) => x.id === settings.ribbon[i - 1])}
      {#if prev && prev.group !== item.group && id !== "new" && prev.id !== "new"}<span class="sep"></span>{/if}
      <button class:primary={id === "new"} class:icononly={!settings.ribbonText.includes(id)}
        disabled={ribbonDisabled(id)} onclick={(e) => ribbonAction(id, e)}
        title={id === "delete" ? "Löschen (Entf)" : id === "archive" ? "Archivieren (Rücktaste)" : id === "print" ? "Drucken / als PDF speichern (Strg+P)" : item.label} aria-label={item.label}>
        {#if id === "new"}<MailPlus size={16} /><span class="lbl">Neue E-Mail</span>
        {:else if id === "reply"}<Reply size={16} /><span class="lbl">Antworten</span>
        {:else if id === "replyAll"}<ReplyAll size={16} /><span class="lbl">Allen antworten</span>
        {:else if id === "forward"}<Forward size={16} /><span class="lbl">Weiterleiten</span>
        {:else if id === "delete"}<Trash2 size={16} /><span class="lbl">Löschen</span>
        {:else if id === "archive"}<Archive size={16} /><span class="lbl">Archivieren</span>
        {:else if id === "flag"}<Flag size={16} /><span class="lbl">{selected?.flagged ? "Markierung entfernen" : "Markieren"}</span>
        {:else if id === "category"}<Tag size={16} /><span class="lbl">Tag</span>
        {:else if id === "snooze"}<AlarmClock size={16} /><span class="lbl">Wiedervorlage</span>
        {:else if id === "print"}<Printer size={16} /><span class="lbl">Drucken / PDF</span>
        {:else if id === "unread"}{#if selected && !selected.seen}<MailOpen size={16} /><span class="lbl">Gelesen</span>{:else}<Mail size={16} /><span class="lbl">Ungelesen</span>{/if}
        {:else}<RefreshCw size={16} class={syncing ? "spin" : ""} /><span class="lbl">Senden/Empfangen</span>{/if}
      </button>
    {/each}
    <button class="customize" onclick={() => (settingsTab = "ribbon")} title="Menüleiste anpassen" aria-label="Menüleiste anpassen"><SettingsIcon size={15} /></button>
    <label class="searchbox" class:filled={!!filter}><Search size={15} />
      <input class="search" type="search" bind:this={searchField} placeholder="Suchen (Strg+K: Befehle)" aria-label="Suchen" bind:value={filter}
        oninput={searchInput} onfocus={openSearchHelp} onblur={() => (searchHelp = null)}
        onkeydown={(e) => { if (e.key === "Enter") { searchHelp = null; search(!e.shiftKey); } else if (e.key === "Escape") { if (results) { filter = ""; endSearch(); } else searchHelp = null; } }}
        title="Eingabe: auf dem Server suchen · Umschalt+Eingabe: in allen Ordnern" />
      {#if searchHelp}
        <div class="searchhelp" role="group" aria-label="Suchoperatoren" style="top: {searchHelp.top}px; right: {searchHelp.right}px">
          {#each OPERATORS as o (o.insert)}
            <button type="button" tabindex="-1" onmousedown={(e) => e.preventDefault()}
              onclick={() => { filter = addOperator(filter, o.insert); searchInput(); searchField?.focus(); }}>
              <code>{o.insert}</code><span>{o.label}</span></button>
          {/each}
          <p>Eingabe: auf dem Server · Umschalt+Eingabe: alle Ordner · <code>-wort</code> schließt aus · Datum als 31.03.2024</p>
        </div>
      {/if}</label>
    <SyncStatus {accounts} info={syncInfo} {loading} {folderName} onretry={sync} />
  </header>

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
      <div class="sidebar" class:rail style:width="{rail ? RAIL : settings.folderWidth}px">
      {#if rail}<button class="rail-toggle" onclick={() => setRail(false)} title="Ordnerleiste ausklappen" aria-label="Ordnerleiste ausklappen"><ChevronsRight size={16} /></button>{/if}
      {#if rail && railUp}<button class="rail-hint up" onclick={() => folderNav?.scrollBy({ top: -160, behavior: "smooth" })} aria-label="Weitere Ordner oben" title="Weitere Ordner oben"><ChevronUp size={14} /></button>{/if}
      <nav class="folders" class:marked={marker !== null && !rail} aria-label="Ordner" bind:this={folderNav} onscroll={railScroll}
        ondragover={acctDragOver} ondrop={acctDrop} ondragleave={(e) => { if (!folderNav?.contains(e.relatedTarget as Node)) acctDropAt = null; }}>
        {#if marker && !rail}<div class="marker" class:ready={markerReady} style:top="{marker.top}px" style:height="{marker.height}px" aria-hidden="true"></div>{/if}
        {#if rail}
          <!-- Schmale Leiste: oben immer der Pfeil zum Ausklappen, darunter „Alle Posteingänge“. -->
          {#if accounts.length > 1}
            <button class="folder" class:active={unified} onclick={selectUnified} title="Alle Posteingänge">
              <span class="icon"><Layers size={16} strokeWidth={1.75} /></span>
              {#if unifiedUnread > 0}<span class="count">{unifiedUnread}</span>{/if}
            </button>
          {/if}
        {:else if accounts.length > 1}
          <button class="folder unified" class:active={unified} onclick={selectUnified} title="Posteingänge aller Konten">
            <span class="icon"><Layers size={16} strokeWidth={1.75} /></span>
            <span class="name">Alle Posteingänge</span>
            {#if unifiedUnread > 0}<span class="count">{unifiedUnread}</span>{/if}
            <!-- Beim Überfahren der Ordnerleiste erscheint rechts der Pfeil zum Einklappen, die Zahl rückt nach links. -->
            <span class="collapse" role="button" tabindex="-1" title="Ordnerleiste einklappen" aria-label="Ordnerleiste einklappen"
              onclick={(e) => { e.stopPropagation(); setRail(true); }} onkeydown={() => {}}><ChevronsLeft size={15} /></span>
          </button>
        {/if}
        {#each accounts as a, ai (a.id)}
          {@const closed = !rail && settings.collapsed.includes(a.id)}
          {#if acctDrag && acctDropAt === ai}<div class="acct-ins" aria-hidden="true"></div>{/if}
          <button class="acct" title={accounts.length > 1 ? `${a.email} (zum Umsortieren ziehen)` : a.email} aria-expanded={!closed} onclick={() => toggleAccount(a.id)}
            style:--acct={accountTint(a.id, ai)} class:colored={accounts.length > 1 || !!accountColor(a.id)} class:dragging={acctDrag === a.id}
            draggable={accounts.length > 1} ondragstart={(e) => acctDragStart(e, a.id)} ondragend={() => { acctDrag = null; acctDropAt = null; }}
            oncontextmenu={(e) => accountMenu(e, a)}>
            {#if closed}<ChevronRight size={14} />{:else}<ChevronDown size={14} />{/if}<span class="acct-name">{a.email}</span>
            {#if accounts.length > 1}<span class="grip" aria-hidden="true"><GripVertical size={14} /></span>
            {:else}<span class="collapse" role="button" tabindex="-1" title="Ordnerleiste einklappen" aria-label="Ordnerleiste einklappen"
              onclick={(e) => { e.stopPropagation(); setRail(true); }} onkeydown={() => {}}><ChevronsLeft size={15} /></span>{/if}</button>
          {@const all = closed ? [] : arrange(folders[a.id] ?? [], rootOf(a.id))}
          {@const isClosed = (p: string) => folderClosed(a.id, p)}
          {@const shown = collapseTree(all.filter((v) => !folderHidden(a.id, v.folder.path, v.folder.delimiter)), isClosed)}
          {@const hidden = collapseTree(all.filter((v) => folderHidden(a.id, v.folder.path, v.folder.delimiter)), isClosed)}
          {@const moreOpen = settings.moreOpen.includes(a.id)}
          {@const sentAt = shown.findIndex((v) => v.depth === 0 && v.folder.role === "sent")}
          {#each moreOpen && !rail ? [...shown, ...hidden] : shown as v (v.folder.path)}
            {@const Icon = v.folder.name === SNOOZE_FOLDER && v.folder.role === "other" ? AlarmClock : icons[v.folder.role]}
            {#if moreOpen && hidden.length && v === hidden[0]}
              <button class="more-toggle" aria-expanded="true" onclick={() => toggleMore(a.id)}><ChevronDown size={14} /> Weniger</button>
            {/if}
            <button class="folder" class:active={current?.account === a.id && current.folder === v.folder.path} class:sub={v.depth > 0}
              style:--acct={accountTint(a.id, ai)}
              class:drop={dropTarget === `${a.id}\u0000${v.folder.path}`}
              oncontextmenu={(e) => folderMenu(e, a.id, v.folder)}
              ondragover={(e) => dragOver(e, a.id, v.folder.path)}
              ondragleave={() => (dropTarget = null)}
              ondrop={(e) => drop(e, v.folder.path)}
              style:padding-left="{17 + v.depth * 16}px" onclick={() => selectFolder(a.id, v.folder.path)} title={decodeUtf7(v.folder.path)}
              aria-expanded={v.parent ? !v.closed : undefined}
              onkeydown={(e) => {
                if (!v.parent || (e.key !== "ArrowLeft" && e.key !== "ArrowRight")) return;
                e.preventDefault();
                toggleFolderOpen(a.id, v.folder.path, e.key === "ArrowRight");
              }}>
              {#if v.parent}
                <!-- Tastatur: Pfeil links/rechts auf dem Ordner klappt ein und aus. -->
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <span class="twisty" style:left="{3 + v.depth * 16}px" role="button" tabindex="-1"
                  aria-label={v.closed ? "Unterordner einblenden" : "Unterordner ausblenden"}
                  onclick={(e) => { e.stopPropagation(); toggleFolderOpen(a.id, v.folder.path); }}
>
                  {#if v.closed}<ChevronRight size={12} />{:else}<ChevronDown size={12} />{/if}
                </span>
              {/if}
              <span class="icon" style:color={folderColor(a.id, v.folder.path) ?? (rail ? accountTint(a.id, ai) : null)}><Icon size={16} strokeWidth={1.75} /></span>
              <span class="name">{v.label}</span>
              {#if folderCountMode(a.id, v.folder.path, v.folder.role) === "total"}
                {#if v.folder.total > 0}<span class="count total" title="Anzahl aller Elemente">[{v.folder.total}]</span>{/if}
              {:else if v.folder.unread + v.childUnread > 0}<span class="count" title={v.childUnread ? "Mit eingeklappten Unterordnern" : undefined}>{v.folder.unread + v.childUnread}</span>{/if}
            </button>
            {#if sentAt >= 0 && v === shown[collapseEnd(shown, sentAt)]}{@render outboxFolder(a.id)}{/if}
          {/each}
          {#if !closed && sentAt < 0}{@render outboxFolder(a.id)}{/if}
          {#if !moreOpen && hidden.length && !rail}
            <button class="more-toggle" aria-expanded="false" onclick={() => toggleMore(a.id)}
              title={hidden.map((v) => v.label).join(", ")}><ChevronRight size={14} /> Mehr ({hidden.length})</button>
          {/if}
        {:else}
          <div class="empty">Noch kein Konto eingerichtet.</div>
        {/each}
        {#if acctDrag && acctDropAt === accounts.length}<div class="acct-ins" aria-hidden="true"></div>{/if}
      </nav>
      {#if rail && railDown}<button class="rail-hint down" onclick={() => folderNav?.scrollBy({ top: 160, behavior: "smooth" })} aria-label="Weitere Ordner unten" title="Weitere Ordner unten"><ChevronDown size={14} /></button>{/if}
      <div class="modules" role="tablist" aria-label="Bereich">
        <button role="tab" aria-selected={view === "mail"} onclick={() => (view = "mail")} title="E-Mail"><Mail size={18} /><span>E-Mail</span></button>
        <button role="tab" aria-selected={view === "calendar"} onclick={() => (view = "calendar")} title="Kalender"><CalendarIcon size={18} /><span>Kalender</span></button>
        <button role="tab" aria-selected={view === "contacts"} onclick={() => (view = "contacts")} title="Kontakte"><ContactsIcon size={18} /><span>Kontakte</span></button>
      </div>
      </div>
      <!-- Schmaler als etwa 110 Pixel gezogen, klappt die Leiste ein; aus der schmalen Leiste breiter gezogen, wieder aus. -->
      <Splitter label="Breite der Ordnerleiste" size={rail ? RAIL : settings.folderWidth} min={rail ? RAIL : 150} max={420}
        collapseAt={rail ? undefined : 110} oncollapse={() => setRail(true)}
        onchange={(v) => { if (!rail) settings.folderWidth = v; else if (v >= 150) { settings.foldersCollapsed = false; settings.folderWidth = v; } }} ondone={save} />

      {#if view === "contacts"}
        <ContactsView onwrite={writeTo} />
      {:else if view === "calendar"}
        <CalendarView />
      {:else if fullView}
        <div class="full">
          <button class="back" onclick={closeFull}><ArrowLeft size={16} /> Zurück zur Liste</button>
          {@render reader()}
        </div>
      {:else}
        <div class="main {settings.readingPane}" class:composemax={composeMax && !!compose}>
          <section class="list" class:fresh={listFresh} aria-label="Nachrichten" onscroll={listScroll} bind:this={listEl}
            style:width={settings.readingPane === "right" ? `${settings.listWidth}px` : null}
            style:height={settings.readingPane === "bottom" ? `${settings.listHeight}px` : null}>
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
            {#if messages.length}
              {@const dl = directionLabels(settings.sortBy)}
              <div class="sortbar">
                <div class="quick" class:icons={settings.quickIcons} role="radiogroup" tabindex="-1" aria-label="Schnellfilter" oncontextmenu={quickMenu}>
                  {#each QUICK_FILTERS as q (q.id)}
                    {@const QIcon = q.id === "unread" ? Mail : q.id === "flagged" ? Flag : Mails}
                    <button role="radio" aria-checked={quick === q.id} class:on={quick === q.id} onclick={() => (quick = q.id)}
                      title={settings.quickIcons ? q.label : null} aria-label={q.label}>
                      {#if settings.quickIcons}<QIcon size={15} />{:else}{q.label}{/if}</button>
                  {/each}
                </div>
                {#if settings.categories.length}
                  <div class="catfilter">
                    <button class="catbtn" class:on={activeCats.length > 0} aria-haspopup="menu" aria-expanded={catMenu}
                      onclick={() => (catMenu = !catMenu)} title="Nach Tags filtern" aria-label="Nach Tags filtern">
                      <Tag size={14} />
                      {#if activeCats.length}
                        {#each settings.categories.filter((c) => activeCats.includes(c.keyword)).slice(0, 3) as c (c.keyword)}<span class="dot" style:background={c.color}></span>{/each}
                      {/if}
                      <ChevronDown size={12} />
                    </button>
                    {#if catMenu}
                      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                      <div class="sortmenu-backdrop" onclick={() => (catMenu = false)}></div>
                      <div class="sortmenu-list catlist" role="menu">
                        <div class="head">Tags</div>
                        {#each settings.categories as c (c.keyword)}
                          <button role="menuitemcheckbox" aria-checked={activeCats.includes(c.keyword)} onclick={() => toggleCat(c.keyword)}>
                            <span class="tick">{#if activeCats.includes(c.keyword)}<Check size={14} />{/if}</span>
                            <span class="dot" style:background={c.color}></span>{c.name}</button>
                        {/each}
                        <button class="clear" disabled={!activeCats.length} onclick={() => { catFilter = []; catMenu = false; }}>
                          <span class="tick"></span>Alle Tags zeigen</button>
                      </div>
                    {/if}
                  </div>
                {/if}
                <div class="sortmenu">
                  <button class="sortbtn" aria-haspopup="menu" aria-expanded={sortMenu} onclick={() => (sortMenu = !sortMenu)}
                    title="Anordnen und sortieren">
                    {SORT_OPTIONS.find((o) => o.id === settings.sortBy)?.label}
                    {#if settings.sortAsc}<ArrowUpNarrowWide size={14} />{:else}<ArrowDownWideNarrow size={14} />{/if}
                    <ChevronDown size={12} />
                  </button>
                  {#if sortMenu}
                    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
                    <div class="sortmenu-backdrop" onclick={() => (sortMenu = false)}></div>
                    <div class="sortmenu-list" role="menu">
                      <div class="head">Anordnen nach</div>
                      {#each SORT_OPTIONS as o (o.id)}
                        <button role="menuitemradio" aria-checked={settings.sortBy === o.id} onclick={() => { setSort(o.id); sortMenu = false; }}>
                          <span class="tick">{#if settings.sortBy === o.id}<Check size={14} />{/if}</span>{o.label}</button>
                      {/each}
                      <div class="head">Sortieren</div>
                      {#each [false, true] as asc (asc)}
                        <button role="menuitemradio" aria-checked={settings.sortAsc === asc} onclick={() => { settings.sortAsc = asc; sortMenu = false; }}>
                          <span class="tick">{#if settings.sortAsc === asc}<Check size={14} />{/if}</span>{dl[asc ? 1 : 0]}</button>
                      {/each}
                      {#if settings.sortBy === "date"}
                        <div class="head">Ansicht</div>
                        <button role="menuitemcheckbox" aria-checked={settings.conversations}
                          title="Mails mit gleichem Betreff zusammenfassen"
                          onclick={() => { settings.conversations = !settings.conversations; save(); sortMenu = false; }}>
                          <span class="tick">{#if settings.conversations}<Check size={14} />{/if}</span>Als Unterhaltungen anzeigen</button>
                      {/if}
                    </div>
                  {/if}
                </div>
              </div>
            {/if}
            {#if messages.length && !shown.length && (quick !== "all" || activeCats.length)}
              <p class="hint emptyfilter">Keine Mails für diesen Filter.
                <button onclick={() => { quick = "all"; catFilter = []; }}>Filter zurücksetzen</button></p>
            {/if}
            {#key listKey}
            {#if flat.length}
            <div class="vrows" bind:this={rowsEl} style:padding-top="{vwin.top}px" style:padding-bottom="{vwin.bottom}px">
            {#each blockList.slice(vwin.first, vwin.last + 1) as blk (blk.i)}
              <div class="vblock" {@attach measureBlock(blk.i)}>
              {#each blk.items as it (it.key)}
                {#if "group" in it}<div class="group">{it.group}</div>{:else}
                {@const m = it.m}
                {@const k = it.key}
                {@const lit = hoverKey === k || focusKey === k}
                {@const rcpt = showsRecipients(m)}
                {@const isChecked = checkedSet.has(keyOf(m))}
                {@const ai = unified && !results ? accounts.findIndex((x) => x.id === m.account_id) : -1}
                {@const ti = threaded?.info.get(keyOf(m))}
                {@const open_ = ti ? expandedThreads.has(ti.thread) : false}
                <div class="rowwrap" class:threadchild={ti?.child} role="presentation"
                  onmouseenter={() => (hoverKey = k)} onmouseleave={() => { if (hoverKey === k) hoverKey = null; }}
                  onfocusin={() => (focusKey = k)} onfocusout={() => { if (focusKey === k) focusKey = null; }}>
                  <button class="row" data-key={keyOf(m)} class:unread={!m.seen || (!!ti && !open_ && ti.unread > 0)} class:selected={multi ? isChecked : keyOf(m) === selectedId}
                    class:picking={checked.length > 0}
                    draggable="true" ondragstart={(e) => dragStart(e, m)} ondragend={() => { dragged = null; draggedMany = []; dropTarget = null; ghost = null; }}
                    oncontextmenu={(e) => mailMenu(e, m)}
                    onclick={(e) => rowClick(e, m)} ondblclick={(e) => !e.ctrlKey && !e.shiftKey && !e.metaKey && selectMessage(m, true)}
                    onkeydown={(e) => e.key === "Enter" && selectMessage(m, true)}>
                    <span class="pickwrap" class:ring={ai >= 0} style:--ring={ai >= 0 ? accountTint(m.account_id, ai) : null}
                      title={ai >= 0 ? accounts[ai].email : undefined}>
                      <Avatar avatar={rcpt ? (m.to_avatar ?? m.avatar) : m.avatar} offline={isJunk(m)} />
                      <span class="rowpick" role="checkbox" aria-checked={isChecked} aria-label="Auswählen" tabindex="-1"
                        onclick={(e) => { e.stopPropagation(); toggleChecked(m); }}
                        onkeydown={(e) => { if (e.key === " ") { e.preventDefault(); e.stopPropagation(); toggleChecked(m); } }}
                        ondblclick={(e) => e.stopPropagation()}>
                        {#if isChecked}<SquareCheck size={20} />{:else if lit || checked.length}<Square size={20} />{/if}
                      </span>
                    </span>
                    <span class="text">
                      <span class="line">
                        <span class="from">{#if !rcpt && suspicious(m)}<span class="phish-tag" title="Möglicher Phishing-Versuch"><ShieldAlert size={13} /></span>{/if}{rcpt ? recipientLine(m) : (m.from.name ?? m.from.email)}</span>
                        <span class="meta">
                          {#if m.importance === "high"}<span class="imp-high" title="Wichtigkeit: hoch" aria-label="Wichtigkeit hoch">!</span>
                          {:else if m.importance === "low"}<span class="imp-low" title="Wichtigkeit: niedrig"><ArrowDown size={13} aria-label="Wichtigkeit niedrig" /></span>{/if}
                          {#if m.has_attachments}<Paperclip size={13} aria-label="Anhang" />{/if}
                          {#if m.flagged}<span class="flag"><Flag size={13} aria-label="Markiert" /></span>{/if}
                          {#if m.keywords?.length}{@const cats = categoriesOf(m.keywords, settings.categories)}
                            {#if cats.length}<span class="catdots" title={cats.map((c) => c.name).join(", ")} aria-label="Tags: {cats.map((c) => c.name).join(', ')}">
                              {#each cats as c (c.keyword)}<span style:background={c.color}></span>{/each}</span>{/if}
                          {/if}
                          {shortDate(m.date)}
                        </span>
                      </span>
                      <span class="subject">
                        {#if ti && ti.count > 1}
                          <span class="threadtoggle" role="button" tabindex="-1" aria-expanded={open_}
                            aria-label={open_ ? "Unterhaltung zuklappen" : `Unterhaltung mit ${ti.count} Mails aufklappen`}
                            onclick={(e) => { e.stopPropagation(); toggleThread(ti.thread); }}
                            onkeydown={(e) => { if (e.key === " ") { e.preventDefault(); e.stopPropagation(); toggleThread(ti.thread); } }}
                            ondblclick={(e) => e.stopPropagation()}>
                            {#if open_}<ChevronDown size={13} />{:else}<ChevronRight size={13} />{/if}{ti.count}</span>
                        {/if}{m.subject || "(kein Betreff)"}</span>
                      {#if results}<span class="where">{accounts.length > 1 ? `${accounts.find((a) => a.id === m.account_id)?.email ?? ""} · ` : ""}{folderName(m.account_id, m.folder)}</span>{/if}
                      <span class="preview">{m.preview}</span>
                      {#if snoozeAt[m.id] && current && m.folder === current.folder}
                        <span class="snoozechip" title="Kommt am {new Date(snoozeAt[m.id]).toLocaleString('de-DE')} zurück">
                          <AlarmClock size={12} /> {snoozeLabel(snoozeAt[m.id])}</span>
                      {/if}
                    </span>
                  </button>
                  {#if lit}
                  <span class="actions">
                    {#if isOutbox(m)}
                    <button onclick={() => sendOutboxNow(m)} disabled={outboxBusy} title="Jetzt senden" aria-label="Jetzt senden"><Send size={15} /></button>
                    <button onclick={() => cancelOutbox(m)} disabled={outboxBusy} title="Senden abbrechen" aria-label="Senden abbrechen"><X size={15} /></button>
                    {:else}
                    {#each hoverMenu.items as id (id)}
                      {@const txt = hoverMenu.text.includes(id)}
                      {#if id === "unread"}<button onclick={() => toggleSeen(m)} title={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}
                        aria-label={m.seen ? "Als ungelesen markieren" : "Als gelesen markieren"}>
                        {#if m.seen}<Mail size={15} />{#if txt}<span>Ungelesen</span>{/if}{:else}<MailOpen size={15} />{#if txt}<span>Gelesen</span>{/if}{/if}</button>
                      {:else if id === "flag"}<button class:on={m.flagged} onclick={() => toggleFlag(m)} title={m.flagged ? "Markierung entfernen" : "Markieren"}
                        aria-label={m.flagged ? "Markierung entfernen" : "Markieren"}><Flag size={15} />{#if txt}<span>Markieren</span>{/if}</button>
                      {:else if id === "category"}{#if isImap(m.account_id)}<button class:on={settings.categories.some((c) => hasCategory(m.keywords, c))} onclick={(e) => categoryMenuFor(e, m)} title="Tag" aria-label="Tag" aria-haspopup="menu"><Tag size={15} />{#if txt}<span>Tag</span>{/if}</button>{/if}
                      {:else if id === "snooze"}{#if isImap(m.account_id) && !isSnoozeFolder(m.account_id, m.folder)}<button onclick={(e) => snoozeMenuFor(e, m)} title="Wiedervorlage" aria-label="Wiedervorlage"><AlarmClock size={15} />{#if txt}<span>Wiedervorlage</span>{/if}</button>{/if}
                      {:else if id === "archive"}{#if m.folder !== archivePath(m.account_id)}<button onclick={() => archive(m)} title="Archivieren (Rücktaste)" aria-label="Archivieren"><Archive size={15} />{#if txt}<span>Archivieren</span>{/if}</button>{/if}
                      {:else if id === "delete"}<button onclick={() => remove(m)} title="Löschen (Entf)" aria-label="Löschen"><Trash2 size={15} />{#if txt}<span>Löschen</span>{/if}</button>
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
            {:else}
              <div class="empty">{results ? "Keine Treffer." : current?.folder === api.OUTBOX ? "Der Postausgang ist leer. Hier warten Mails, die ohne Verbindung noch nicht gesendet werden konnten." : current || unified ? "Keine Elemente in diesem Ordner." : ""}</div>
            {/if}
            {/key}
            {#if canLoadMore && messages.length}
              <button class="more" onclick={loadMore} disabled={loadingMore}>
                {loadingMore ? "Wird geladen …" : `Ältere Nachrichten vom Server laden (${(currentFolderInfo?.total ?? 0) - messages.length} außerhalb des Offline-Zeitraums)`}
              </button>
            {/if}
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

{#if editAccount}
  <AccountDialog vault={status?.secrets === "vault"} edit={editAccount} onclose={() => (editAccount = null)}
    onadded={async (a) => { editAccount = null; notice = `Konto ${a.email} gespeichert.`; await reloadAll(); }} />
{/if}

{#if settingsTab}
  <SettingsDialog tab={settingsTab} {accounts} {folders} onclose={() => (settingsTab = null)}
    onremoved={async () => { current = null; open = null; messages = []; await reloadAll(); }}
    onedit={(a) => { settingsTab = null; editAccount = a; }} onchanged={reloadAll}
    onadd={() => { settingsTab = null; showDialog = true; }} />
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
  <PromptDialog title={prompt.title} text={prompt.text} value={prompt.value} action={prompt.action} danger={prompt.danger}
    alt={prompt.alt} note={prompt.note} onsubmit={prompt.onsubmit} onclose={() => (prompt = null)} />
{/if}


{#if pstDialog}
  <PstImportDialog {accounts} account={pstDialog.account} onstart={startPstImport} onclose={() => (pstDialog = null)} />
{/if}

{#if palette}
  <CommandPalette commands={paletteCommands()} onclose={() => (palette = false)} />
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

{#if toast}
  <div class="toast" role="status" transition:fly={{ y: 10, duration: calm() ? 0 : 220 }}>
    <span>{toast.text}</span>
    {#if toast.undo.length}<button onclick={undoLast} title="Strg+Z">Rückgängig</button>{/if}
    {#if toast.action}{@const a = toast.action}<button onclick={a.run}>{a.label}</button>{/if}
    <button class="x" onclick={() => (toast = null)} aria-label="Schließen"><X size={14} /></button>
  </div>
{/if}
