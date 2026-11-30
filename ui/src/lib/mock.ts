import type { Folder, Message, MessageSummary } from "./types";

const ago = (m: number) => new Date(Date.now() - m * 60_000).toISOString();
const ini = (text: string, color: string) => ({ text, color });

const folders: Folder[] = [
  ["INBOX", "Posteingang", "inbox", 3, 6],
  ["Drafts", "Entwürfe", "drafts", 0, 1],
  ["Sent", "Gesendete Elemente", "sent", 0, 12],
  ["Archive", "Archiv", "archive", 0, 240],
  ["Junk", "Junk-E-Mail", "junk", 0, 4],
  ["Trash", "Gelöschte Elemente", "trash", 0, 9],
].map(([path, name, role, unread, total]) => ({ account_id: "demo", path, name, role, unread, total }) as Folder);

const base = { account_id: "demo", folder: "INBOX", flagged: false, has_attachments: false };
const messages: MessageSummary[] = [
  { ...base, id: "1", from: { name: "GitHub", email: "noreply@github.com" }, subject: "[mailwerk] Neuer Pull Request #12",
    preview: "Ein neuer Pull Request wurde geöffnet: IMAP IDLE-Unterstützung.", date: ago(12), seen: false,
    avatar: { kind: "favicon", domain: "github.com", candidates: ["https://github.com/favicon.ico"], fallback: ini("G", "#0f6cbd") } },
  { ...base, id: "2", from: { name: "Anna Müller", email: "anna.mueller@gmail.com" }, subject: "Treffen am Donnerstag",
    preview: "Hallo Tobi,", date: ago(95), seen: false, avatar: { kind: "initials", ...ini("AM", "#c239b3") } },
  { ...base, id: "3", from: { name: "DHL Paket", email: "noreply@dhl.de" }, subject: "Ihr Paket kommt heute", flagged: true,
    preview: "Ihre Sendung wird heute zwischen 10 und 14 Uhr zugestellt.", date: ago(240), seen: false,
    avatar: { kind: "favicon", domain: "dhl.de", candidates: ["https://dhl.de/favicon.ico"], fallback: ini("DP", "#ca5010") } },
  { ...base, id: "5", from: { name: "Rechnungsstelle", email: "rechnung@hetzner.com" }, subject: "Ihre Rechnung November 2026",
    preview: "Im Anhang finden Sie Ihre Rechnung als PDF.", date: ago(3000), seen: true, has_attachments: true,
    avatar: { kind: "favicon", domain: "hetzner.com", candidates: ["https://hetzner.com/favicon.ico"], fallback: ini("R", "#a4262c") } },
  { ...base, id: "6", from: { name: null, email: "max.mustermann@web.de" }, subject: "Fotos vom Wochenende",
    preview: "Hier die Fotos, wie versprochen!", date: ago(8640), seen: true, has_attachments: true,
    avatar: { kind: "initials", ...ini("MM", "#498205") } },
];

export function mock(cmd: string, args: Record<string, unknown> = {}): unknown {
  switch (cmd) {
    case "list_folders":
      return folders;
    case "list_messages":
      return args.folder === "INBOX" ? messages : [];
    case "get_message": {
      const summary = messages.find((m) => m.id === args.id)!;
      return { summary, to: [{ name: "Tobi", email: "tobi@example.org" }], cc: [], text_body: summary.preview, html_body: null } satisfies Message;
    }
  }
  throw new Error(`Unbekannter Befehl ${cmd}`);
}
