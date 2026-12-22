import type { Account } from "./types";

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
