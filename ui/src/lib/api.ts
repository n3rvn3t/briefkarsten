import type { UpdateInfo, Account, Address, CalEvent, Draft, Folder, Message, MessageSummary, NewAccount, OutgoingAttachment, Status, UnsubscribeResult } from "./types";

// Im Tauri-Fenster gehen Aufrufe ans Rust-Backend. Im normalen Browser
// (`npm run dev` ohne Tauri) liefert ein kleiner Mock Daten für UI-Arbeit.
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (inTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(cmd, args);
  }
  const { mock } = await import("./mock");
  return mock(cmd, args) as T;
}

// Im Browser-Mock lassen sich Ereignisse zum Ausprobieren auslösen: `window.bkEmit("mail://progress", {...})`.
const mockListeners = new Map<string, Set<(payload: unknown) => void>>();
if (!inTauri && typeof window !== "undefined") {
  (window as unknown as { bkEmit: (e: string, p: unknown) => void }).bkEmit = (e, p) => mockListeners.get(e)?.forEach((h) => h(p));
}

export async function on<T>(event: string, handler: (payload: T) => void): Promise<() => void> {
  if (!inTauri) {
    const set = mockListeners.get(event) ?? new Set();
    const h = handler as (payload: unknown) => void;
    set.add(h);
    mockListeners.set(event, set);
    return () => set.delete(h);
  }
  const { listen } = await import("@tauri-apps/api/event");
  return listen<T>(event, (e) => handler(e.payload));
}

export const appStatus = () => call<Status>("app_status");
/** Website-Symbol einer Domain als data:-URL (aus dem lokalen Speicher, sonst einmal geladen); je Sitzung nur ein Aufruf pro Domain. */
const favicons = new Map<string, Promise<string | null>>();
const faviconsKnown = new Map<string, string | null>();
export function favicon(domain: string): Promise<string | null> {
  let p = favicons.get(domain);
  if (!p) {
    // Welche Adressen abgefragt werden, entscheidet das Backend (nur die Hauptdomain).
    p = call<string | null>("favicon", { domain }).catch(() => null);
    p.then((url) => faviconsKnown.set(domain, url));
    favicons.set(domain, p);
  }
  return p;
}
/** Schon bekanntes Symbol sofort (ohne Flackern beim Neuzeichnen der Liste); `undefined` = noch nicht geladen. */
export const faviconKnown = (domain: string) => faviconsKnown.get(domain);
/** Neueste Version auf GitHub, `null` = aktuell. */
export const checkUpdate = () => call<UpdateInfo | null>("check_update");
/** Update laden, Signatur prüfen, installieren und neu starten. */
export const downloadUpdate = () => call<string>("download_update");
export const applyUpdate = () => call<void>("apply_update");
/** Installierte Systemschriften (Familiennamen), einmal pro Sitzung geladen. */
let fontsOnce: Promise<string[]> | null = null;
export const systemFonts = () => (fontsOnce ??= call<string[]>("system_fonts").catch(() => { fontsOnce = null; return []; }));
export const setupSecrets = (mode: "keyring" | "vault", password: string | null) =>
  call<void>("setup_secrets", { mode, password });
