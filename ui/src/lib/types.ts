// Spiegel der Rust-Typen aus crates/mail-core und crates/avatar.

export type FolderRole = "inbox" | "sent" | "drafts" | "trash" | "junk" | "archive" | "other";

export interface Folder {
  account_id: string;
  path: string;
  name: string;
  role: FolderRole;
  unread: number;
  total: number;
}

export interface Address {
  name: string | null;
  email: string;
}

export interface Initials {
  text: string;
  color: string;
}

export type Avatar =
  | { kind: "favicon"; domain: string; candidates: string[]; fallback: Initials }
  | ({ kind: "initials" } & Initials);

export interface MessageSummary {
  id: string;
  account_id: string;
  folder: string;
  from: Address;
  subject: string;
  preview: string;
  date: string;
  seen: boolean;
  flagged: boolean;
  has_attachments: boolean;
  avatar: Avatar;
}

export interface Message {
  summary: MessageSummary;
  to: Address[];
  cc: Address[];
  text_body: string | null;
  html_body: string | null;
}
