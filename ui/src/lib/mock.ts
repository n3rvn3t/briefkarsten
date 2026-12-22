import type { Account, Folder, Message, MessageSummary, NewAccount } from "./types";

const ago = (m: number) => new Date(Date.now() - m * 60_000).toISOString();
const ini = (text: string, color: string) => ({ text, color });

const folders: Folder[] = [
  ["INBOX", "Posteingang", "inbox", 3, 6],
  ["INBOX/Projekte", "Projekte", "other", 2, 14],
  ["INBOX/Projekte/Briefkarsten", "Briefkarsten", "other", 1, 5],
  ["INBOX/Rechnungen", "Rechnungen", "other", 0, 8],
  ["Drafts", "Entwürfe", "drafts", 0, 1],
  ["Sent", "Gesendete Elemente", "sent", 0, 12],
  ["Archive", "Archiv", "archive", 0, 240],
  ["Junk", "Junk-E-Mail", "junk", 0, 4],
  ["Trash", "Gelöschte Elemente", "trash", 0, 9],
  ["Wiedervorlage", "Wiedervorlage", "other", 0, 2],
].map(([path, name, role, unread, total]) => ({ account_id: "demo", path, name, role, unread, total, delimiter: "/" }) as Folder);

const work: Account = {
  id: "work", display_name: "Arbeit", email: "tobi@firma.test",
  incoming: { protocol: "imap", host: "imap.firma.test", port: 993, security: "tls" },
  outgoing: { host: "smtp.firma.test", port: 587, security: "start_tls" },
  auth: { kind: "password", username: "tobi@firma.test" },
};
// Beispiel-HTML mit sicheren, unklaren und auffälligen Links (für die Linkprüfung).
const mockLinkHtml = `<html><body style="font-family:sans-serif;padding:16px">
<p>Ihre Sendung kommt heute. <a href="https://www.dhl.de/de/privatkunden.html">Sendung verfolgen</a></p>
<p>Kurzlink: <a href="https://bit.ly/3xYz">bit.ly/3xYz</a></p>
<p>Zahlung bestätigen: <a href="https://dhl-zustellung.secure-login.xyz/pay">https://www.dhl.de/zahlung</a></p>
</body></html>`;

const account: Account = {
  id: "demo", display_name: "Demo", email: "demo@briefkarsten.test",
  incoming: { protocol: "imap", host: "imap.briefkarsten.test", port: 993, security: "tls" },
  outgoing: { host: "smtp.briefkarsten.test", port: 587, security: "start_tls" },
  auth: { kind: "password", username: "demo@briefkarsten.test" },
};

const base = { account_id: "demo", folder: "INBOX", flagged: false, has_attachments: false };
const messages: MessageSummary[] = [
  { ...base, id: "1", from: { name: "GitHub", email: "noreply@github.com" }, subject: "[briefkarsten] Neuer Pull Request #12",
    preview: "Ein neuer Pull Request wurde geöffnet: IMAP IDLE-Unterstützung.", date: ago(12), seen: false,
    avatar: { kind: "favicon", domain: "github.com", fallback: ini("G", "#0f6cbd") } },
  { ...base, id: "2", from: { name: "Anna Müller", email: "anna.mueller@gmail.com" }, subject: "Treffen am Donnerstag", importance: "high",
    preview: "Hallo Tobi,", date: ago(95), seen: false, avatar: { kind: "initials", ...ini("AM", "#c239b3") } },
  { ...base, id: "3", from: { name: "DHL Paket", email: "versand@dhl-paket-zustellung.info" }, subject: "Ihr Paket kommt heute", flagged: true, keywords: ["$label3"], suspicious: true,
    preview: "Ihre Sendung wird heute zwischen 10 und 14 Uhr zugestellt.", date: ago(240), seen: false,
    avatar: { kind: "favicon", domain: "dhl-paket-zustellung.info", fallback: ini("DP", "#ca5010") } },
  { ...base, id: "5", from: { name: "Rechnungsstelle", email: "rechnung@hetzner.com" }, subject: "Ihre Rechnung November 2026",
    preview: "Im Anhang finden Sie Ihre Rechnung als PDF.", date: ago(3000), seen: true, has_attachments: true,
    avatar: { kind: "favicon", domain: "hetzner.com", fallback: ini("R", "#a4262c") } },
  { ...base, id: "7", from: { name: "Anna Müller", email: "anna.mueller@gmail.com" }, subject: "AW: Treffen am Donnerstag",
    preview: "Passt, dann um 10 im Café am Markt.", date: ago(1500), seen: true, avatar: { kind: "initials", ...ini("AM", "#c239b3") } },
  { ...base, id: "8", from: { name: "Max Mustermann", email: "max.mustermann@web.de" }, subject: "Re: Treffen am Donnerstag", importance: "low",
    preview: "Ich komme auch mit.", date: ago(2000), seen: true, avatar: { kind: "initials", ...ini("MM", "#498205") } },
  { ...base, id: "6", from: { name: null, email: "max.mustermann@web.de" }, subject: "Fotos vom Wochenende",
    preview: "Hier die Fotos, wie versprochen!", date: ago(8640), seen: true, has_attachments: true,
    avatar: { kind: "initials", ...ini("MM", "#498205") } },
];

