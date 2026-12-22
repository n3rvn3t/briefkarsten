import type { Account, Address } from "./types";

/** Anbieter eines Kontos: Google, Microsoft oder der Posteingangsserver. */
export function providerOf(a: Account): string {
  if (a.auth.kind === "o_auth2") return a.auth.provider === "google" ? "Google" : "Microsoft";
  return a.incoming.protocol === "imap" ? a.incoming.host : a.incoming.server.host;
}

/** Konten für eine Auswahlliste. Ohne Anzeigenamen steht die Adresse nur einmal da. Haben
 *  zwei Konten dieselbe Adresse, zeigt der Zusatz den Anbieter, damit man sie unterscheiden kann. */
export function accountOptions(accounts: Account[]): { value: string; label: string; hint?: string }[] {
  const mail = (a: Account) => a.email.trim().toLowerCase();
  return accounts.map((a) => ({
    value: a.id,
    label: a.display_name && a.display_name !== a.email ? `${a.display_name} <${a.email}>` : a.email,
    hint: accounts.some((b) => b.id !== a.id && mail(b) === mail(a)) ? providerOf(a) : undefined,
  }));
}

export const isEmail = (s: string) => /^[^@\s<>,;"]+@[^@\s<>,;"]+\.[^@\s<>,;"]+$/.test(s.trim());

const lower = (s: string) => s.trim().toLowerCase();

/** Eigene Adressen eines Kontos, klein geschrieben: die Kontoadresse und die weiteren Absender. */
export const ownAddresses = (a: Account): string[] => [a.email, ...(a.aliases ?? []).map((x) => x.email)].map(lower);

/** Schlüssel eines Absenders im Feld „Von“: Konto und, wenn nicht die Kontoadresse, die weitere Adresse. */
export const senderKey = (accountId: string, from?: string | null) => (from ? `${accountId}\n${from}` : accountId);
export function readSender(key: string): { accountId: string; from: string | null } {
  const [accountId, from] = key.split("\n");
  return { accountId, from: from ?? null };
}

/** Alle Absender für das Feld „Von“: je Konto die Kontoadresse, danach die weiteren Adressen. */
export function senderOptions(accounts: Account[]): { value: string; label: string; hint?: string }[] {
  const main = accountOptions(accounts);
  return accounts.flatMap((a, i) => [
    main[i],
    ...(a.aliases ?? []).map((x) => {
      const name = x.name || (a.display_name !== a.email ? a.display_name : "");
      return { value: senderKey(a.id, x.email), label: name ? `${name} <${x.email}>` : x.email, hint: accounts.length > 1 ? a.email : undefined };
    }),
  ]);
}

/** Eingetragene Schreibweise einer weiteren Adresse; `null`, wenn es die Kontoadresse oder eine fremde ist. */
export function aliasOf(a: Account | undefined, email: string | null | undefined): string | null {
  if (!a || !email || lower(email) === lower(a.email)) return null;
  return a.aliases?.find((x) => lower(x.email) === lower(email))?.email ?? null;
}

/** Absender einer Antwort: die weitere Adresse, an die die Mail ging. Stand auch die Kontoadresse
 *  unter den Empfängern, bleibt es bei ihr. */
export function replySender(a: Account | undefined, recipients: Address[]): string | null {
  if (!a || recipients.some((r) => lower(r.email) === lower(a.email))) return null;
  for (const r of recipients) {
    const alias = aliasOf(a, r.email);
    if (alias) return alias;
  }
  return null;
}