export const unlockVault = (password: string) => call<void>("unlock_vault", { password });
export const listAccounts = () => call<Account[]>("list_accounts");
export const suggestServers = (email: string) => call<NewAccount>("suggest_servers", { email });
export const addAccount = (input: NewAccount) => call<Account>("add_account", { input });
export const updateAccount = (accountId: string, input: NewAccount) => call<Account>("update_account", { accountId, input });
export const reorderAccounts = (ids: string[]) => call<void>("reorder_accounts", { ids });
export const removeAccount = (accountId: string) => call<void>("remove_account", { accountId });
export const testNotification = () => call<void>("test_notification");
/** Im Hintergrund weiterlaufen (Symbol im Infobereich, Schließen versteckt nur). */
export const setBackground = (enabled: boolean) => call<void>("set_background", { enabled });
/** Hardwarebeschleunigung der WebView; `null`, wo es die Einstellung nicht gibt (nur Linux). */
export const hardwareAcceleration = () => call<boolean | null>("hardware_acceleration");
/** Läuft dieser Start mit Hardwarebeschleunigung? Ohne sie gibt es keine Animationen. */
export const gpuActive = () => call<boolean>("gpu_active");
export const setHardwareAcceleration = (enabled: boolean) => call<void>("set_hardware_acceleration", { enabled });
/** Eigene Fensterleiste (true) oder die des Betriebssystems; gilt sofort für alle Fenster. */
export const setOwnTitlebar = (own: boolean) => call<void>("set_own_titlebar", { own });
/** Ungelesene Mails in den Posteingängen: Hinweis an Taskleisten- und Tray-Symbol. */
export const setUnread = (count: number) => call<void>("set_unread", { count });
export const syncNow = () => call<void>("sync_now");
/** Angezeigten Ordner melden (eigene IDLE-Verbindung); null = keiner. */
export const watchFolder = (accountId: string | null, folder: string | null) => call<void>("watch_folder", { accountId, folder });
export const syncFolder = (accountId: string, folder: string) => call<void>("sync_folder", { accountId, folder });
export const listFolders = (accountId: string) => call<Folder[]>("list_folders", { accountId });
export const listMessages = (accountId: string, folder: string, offset = 0, limit = 200) =>
  call<MessageSummary[]>("list_messages", { accountId, folder, offset, limit });
/** Ältere Nachrichten als die lokal gespeicherten vom Server holen (max. 100). */
export const loadOlder = (accountId: string, folder: string) =>
  call<MessageSummary[]>("load_older", { accountId, folder });
/** Offline-Zeitraum in Monaten, 0 = alles. */
/** Beendet die App ganz, auch wenn sie im Infobereich (Tray) weiterlaufen würde. */
export const quitApp = () => call<void>("quit_app");
/** Hat „Beenden“ im Infobereich die Oberfläche geöffnet? Dann gleich nachfragen. */
export const takeQuitRequest = () => call<boolean>("take_quit_request");
/** Anzeigename des Kontos, den Empfänger sehen (leer: die Mailadresse). */
export const setDisplayName = (accountId: string, name: string) => call<Account>("set_display_name", { accountId, name });
/** Weitere Absenderadressen eines Kontos. */
export const setAliases = (accountId: string, aliases: Address[]) => call<Account>("set_aliases", { accountId, aliases });
/** Papierkorb und Junk nach so vielen Tagen automatisch leeren (0 = nie). */
export const setAutoEmpty = (accountId: string, trashDays: number, junkDays: number) => call<Account>("set_auto_empty", { accountId, trashDays, junkDays });
export const setOfflineMonths = (accountId: string, months: number) =>
  call<void>("set_offline_months", { accountId, months });
/** Mit Konto und Ordner: Volltextsuche auf dem Server. Ohne: lokal in allen Ordnern aller Konten. */
export const searchMessages = (query: string, accountId?: string, folder?: string) =>
  call<MessageSummary[]>("search_messages", { query, accountId, folder });
/** Lokale Suche in einem Ordner, auch im ganzen Text der gespeicherten Mails. */
export const searchFolder = (query: string, accountId: string, folder: string) =>
  call<MessageSummary[]>("search_messages", { query, accountId, folder, local: true });
/** Originalmail als HTML für das Zitat; null ohne HTML-Teil. */
export const quoteSource = (accountId: string, folder: string, id: string, allowRemote: boolean) =>
  call<string | null>("quote_source", { accountId, folder, id, allowRemote });
/** Sprachen mit Wörterbuch auf diesem Gerät („de“, „en“). */
export const spellLanguages = () => call<string[]>("spell_languages");
/** Unbekannte Wörter aus der Liste. */
export const spellCheck = (words: string[]) => call<string[]>("spell_check", { words });
export const spellSuggest = (word: string) => call<string[]>("spell_suggest", { word });
export const getMessage = (accountId: string, folder: string, id: string, allowRemote = false) =>
  call<Message>("get_message", { accountId, folder, id, allowRemote });
/** Anhang speichern; ein Dialog fragt, wohin. null: abgebrochen. */
export const saveAttachment = (accountId: string, folder: string, id: string, part: number) =>
  call<{ path: string; risky: boolean } | null>("save_attachment", { accountId, folder, id, part });
