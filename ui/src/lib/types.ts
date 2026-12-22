// Spiegel der Rust-Typen aus crates/mail-core und crates/avatar.

export type FolderRole = "inbox" | "sent" | "drafts" | "trash" | "junk" | "archive" | "other";

export interface Folder {
  account_id: string;
  path: string;
  name: string;
  role: FolderRole;
  unread: number;
  total: number;
  delimiter: string | null;
}

export type Security = "tls" | "start_tls";

export interface ServerConfig {
  host: string;
  port: number;
  security: Security;
}

export interface Account {
  id: string;
  display_name: string;
  email: string;
  incoming: ({ protocol: "imap" } & ServerConfig) | { protocol: "pop3"; server: ServerConfig; leave_on_server: boolean };
  outgoing: ServerConfig;
  auth: { kind: "password"; username: string } | { kind: "o_auth2"; provider: "google" | "microsoft"; username: string };
  /** Offline vorgehaltene Monate, 0 = alles. */
  offline_months?: number;
  /** Weitere Absenderadressen; ohne Namen gilt der Anzeigename. */
  aliases?: Address[];
  /** Papierkorb und Junk nach so vielen Tagen automatisch leeren; fehlt oder 0 = nie. */
  trash_days?: number;
  junk_days?: number;
}

export interface NewAccount {
  display_name: string;
  email: string;
  username: string;
  password: string | null;
  imap_host: string;
  imap_port: number;
  imap_security: Security;
  smtp_host: string;
  smtp_port: number;
  smtp_security: Security;
}

export interface UpdateInfo {
  version: string;
  current: string;
  notes: string;
  /** Kann sich diese Installation selbst aktualisieren (Setup bzw. AppImage)? */
  canInstall: boolean;
  /** Release-Seite für den Download von Hand. */
  url: string;
}

export interface Status {
  ready: boolean;
  error: string | null;
  portable: boolean;
  secrets: "keyring" | "vault";
  pending: "choose" | "unlock" | null;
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
  | { kind: "favicon"; domain: string; fallback: Initials }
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
  /** Erste Empfänger aus „An“ (höchstens fünf). */
  to?: Address[];
  to_avatar?: Avatar | null;
  /** IMAP-Schlüsselwörter (Tags). */
  keywords?: string[];
  /** Wichtigkeit laut Kopfzeilen; fehlt bei älteren Einträgen (dann normal). */
  importance?: Importance;
  /** Anzeigename gibt einen anderen Absender vor als die Adresse (möglicher Phishing-Versuch). */
  suspicious?: boolean;
}

export interface Message {
  summary: MessageSummary;
  to: Address[];
  cc: Address[];
  reply_to: Address[];
  text_body: string | null;
  /** Bereinigtes HTML-Dokument mit eigener CSP, fertig für ein iframe. */
  html: string | null;
  blocked_remote: boolean;
  attachments: Attachment[];
  /** Termine aus Einladungen (.ics); `id` > 0: schon im Kalender. */
  invites?: CalEvent[];
  message_id: string | null;
  references: string[];
  /** Nur im Entwürfe-Ordner: Angaben zum Weiterbearbeiten. */
  draft?: { id: string | null; bcc: Address[]; html: string | null } | null;
  /** Gründe für einen Phishing-Hinweis; leer = unauffällig. */
  phishing?: string[];
  /** Gründe für einen Spam-Verdacht; leer = unauffällig. */
  spam?: string[];
  /** Oberster Kopf „Authentication-Results“ für „Details“. */
  auth_results?: string | null;
  /** Abbestellen laut `List-Unsubscribe`, falls die Mail es anbietet. */
  unsubscribe?: Unsubscribe | null;
}

export interface Unsubscribe {
  https: string | null;
  mailto: string | null;
  mailto_subject: string | null;
  /** Ein-Klick nach RFC 8058: ohne Webseite möglich. */
  one_click: boolean;
}

/** Ergebnis von „Abbestellen“: erledigt oder eine Webseite zum Öffnen. */
export type UnsubscribeResult = { kind: "done"; how: "web" | "mail" } | { kind: "open"; url: string };

export interface Attachment {
  part: number;
  name: string;
  mime: string;
  size: number;
  inline: boolean;
}

export interface OutgoingAttachment {
  name: string;
  mime: string;
  /** Base64 */
  data: string;
}

/** Wichtigkeit einer Mail (Kopfzeilen Importance/X-Priority). */
export type Importance = "low" | "normal" | "high";

export interface Draft {
  /** Weitere Absenderadresse des Kontos; `null` = die Kontoadresse. */
  from?: string | null;
  to: Address[];
  cc: Address[];
  bcc: Address[];
  subject: string;
  text: string;
  html: string | null;
  in_reply_to: string | null;
  references: string[];
  attachments: OutgoingAttachment[];
  importance?: Importance;
}

/** Termin; Zeiten in Unix-Sekunden (UTC). Ganztägig: Mitternacht UTC, Ende exklusiv. */
export interface CalEvent {
  id: number;
  uid: string;
  title: string;
  start: number;
  end: number;
  all_day: boolean;
  location: string;
  description: string;
  organizer: string;
  recurring?: boolean;
  cancelled?: boolean;
}