const at = (days: number, h: number, m = 0) => {
  const d = new Date();
  d.setDate(d.getDate() + days);
  d.setHours(h, m, 0, 0);
  return Math.floor(d.getTime() / 1000);
};
const utcDay = (days: number) => {
  const d = new Date();
  return Date.UTC(d.getFullYear(), d.getMonth(), d.getDate() + days) / 1000;
};
const mockEvents = [
  { id: 1, uid: "", title: "Zahnarzt", start: at(1, 8, 30), end: at(1, 9, 15), all_day: false, location: "Praxis Dr. Weber", description: "", organizer: "" },
  { id: 2, uid: "", title: "Team-Retro", start: at(3, 14), end: at(3, 15), all_day: false, location: "", description: "", organizer: "" },
  { id: 3, uid: "", title: "Urlaub", start: utcDay(8), end: utcDay(11), all_day: true, location: "", description: "", organizer: "" },
  { id: 4, uid: "", title: "Geburtstag Oma", start: utcDay(-4), end: utcDay(-3), all_day: true, location: "", description: "", organizer: "" },
];
/** Einladung in der Demo-Mail von Anna. */
export const mockInvite = { id: 0, uid: "treffen-donnerstag@demo", title: "Treffen am Donnerstag", start: at(2, 10), end: at(2, 11, 30), all_day: false, location: "Café am Markt", description: "Kurz über das Projekt sprechen.", organizer: "Anna Müller <anna.mueller@example.net>", recurring: false, cancelled: false };

const mockContacts = [
  { id: 1, name: "Anna Müller", email: "anna.mueller@example.net", phone: "0170 1234567", note: "Projekt Sommerfest" },
  { id: 2, name: "Bernd Becker", email: "bernd@example.org", phone: "", note: "" },
];

let mockOrder: string[] = [];
let mockBlocked: string[] = [];
let mockSbKey = false;