export const openAttachment = (accountId: string, folder: string, id: string, part: number) =>
  call<void>("open_attachment", { accountId, folder, id, part });
export const revealFile = (path: string) => call<void>("reveal_file", { path });
export const openLink = (url: string) => call<void>("open_link", { url });
/** Online-Prüfung über Google Safe Browsing (siehe safebrowsing.ts). */
export const checkLinkOnline = (url: string) =>
  call<import("./safebrowsing").OnlineVerdict>("check_link_online", { url });
/** API-Schlüssel für Safe Browsing ausprobieren. */
export const testSafeBrowsingKey = (key: string) => call<void>("test_safe_browsing_key", { key });
export const safeBrowsingKeySet = () => call<boolean>("safe_browsing_key_set");
export const clearSafeBrowsingKey = () => call<void>("clear_safe_browsing_key");
export const markFolderSeen = (accountId: string, folder: string) =>
  call<void>("mark_folder_seen", { accountId, folder });
export const emptyFolder = (accountId: string, folder: string) =>
  call<void>("empty_folder", { accountId, folder });
export const setSeen = (accountId: string, folder: string, id: string, seen: boolean) =>
  call<void>("set_seen", { accountId, folder, id, seen });
/** Tag (IMAP-Schlüsselwort) setzen oder entfernen. `true`: nur lokal gespeichert (Server kann keine Tags). */
export const setKeyword = (accountId: string, folder: string, id: string, keyword: string, on: boolean) =>
  call<boolean>("set_keyword", { accountId, folder, id, keyword, on });
export const setFlagged = (accountId: string, folder: string, id: string, flagged: boolean) =>
  call<void>("set_flagged", { accountId, folder, id, flagged });
/** Angaben, um ein Verschieben rückgängig zu machen. */
export interface UndoMove { account_id: string; folder: string; target: string; message_id: string }
/** Ergebnis von Verschieben, Archivieren, Junk und Löschen; `target` ist null beim endgültigen Löschen. */
export interface Moved { target: string | null; undo: UndoMove | null }

export const deleteMessage = (accountId: string, folder: string, id: string) =>
  call<Moved>("delete_message", { accountId, folder, id });
export const moveMessage = (accountId: string, folder: string, id: string, target: string) =>
  call<Moved>("move_message", { accountId, folder, id, target });
export const undoMove = (undo: UndoMove) => call<void>("undo_move", { undo });
export const copyMessage = (accountId: string, folder: string, id: string, target: string) =>
  call<void>("copy_message", { accountId, folder, id, target });
export const archiveMessage = (accountId: string, folder: string, id: string) =>
  call<Moved>("archive_message", { accountId, folder, id });
/** Blockierte Absender (Adressen oder „@domain“), für alle Konten. */
export const blockedSenders = () => call<string[]>("blocked_senders");
export const setBlockedSenders = (list: string[]) => call<string[]>("set_blocked_senders", { list });
/** Absender blockieren; gibt zurück, wie viele vorhandene Mails in Junk gewandert sind. */
export const blockSender = (entry: string) => call<number>("block_sender", { entry });
export const junkMessage = (accountId: string, folder: string, id: string) =>
  call<Moved>("junk_message", { accountId, folder, id });
export const createFolder = (accountId: string, parent: string | null, name: string) =>
  call<string>("create_folder", { accountId, parent, name });
export const renameFolder = (accountId: string, path: string, parent: string | null, name: string) =>
  call<string>("rename_folder", { accountId, path, parent, name });
export const deleteFolder = (accountId: string, path: string) => call<void>("delete_folder", { accountId, path });
/** Legt die Mail in den Postausgang; `sendAt` (Unix-Sekunden) verzögert das Senden. Gibt die Nummer im Postausgang zurück. */
export const sendMessage = (accountId: string, draft: Draft, draftId: string | null = null, replaceId: string | null = null, sendAt: number | null = null) =>
  call<number>("send_message", { accountId, draft, draftId, replaceId, sendAt });
