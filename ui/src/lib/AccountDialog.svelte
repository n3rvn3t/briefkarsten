<script lang="ts">
  import { addAccount, addOauthAccount, cancelOauth, oauthProviders, on, openLink, suggestServers, updateAccount } from "./api";
  import type { Account, NewAccount, Security } from "./types";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Check from "@lucide/svelte/icons/check";

  let { onclose, onadded, vault = false, edit = null }: {
    onclose: () => void; onadded: (a: Account) => void; vault?: boolean;
    /** Bestehendes Konto bearbeiten statt eines neuen anzulegen. */
    edit?: Account | null;
  } = $props();

  function fromAccount(a: Account): NewAccount {
    const inc = a.incoming.protocol === "imap" ? a.incoming : a.incoming.server;
    return {
      display_name: a.display_name, email: a.email, username: a.auth.username, password: "",
      imap_host: inc.host, imap_port: inc.port, imap_security: inc.security,
      smtp_host: a.outgoing.host, smtp_port: a.outgoing.port, smtp_security: a.outgoing.security,
    };
  }

  // svelte-ignore state_referenced_locally
  let form = $state<NewAccount>(edit ? fromAccount(edit) : {
    display_name: "", email: "", username: "", password: "",
    imap_host: "", imap_port: 993, imap_security: "tls",
    smtp_host: "", smtp_port: 587, smtp_security: "start_tls",
  });
  // svelte-ignore state_referenced_locally
  const oauthEdit = edit?.auth.kind === "o_auth2";
  // svelte-ignore state_referenced_locally
  let advanced = $state(!!edit && !oauthEdit);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let suggestedFor = "";

  /** Google-Seite, auf der man App-Passwörter erstellt (setzt die Bestätigung in zwei Schritten voraus). */
  const APP_PASSWORDS = "https://myaccount.google.com/apppasswords";
  // Gmail mit App-Passwort: Server stehen fest, gefragt werden nur Adresse und App-Passwort.
  let gmailForm = $state(false);
  function useGmail() {
    gmailForm = true;
    advanced = false;
    suggestedFor = "";
    form = { ...form, imap_host: "imap.gmail.com", imap_port: 993, imap_security: "tls", smtp_host: "smtp.gmail.com", smtp_port: 465, smtp_security: "tls" };
  }

  const isGmail = $derived(/@(gmail|googlemail)\.com$/i.test(form.email.trim()));
  const isMicrosoft = $derived(/@(outlook|hotmail|live|msn)\.[a-z.]+$/i.test(form.email.trim()));

  type Provider = "google" | "microsoft";
  let providers = $state<Provider[]>([]);
  let waitingFor = $state<Provider | null>(null);
  let loginUrl = $state<{ url: string; opened: boolean } | null>(null);
  let copied = $state(false);
  $effect(() => {
    const off = on<{ url: string; opened: boolean }>("oauth://url", (u) => (loginUrl = u));
    return () => void off.then((f) => f());
  });

  async function copyLink() {
    if (!loginUrl) return;
    await navigator.clipboard.writeText(loginUrl.url);
    copied = true;
  }
  oauthProviders().then((p) => (providers = p)).catch(() => {});

  const providerName = { google: "Google", microsoft: "Microsoft" } as const;

  async function signIn(p: Provider) {
    waitingFor = p;
    loginUrl = null;
    copied = false;
    error = null;
    try {
      onadded(await addOauthAccount(p, form.email.trim() || null));
    } catch (err) {
      error = String(err);
    } finally {
      waitingFor = null;
    }
  }

  async function abort() {
    await cancelOauth();
  }

  async function fillServers() {
    if (edit) return;
    const email = form.email.trim();
    if (!email.includes("@") || email === suggestedFor) return;
    suggestedFor = email;
    const s = await suggestServers(email);
    form = { ...s, display_name: form.display_name, password: form.password };
  }

  function setPort(kind: "imap" | "smtp", sec: Security) {
    if (kind === "imap") form.imap_port = sec === "tls" ? 993 : 143;
    else form.smtp_port = sec === "tls" ? 465 : 587;
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (gmailForm) {
      form.username = form.email.trim();
      // App-Passwörter zeigt Google in Vierergruppen mit Leerzeichen an.
      form.password = (form.password ?? "").replace(/\s+/g, "");
    } else {
      await fillServers();
    }
    busy = true;
    error = null;
    try {
      const data = $state.snapshot(form);
      onadded(edit ? await updateAccount(edit.id, data) : await addAccount(data));
    } catch (err) {
      error = String(err);
      advanced = true;
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !busy && !waitingFor && onclose()}>
  <form class="dialog" onsubmit={submit} aria-labelledby="dlg-title">
    <h2 id="dlg-title">{edit ? "Konto bearbeiten" : "Konto hinzufügen"}</h2>

    {#if edit}
      <!-- Beim Bearbeiten keine Anmeldeknöpfe. -->
    {:else if waitingFor}
      <div class="waiting" role="status">
        <p><strong>Bitte im Browser bei {providerName[waitingFor]} anmelden.</strong></p>
        <p class="hint">Briefkarsten wartet, bis die Anmeldung abgeschlossen ist. Das Passwort sieht nur {providerName[waitingFor]}, Briefkarsten
          bekommt einen widerrufbaren Zugangsschlüssel, der im Schlüsselbund des Systems liegt.</p>
        {#if loginUrl}
          <p class="hint">{loginUrl.opened ? "Falls sich kein Browserfenster geöffnet hat:" : "Der Browser ließ sich nicht automatisch öffnen."}
            Link kopieren und im Browser auf diesem Computer öffnen.</p>
        {/if}
        <div class="row-buttons">
          {#if loginUrl}<button type="button" onclick={copyLink}>{#if copied}<Check size={14} /> Kopiert{:else}Link kopieren{/if}</button>{/if}
          <button type="button" onclick={abort}>Abbrechen</button>
        </div>
      </div>
    {:else}
      <div class="providers">
        <button type="button" class="provider" onclick={() => signIn("google")} disabled={!providers.includes("google") || busy}
          title={providers.includes("google") ? "" : "In diesem Build ist keine Google-Client-ID hinterlegt"}>
          <span class="logo g">G</span> Mit Google anmelden
        </button>
        <button type="button" class="provider" onclick={() => signIn("microsoft")} disabled={!providers.includes("microsoft") || busy}
          title={providers.includes("microsoft") ? "" : "In diesem Build ist keine Microsoft-Client-ID hinterlegt"}>
          <span class="logo ms" aria-hidden="true"><svg viewBox="0 0 16 16" width="14" height="14" fill="currentColor"><rect x="0" y="0" width="7.5" height="7.5"/><rect x="8.5" y="0" width="7.5" height="7.5"/><rect x="0" y="8.5" width="7.5" height="7.5"/><rect x="8.5" y="8.5" width="7.5" height="7.5"/></svg></span> Mit Microsoft anmelden
        </button>
      </div>
      {#if gmailForm}
        <div class="gmail">
          <p><strong>Gmail mit App-Passwort</strong></p>
          <p class="hint">Die Server von Gmail sind schon eingetragen. Du brauchst nur deine Adresse und ein App-Passwort.
            Das erstellst du bei Google unter „App-Passwörter“. Dafür muss die Bestätigung in zwei Schritten aktiv sein, und bei manchen Firmenkonten geht es nicht.</p>
          <div class="row-buttons">
            <button type="button" onclick={() => openLink(APP_PASSWORDS)}>App-Passwort bei Google erstellen</button>
            <button type="button" onclick={() => (gmailForm = false)}>Zurück</button>
          </div>
        </div>
      {:else}
        <button type="button" class="provider wide" onclick={useGmail} disabled={busy}>
          <span class="logo g">G</span> Gmail mit App-Passwort
        </button>
        <div class="or"><span>oder mit Passwort</span></div>
      {/if}
    {/if}

    <label>Name <input bind:value={form.display_name} placeholder="Wird beim Empfänger angezeigt" /></label>
    {#if oauthEdit}
      <p class="hint">{form.email} ist über {edit?.auth.kind === "o_auth2" ? providerName[edit.auth.provider] : ""} angemeldet. Hier lässt sich nur der Name ändern.
        Für eine neue Anmeldung entfernst du das Konto und fügst es neu hinzu.</p>
    {:else}
    <label>E-Mail-Adresse
      <input type="email" required bind:value={form.email} onblur={fillServers} autocomplete="email" placeholder="name@beispiel.de" />
    </label>
    <label>{gmailForm ? "App-Passwort" : "Passwort"}
      <input type="password" required={!edit} bind:value={form.password} autocomplete="current-password"
        placeholder={edit ? "Unverändert lassen" : gmailForm ? "16 Zeichen, etwa abcd efgh ijkl mnop" : ""} />
    </label>
    {#if gmailForm}
      <!-- Hinweis steht oben in der Gmail-Karte. -->
    {:else if isGmail}
      <p class="hint">Gmail: Am einfachsten oben „Mit Google anmelden“. Mit Passwort geht es nur mit einem
        <strong>App-Passwort</strong>: <button type="button" class="link inline" onclick={useGmail}>Gmail mit App-Passwort einrichten</button></p>
    {:else if isMicrosoft}
      <p class="hint">Outlook.com und Microsoft 365 erlauben keine Passwort-Anmeldung mehr. Nutze dafür oben „Mit Microsoft anmelden“.</p>
    {/if}
    <p class="hint">{vault
      ? "Das Passwort wird nur im mit deinem Master-Passwort verschlüsselten Tresor gespeichert."
      : "Das Passwort wird nur im Schlüsselbund des Systems gespeichert, nie in einer Datei."}</p>

    {/if}
    {#if !oauthEdit && !gmailForm}
    <button type="button" class="link" onclick={() => (advanced = !advanced)}>
      {#if advanced}<ChevronDown size={14} />{:else}<ChevronRight size={14} />{/if} Servereinstellungen
    </button>
    {#if advanced}
      <fieldset>
        <legend>Posteingang (IMAP)</legend>
        <div class="row3">
          <input bind:value={form.imap_host} placeholder="imap.beispiel.de" aria-label="IMAP-Server" required />
          <input type="number" bind:value={form.imap_port} min="1" max="65535" aria-label="IMAP-Port" />
          <select bind:value={form.imap_security} onchange={() => setPort("imap", form.imap_security)} aria-label="IMAP-Verschlüsselung">
            <option value="tls">SSL/TLS</option>
            <option value="start_tls">STARTTLS</option>
          </select>
        </div>
      </fieldset>
      <fieldset>
        <legend>Postausgang (SMTP)</legend>
        <div class="row3">
          <input bind:value={form.smtp_host} placeholder="smtp.beispiel.de" aria-label="SMTP-Server" />
          <input type="number" bind:value={form.smtp_port} min="1" max="65535" aria-label="SMTP-Port" />
          <select bind:value={form.smtp_security} onchange={() => setPort("smtp", form.smtp_security)} aria-label="SMTP-Verschlüsselung">
            <option value="tls">SSL/TLS</option>
            <option value="start_tls">STARTTLS</option>
          </select>
        </div>
      </fieldset>
      <label>Benutzername <input bind:value={form.username} autocomplete="username" /></label>
    {/if}
    {/if}

    {#if error}<div class="error" role="alert">{error}</div>{/if}

    <div class="actions">
      <button type="button" onclick={onclose} disabled={busy || waitingFor !== null}>Abbrechen</button>
      <button type="submit" class="primary" disabled={busy || waitingFor !== null}>{busy ? "Verbinde …" : edit ? "Speichern" : "Hinzufügen"}</button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 10;
  }
  .dialog {
    width: 480px; max-height: 90vh; overflow-y: auto; padding: 22px 24px;
    background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0 0 6px; font-size: var(--fs-lg); font-weight: 600; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  input, select {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm); min-width: 0;
  }
  input:focus, select:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  fieldset { border: 1px solid var(--border); border-radius: var(--r-md); padding: 8px 10px 10px; margin: 0; }
  legend { font-size: var(--fs-sm); color: var(--muted); padding: 0 4px; }
  .row3 { display: grid; grid-template-columns: 1fr 80px 110px; gap: 6px; }
  .providers { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .provider {
    display: flex; align-items: center; justify-content: center; gap: 8px; padding: 9px 10px;
    border: 1px solid var(--border); border-radius: var(--r-md); font-weight: 600;
  }
  .provider:hover:not(:disabled) { background: var(--hover); }
  .logo { font-weight: 700; width: 18px; text-align: center; }
  .or { display: flex; align-items: center; gap: 10px; color: var(--muted); font-size: var(--fs-sm); margin: 4px 0; }
  .or::before, .or::after { content: ""; flex: 1; border-top: 1px solid var(--border); }
  .provider.wide { width: 100%; }
  .gmail { padding: 12px 14px; border-radius: var(--r-md); background: var(--accent-soft); }
  .gmail p { margin: 0 0 8px; }
  .gmail button { padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-sm); background: var(--pane); }
  .link.inline { display: inline; padding: 0; }
  .waiting { padding: 12px 14px; border-radius: var(--r-md); background: var(--accent-soft); }
  .waiting p { margin: 0 0 8px; }
  .waiting button { display: inline-flex; align-items: center; gap: 4px; padding: 5px 12px; border: 1px solid var(--border); border-radius: var(--r-sm); background: var(--pane); }
  .hint { margin: 0; font-size: var(--fs-sm); color: var(--muted); }
  .link { display: inline-flex; align-items: center; gap: 4px; color: var(--accent); padding: 2px 0; align-self: flex-start; }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); white-space: pre-wrap; overflow-wrap: anywhere; }
  .row-buttons { display: flex; gap: 8px; }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--border); }
  .actions .primary { background: var(--primary); color: var(--on-primary); border-color: var(--primary); }
  button:disabled { opacity: 0.6; cursor: default; }
</style>