const svgIcon = (body: string) => `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">${body}</svg>`)}`;
const MOCK_ICONS: Record<string, string> = {
  // Freigestellt (ohne eigenen Grund): steht auf dem weißen Kreis.
  "github.com": svgIcon(`<circle cx="32" cy="32" r="26" fill="#24292f"/><circle cx="32" cy="30" r="11" fill="#fff"/>`),
  // Mit eigenem Grund: füllt den Kreis.
  "dhl-paket-zustellung.info": svgIcon(`<rect width="64" height="64" fill="#f7c600"/><rect x="8" y="26" width="48" height="12" rx="3" fill="#d40511"/>`),
  "hetzner.com": svgIcon(`<rect width="64" height="64" fill="#d50c2d"/><path d="M20 16h7v13h10V16h7v32h-7V35H27v13h-7z" fill="#fff"/>`),
};

export function mock(cmd: string, args: Record<string, unknown> = {}): unknown {
  if (!mockOrder.length) mockOrder = [account.id, work.id];
  switch (cmd) {
    case "blocked_senders":
      return mockBlocked;
    case "set_blocked_senders":
      mockBlocked = [...new Set((args.list as string[]).map((x) => x.trim().toLowerCase()))].sort();
      return mockBlocked;
    case "block_sender":
      mockBlocked = [...new Set([...mockBlocked, String(args.entry).toLowerCase()])].sort();
      return 1;
    case "favicon":
      // Ohne Netz: erfundene Beispielsymbole, damit Avatare und Leuchten im Browser-Modus sichtbar sind.
      return args?.domain ? (MOCK_ICONS[args.domain as string] ?? null) : null;
    case "system_fonts":
      return ["Arial", "Bahnschrift", "Calibri", "Cambria", "Candara", "Comic Sans MS", "Consolas", "Constantia", "Corbel",
        "Courier New", "Georgia", "Segoe UI", "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana"];
    case "app_status":
      return { ready: true, error: null, portable: false, secrets: "keyring", pending: null };
    case "data_location":
      return { path: "D:\\Briefkarsten\\data", custom: false, movable: true, error: null };
    case "take_over": {
      // ?uebernahme zeigt das Ergebnis, ?uebernahme=tresor fragt vorher nach dem Master-Passwort.
      const wanted = new URLSearchParams(location.search).get("uebernahme");
      if (wanted === null && !args.again) return null;
      const report = { path: "D:\\Briefkarsten\\data", locked: false, test: true, accounts: [account], signed_out: [], contacts: 12, events: 3, outbox: 0, ids: { alt: account.id }, settings: "{}" };
      if (wanted !== "tresor" || args.password) return report;
      return { ...report, locked: true, accounts: [] };
    }
    case "take_over_done":
      return null;
    case "choose_old_dir":
      return "D:\\Briefkarsten";
    case "choose_data_dir":
      return "E:\\Mails\\Briefkarsten";
    case "set_data_dir":
      return null;
    case "get_rules":
      return args.accountId === "demo" ? [
        { id: "r1", name: "Rechnungen", enabled: true, from: "", to: "", subject: "Rechnung", has_attachment: true, move_to: "INBOX/Rechnungen", mark_read: false, flag: true, stop: false },
        { id: "r2", name: "GitHub", enabled: true, from: "github.com", to: "", subject: "", has_attachment: false, move_to: "INBOX/Projekte", mark_read: true, flag: false, stop: true },
      ] : [];
    case "set_rules":
      return null;
    case "run_rules":
      return 3;
    case "snooze_message":
      return "Wiedervorlage";
    case "list_outbox":
      return [
        { account_id: "demo", id: 1, created: Math.floor(Date.now() / 1000) - 600, subject: "Angebot für Projekt Nord", recipients: ["anna.mueller@gmail.com"], attempts: 0, last_error: "", send_at: 0 },
        { account_id: "demo", id: 4, created: Math.floor(Date.now() / 1000) - 60, subject: "Wochenbericht", recipients: ["team@example.org"], attempts: 0, last_error: "", send_at: Math.floor(Date.now() / 1000) + 86400 },
        { account_id: "demo", id: 2, created: Math.floor(Date.now() / 1000) - 300, subject: "AW: Treffen am Donnerstag", recipients: ["max.mustermann@web.de", "anna.mueller@gmail.com"], attempts: 1, last_error: "550 Empfänger unbekannt", send_at: 0 },
      ];
    case "remove_outbox":
      return null;
    case "send_outbox":
      return 0;
    case "send_outbox_item":
      throw "Noch keine Verbindung zum Postausgangsserver. Die Nachricht wartet weiter.";
    case "hold_outbox":
    case "schedule_outbox":
      return null;
    case "open_compose_window":
      sessionStorage.setItem("bk.compose", JSON.stringify(args.init));
      window.open("/?compose=1", "_blank", "width=900,height=720");
      return null;
    case "take_compose_init": {
      const v = sessionStorage.getItem("bk.compose") ?? localStorage.getItem("bk.compose.mock");
      return v ? JSON.parse(v) : null;
    }
    case "save_file":
      return { path: `~/Downloads/${args.name}`, risky: false };
    case "open_file":
      return null;
    case "attachment_files":
      return [];
    case "message_source":
      return [
        "Return-Path: <anna.mueller@gmail.com>",
        "Received: from mail.example.org (mail.example.org [203.0.113.5])\r\n\tby mx.example.org with ESMTPS id 4F2a; Thu, 3 Dec 2026 16:37:12 +0100",
        "DKIM-Signature: v=1; a=rsa-sha256; d=gmail.com; s=20230601; h=from:to:subject:date; bh=abc=; b=xyz=",
        "From: Anna Müller <anna.mueller@gmail.com>",
        "To: Tobi <tobi@example.org>",
        "Subject: Treffen am Donnerstag",
        "Date: Thu, 3 Dec 2026 16:37:00 +0100",
        "Message-ID: <abc123@mail.gmail.com>",
        "MIME-Version: 1.0",
        "Content-Type: text/plain; charset=UTF-8",
        "Content-Transfer-Encoding: 8bit",
        "",
        "Hallo Tobi,",
        "",
        "passt dir Donnerstag um 10 Uhr im Café am Markt?",
        "",
        "Viele Grüße",
        "Anna",
      ].join("\r\n");
    case "get_outbox_message": {
      const now = new Date().toISOString();
      const subject = args.id === 1 ? "Angebot für Projekt Nord" : "AW: Treffen am Donnerstag";
      const to = [{ name: "Anna Müller", email: "anna.mueller@gmail.com" }];
      const summary = { id: `outbox:${args.id}`, account_id: "demo", folder: "\u0001outbox", from: { name: "Tobi", email: "tobi@example.org" },
        subject, preview: "Hallo Anna, anbei wie besprochen das Angebot.", date: now, seen: true, flagged: false, has_attachments: false,
        avatar: { kind: "initials" as const, ...ini("T", "#2f6fd6") }, to, keywords: [] };
      return { summary, to, cc: [], reply_to: [], text_body: "Hallo Anna,\n\nanbei wie besprochen das Angebot.\n\nViele Grüße\nTobi", html: null,
        blocked_remote: false, attachments: [], message_id: null, references: [], invites: [], draft: { id: null, bcc: [], html: null } };
    }
    case "choose_pst_file":
      return {
        name: "Archiv 2019.pst", size: 1_843_000_000,
        folders: [
          { name: "Posteingang", depth: 0, count: 4210 }, { name: "Rechnungen", depth: 1, count: 312 },
          { name: "Kunden", depth: 1, count: 0 }, { name: "Müller GmbH", depth: 2, count: 87 },
          { name: "Gesendete Elemente", depth: 0, count: 1630 }, { name: "Kontakte", depth: 0, count: 0 },
        ],
      };
    case "import_pst":
      return { folder: "PST-Import Archiv 2019", imported: 6237, failed: 2, error: "Mail zu groß für den Server" };
    case "list_accounts":
      return mockOrder.map((id) => (id === account.id ? account : work));
    case "reorder_accounts":
      mockOrder = [...(args.ids as string[])];
      return null;
    case "suggest_servers": {
      const email = String(args.email);
      const d = email.split("@")[1] ?? "";
      return { display_name: "", email, username: email, password: null, imap_host: `imap.${d}`, imap_port: 993,
        imap_security: "tls", smtp_host: `smtp.${d}`, smtp_port: 587, smtp_security: "start_tls" } satisfies NewAccount;
    }
    case "add_account":
      throw "Im Browser-Modus können keine Konten angelegt werden.";
    case "oauth_providers":
      return ["google", "microsoft"];
    case "add_oauth_account":
      throw "Im Browser-Modus ist keine Anmeldung möglich.";
    case "cancel_oauth":
      return null;
    case "list_events": {
      const { from, to } = args as { from: number; to: number };
      return mockEvents.filter((e) => e.start < to && e.end > from).map((e) => ({ ...e }));
    }
    case "save_event": {
      const e = { ...(args as { event: (typeof mockEvents)[number] }).event };
      const byUid = e.uid ? mockEvents.find((x) => x.uid === e.uid) : undefined;
      if (!e.id) e.id = byUid?.id ?? Math.max(0, ...mockEvents.map((x) => x.id)) + 1;
      const i = mockEvents.findIndex((x) => x.id === e.id);
      if (i >= 0) mockEvents[i] = e; else mockEvents.push(e);
      return e.id;
    }
    case "delete_event": {
      const id = (args as { id: number }).id;
      mockEvents.splice(mockEvents.findIndex((x) => x.id === id), 1);
      return null;
    }
    case "list_contacts":
      return mockContacts.map((c) => ({ ...c }));
    case "save_contact": {
      const c = { ...(args as { contact: { id: number } }).contact } as (typeof mockContacts)[number];
      if (!c.id) c.id = Math.max(0, ...mockContacts.map((x) => x.id)) + 1;
      const i = mockContacts.findIndex((x) => x.id === c.id);
      if (i >= 0) mockContacts[i] = c; else mockContacts.push(c);
      return c.id;
    }
    case "delete_contact": {
      const id = (args as { id: number }).id;
      mockContacts.splice(mockContacts.findIndex((x) => x.id === id), 1);
      return null;
    }
    case "frequent_addresses":
      return [
        { name: "Anna Müller", email: "anna.mueller@example.net", count: 12 },
        { name: "Max Mustermann", email: "max.mustermann@web.de", count: 7 },
        { name: "Rechnungsstelle", email: "rechnung@stadtwerke.example", count: 3 },
      ];
    case "cache_info":
      return { file_bytes: 187_400_000, messages: 12_480, bodies: 3_215, body_bytes: 161_300_000, free_bytes: 23_600_000 };
    case "compact_cache":
      return { file_bytes: 163_800_000, messages: 12_480, bodies: 3_215, body_bytes: 161_300_000, free_bytes: 0 };
    case "clear_cache":
      return { file_bytes: 98_304, messages: 0, bodies: 0, body_bytes: 0, free_bytes: 0 };
    case "sent_addresses":
      return (args as { accountId: string }).accountId === account.id
        ? [
            { name: "Max Mustermann", email: "max.mustermann@web.de", count: 9 },
            { name: "Paula Schmidt", email: "paula.schmidt@example.org", count: 4 },
          ]
        : [{ name: "Team Vertrieb", email: "vertrieb@firma.example", count: 6 }];
    case "get_microsoft_app":
      return { client_id: "", tenant: "" };
    case "set_microsoft_app":
      return null;
    case "send_message":
      return 3;
    case "undo_send":
      return null;
    case "unsubscribe":
      return { kind: "done", how: "web" };
    case "save_draft":
    case "discard_draft":
      return null;
    case "check_update":
      return { version: "0.2.0", current: "0.1.0", notes: "- Auto-Update\n- Kleinere Verbesserungen", canInstall: true,
        url: "https://github.com/n3rvn3t/briefkarsten/releases/latest" };
    case "download_update":
      return "0.2.0";
    case "apply_update":
      throw "Im Browser-Mock wird nichts installiert.";
    case "sync_now":
    case "sync_folder":
    case "test_notification":
    case "set_hardware_acceleration":
    case "set_background":
    case "set_own_titlebar":
    case "set_unread":
    case "watch_folder":
    case "set_seen":
    case "set_flagged":
    case "remove_account":
      return null;
    case "set_keyword": {
      const m = messages.find((x) => x.id === args.id);
      if (m) {
        const k = String(args.keyword);
        const rest = (m.keywords ?? []).filter((x) => x.toLowerCase() !== k.toLowerCase());
        m.keywords = args.on ? [...rest, k] : rest;
      }
      // Das Arbeitskonto spielt einen Server ohne Tags (wie Outlook.com).
      return args.accountId === "work";
    }
    case "mark_folder_seen":
      if (args.folder === "INBOX") for (const m of messages) m.seen = true;
      for (const f of folders) if (f.path === args.folder) f.unread = 0;
      return null;
    case "empty_folder":
      for (const f of folders) if (f.path === args.folder) { f.total = 0; f.unread = 0; }
      return null;
    case "list_folders":
      return args.accountId === "work" ? folders.map((f) => ({ ...f, account_id: "work", unread: 0 })) : folders;
    case "list_messages":
      if (args.folder === "Wiedervorlage" && args.accountId !== "work") return messages.slice(1, 3).map((m) => ({ ...m, folder: "Wiedervorlage", id: `s${m.id}`, seen: true }));
      return args.folder === "INBOX" && args.accountId !== "work" ? messages : [];
    case "snooze_labels":
      return args.folder === "Wiedervorlage" ? [["s2", Math.floor(Date.now() / 1000) + 3600 * 16], ["s3", Math.floor(Date.now() / 1000) + 86400 * 4]] : [];
    case "quote_source":
      return args.folder === "INBOX" ? mockOriginal : null;
    case "spell_languages":
      return ["de", "en"];
    case "spell_check":
      return (args.words as string[]).filter((w) => ["Rechnugn", "wrold", "Donerstag"].includes(w));
    case "spell_suggest":
      return args.word === "Donerstag" ? ["Donnerstag", "Donnerstags"] : args.word === "wrold" ? ["world", "would"] : ["Rechnung", "Rechnungen", "Rechnen"];
    case "search_messages": {
      const q = String(args.query).toLowerCase();
      return messages.filter((m) => `${m.subject} ${m.from.name ?? ""} ${m.from.email} ${m.preview}`.toLowerCase().includes(q));
    }
    case "move_message":
    case "archive_message":
    case "junk_message":
    case "delete_message": {
      const target = String(args.target ?? (cmd === "archive_message" ? "Archive" : cmd === "junk_message" ? "Junk" : "Trash"));
      return { target, undo: { account_id: args.accountId, folder: args.folder, target, message_id: `${args.id}@demo` } };
    }
    case "load_older":
      return [];
    case "save_attachment":
      return { path: "/home/demo/Downloads/Datei", risky: false };
    case "open_attachment":
      return null;
    case "quit_app":
      return null;
    case "set_offline_months":
      return null;
    case "set_display_name": {
      const a = [account, work].find((x) => x.id === args.accountId)!;
      a.display_name = String(args.name).trim() || a.email;
      return a;
    }
    case "set_aliases":
      return Object.assign([account, work].find((x) => x.id === args.accountId)!, { aliases: args.aliases });
    case "set_auto_empty":
      return Object.assign([account, work].find((x) => x.id === args.accountId)!, { trash_days: args.trashDays, junk_days: args.junkDays });
    case "undo_move":
      return null;
    case "gpu_active":
      return true;
    case "hardware_acceleration":
      return false;
    case "check_link_online": {
      // Auffällige Beispieladresse wird als Phishing gemeldet, der Rest ist unauffällig.
      const url = String(args.url);
      const ms = Number((globalThis as { bkMockDelay?: number }).bkMockDelay ?? 900);
      const r = /secure-login\.xyz/.test(url) ? { state: "threat", threats: ["SOCIAL_ENGINEERING"] } : { state: "clean" };
      return new Promise((ok) => setTimeout(() => ok(r), ms));
    }
    case "open_link":
      return undefined;
    case "test_safe_browsing_key":
      return new Promise((ok) => setTimeout(() => { mockSbKey = true; ok(undefined); }, 600));
    case "safe_browsing_key_set":
      return mockSbKey;
    case "clear_safe_browsing_key":
      mockSbKey = false;
      return undefined;
    case "get_message": {
      const summary = messages.find((m) => m.id === args.id)!;
      return { summary, to: [{ name: "Tobi", email: "tobi@example.org" }], cc: [], reply_to: [], text_body: summary.preview, html: summary.from.name?.startsWith("DHL") ? mockLinkHtml : null, blocked_remote: false,
        attachments: summary.has_attachments ? [
          { part: 1, name: "Rechnung-November.pdf", mime: "application/pdf", size: 84_211, inline: false },
          { part: 2, name: "Zahlungsprogramm.exe", mime: "application/octet-stream", size: 1_402_112, inline: false },
        ] : [],
        message_id: `${summary.id}@mock`, references: [],
        phishing: summary.suspicious ? [
          `Der Name „${summary.from.name}“ passt nicht zur Absenderadresse ${summary.from.email.split("@")[1]}.`,
          "Die Absenderprüfung ist fehlgeschlagen (SPF: fehlgeschlagen, DKIM: fehlt, DMARC: fehlgeschlagen).",
        ] : [],
        auth_results: summary.suspicious ? "mx.briefkarsten.test; spf=fail smtp.mailfrom=dhl-paket-zustellung.info; dkim=none; dmarc=fail header.from=dhl-paket-zustellung.info" : null,
        unsubscribe: summary.from.email.endsWith("github.com") ? { https: "https://github.com/notifications/unsubscribe/42", mailto: null, mailto_subject: null, one_click: true } : null,
        invites: summary.subject.startsWith("Treffen") ? [{ ...mockInvite, id: mockEvents.find((e) => e.uid === mockInvite.uid)?.id ?? 0 }] : [] } satisfies Message;
    }
  }
  throw new Error(`Unbekannter Befehl ${cmd}`);
}

/** Gestaltete Mail für das Zitat beim Antworten, wie sie das Backend bereinigt liefert. */
const mockOriginal = `<div style="font-family:Georgia,serif;color:#333"><table width="100%" cellpadding="0" cellspacing="0" style="background-color:#0b7a75"><tr><td style="padding:18px 22px;color:#ffffff;font-size:22px">Stadtwerke Musterstadt</td></tr></table>
<p style="margin:16px 0">Guten Tag,</p><p>Ihre Rechnung für Dezember liegt bereit.</p>
<table cellpadding="6" style="border-collapse:collapse"><tr><td style="border:1px solid #cccccc">Strom</td><td style="border:1px solid #cccccc">84,20 €</td></tr><tr><td style="border:1px solid #cccccc">Wasser</td><td style="border:1px solid #cccccc">31,75 €</td></tr></table>
<img src="blockiert:https://bilder.example/banner.png" alt="Banner" width="220" height="60"></div>`;