/** „Rückgängig“ nach dem Senden: Mail bleibt im Postausgang und geht nicht raus. */
export const unsubscribe = (accountId: string, folder: string, id: string) =>
  call<UnsubscribeResult>("unsubscribe", { accountId, folder, id });
export const undoSend = (accountId: string, id: number) => call<void>("undo_send", { accountId, id });
export const saveDraft = (accountId: string, draft: Draft, draftId: string, replaceId: string | null) =>
  call<void>("save_draft", { accountId, draft, draftId, replaceId });
export const discardDraft = (accountId: string, draftId: string, replaceId: string | null) =>
  call<void>("discard_draft", { accountId, draftId, replaceId });
export const oauthProviders = () => call<("google" | "microsoft")[]>("oauth_providers");
export const addOauthAccount = (provider: "google" | "microsoft", loginHint: string | null) =>
  call<Account>("add_oauth_account", { provider, loginHint });
export const cancelOauth = () => call<void>("cancel_oauth");
export const listEvents = (from: number, to: number) => call<CalEvent[]>("list_events", { from, to });
export const saveEvent = (event: CalEvent) => call<number>("save_event", { event });
export const deleteEvent = (id: number) => call<void>("delete_event", { id });
export interface Contact { id: number; name: string; email: string; phone: string; note: string }
export interface FrequentAddress { name: string | null; email: string; count: number; last?: number }
export const listContacts = () => call<Contact[]>("list_contacts");
export const saveContact = (contact: Contact) => call<number>("save_contact", { contact });
export const deleteContact = (id: number) => call<void>("delete_contact", { id });
export const frequentAddresses = (limit = 50) => call<FrequentAddress[]>("frequent_addresses", { limit });
export interface CacheInfo { file_bytes: number; messages: number; bodies: number; body_bytes: number; free_bytes: number }
export const cacheInfo = (accountId: string) => call<CacheInfo>("cache_info", { accountId });
export const clearCache = (accountId: string) => call<CacheInfo>("clear_cache", { accountId });
export const compactCache = (accountId: string) => call<CacheInfo>("compact_cache", { accountId });
export const sentAddresses = (accountId: string, limit = 500) => call<FrequentAddress[]>("sent_addresses", { accountId, limit });
export type MicrosoftApp = { client_id: string; tenant: string };
export const getMicrosoftApp = () => call<MicrosoftApp>("get_microsoft_app");
export const setMicrosoftApp = (app: MicrosoftApp) => call<void>("set_microsoft_app", { app });
/** Benachrichtigungen ein/aus; `logos`: Absenderbild als Logo (sonst Initialen). */
export const setNotifications = (enabled: boolean, logos: boolean) => call<void>("set_notifications", { enabled, logos });
export type DataLocation = { path: string; custom: boolean; movable: boolean; error: string | null };
export const dataLocation = () => call<DataLocation>("data_location");
/** Ergebnis der Übernahme aus einem anderen Briefkarsten (siehe takeover.ts). */
export interface TakeOverReport {
  path: string;
  /** Erst das Master-Passwort des alten Tresors angeben. */
  locked: boolean;
  /** Quelle ist die Testausgabe „Briefkarsten Neu“. */
  test: boolean;
  accounts: Account[];
  signed_out: string[];
  contacts: number;
  events: number;
  outbox: number;
  ids: Record<string, string>;
  settings: string | null;
}
/** Testausgabe suchen oder `dir` nehmen und übernehmen; `null`, wenn es nichts zu tun gibt. */
export const takeOver = (again: boolean, dir: string | null, password: string | null) =>
  call<TakeOverReport | null>("take_over", { again, dir, password });
export const takeOverDone = () => call<void>("take_over_done");
export const chooseOldDir = () => call<string | null>("choose_old_dir");
export const chooseDataDir = () => call<string | null>("choose_data_dir");
/** Merkt den Umzug vor und startet die App neu (`null`: zurück zum Standard). */
export const setDataDir = (path: string | null) => call<void>("set_data_dir", { path });
export type PstFolder = { name: string; depth: number; count: number };
export type PstChosen = { name: string; size: number; folders: PstFolder[] };
export type PstImported = { folder: string; imported: number; failed: number; error: string | null };
/** Dateiauswahl; `null`, wenn abgebrochen. Den Pfad behält die Rust-Seite. */
export const choosePstFile = () => call<PstChosen | null>("choose_pst_file");
export const importPst = (accountId: string) => call<PstImported>("import_pst", { accountId });
export type OutboxEntry = { account_id: string; id: number; created: number; subject: string; recipients: string[]; attempts: number; last_error: string;
  /** Frühester Sendezeitpunkt (Unix-Sekunden), 0 = sofort. */
  send_at: number };
export const listOutbox = () => call<OutboxEntry[]>("list_outbox");
export const removeOutbox = (accountId: string, id: number) => call<void>("remove_outbox", { accountId, id });
/** Sendet alles im Postausgang, soweit möglich; Anzahl gesendeter Mails. */
export const sendOutbox = () => call<number>("send_outbox");
/** Mail-Editor in einem eigenen Fenster öffnen. */
export const openComposeWindow = (init: unknown, title: string) => call<void>("open_compose_window", { init, title });
/** Startinhalt im losgelösten Editor-Fenster abholen. */
export const takeComposeInit = <T>() => call<T | null>("take_compose_init");
/** Anhang aus dem Editor speichern (Dialog fragt, wohin; null = abgebrochen) oder öffnen. */
export const saveFile = (name: string, data: string) => call<{ path: string; risky: boolean } | null>("save_file", { name, data });
export const openFile = (name: string, data: string) => call<void>("open_file", { name, data });
/** Wiedervorlage-Zeitpunkte der Mails im Ordner „Wiedervorlage“: [Nachrichten-ID, Unix-Sekunden]. */
export const snoozeLabels = (accountId: string, folder: string) => call<[string, number][]>("snooze_labels", { accountId, folder });
/** Ordnername, unter dem der lokale Postausgang wie ein Mailordner erscheint. */
export const OUTBOX = "\u0001outbox";
export const getOutboxMessage = (accountId: string, id: number) => call<Message>("get_outbox_message", { accountId, id });
export const sendOutboxItem = (accountId: string, id: number) => call<string | null>("send_outbox_item", { accountId, id });
/** Sendezeitpunkt (Unix-Sekunden) einer wartenden Mail ändern. */
export const scheduleOutbox = (accountId: string, id: number, sendAt: number) => call<void>("schedule_outbox", { accountId, id, sendAt });
export const holdOutbox = (accountId: string, id: number, hold: boolean) => call<void>("hold_outbox", { accountId, id, hold });
/** Echte Anhänge einer Mail (Entwurf, Postausgang) zum Weiterbearbeiten im Editor. */
/** Quelltext einer Mail (Kopfzeilen und Rohdaten). */
export const messageSource = (accountId: string, folder: string, id: string) =>
  call<string>("message_source", { accountId, folder, id });
export const attachmentFiles = (accountId: string, folder: string, id: string) =>
  call<OutgoingAttachment[]>("attachment_files", { accountId, folder, id });
export type Rule = {
  id: string; name: string; enabled: boolean;
  from: string; to: string; subject: string; has_attachment: boolean;
  move_to: string; mark_read: boolean; flag: boolean; stop: boolean;
  /** Tag (IMAP-Schlüsselwort), leer = keiner. */
  category: string;
};
export const getRules = (accountId: string) => call<Rule[]>("get_rules", { accountId });
export const setRules = (accountId: string, rules: Rule[]) => call<void>("set_rules", { accountId, rules });
/** Wendet die Regeln auf den ganzen Posteingang an; Anzahl betroffener Mails. */
export const runRules = (accountId: string) => call<number>("run_rules", { accountId });
/** Wiedervorlage bis `until` (Unix-Sekunden); Ergebnis ist der Ordner „Wiedervorlage“. */
/** `unlessReply`: Kommt vorher eine Antwort, endet die Wiedervorlage still; sonst Erinnerung im Posteingang. */
export const snoozeMessage = (accountId: string, folder: string, id: string, until: number, unlessReply = false) =>
  call<string>("snooze_message", { accountId, folder, id, until, unlessReply });
