<script lang="ts">
  import { addAccount, suggestServers } from "./api";
  import type { Account, NewAccount, Security } from "./types";

  let { onclose, onadded }: { onclose: () => void; onadded: (a: Account) => void } = $props();

  let form = $state<NewAccount>({
    display_name: "", email: "", username: "", password: "",
    imap_host: "", imap_port: 993, imap_security: "tls",
    smtp_host: "", smtp_port: 587, smtp_security: "start_tls",
  });
  let advanced = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let suggestedFor = "";

  const isGmail = $derived(/@(gmail|googlemail)\.com$/i.test(form.email.trim()));

  async function fillServers() {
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
    await fillServers();
    busy = true;
    error = null;
    try {
      onadded(await addAccount($state.snapshot(form)));
    } catch (err) {
      error = String(err);
      advanced = true;
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !busy && onclose()}>
  <form class="dialog" onsubmit={submit} aria-labelledby="dlg-title">
    <h2 id="dlg-title">Konto hinzufügen</h2>

    <label>Name <input bind:value={form.display_name} placeholder="Wird beim Empfänger angezeigt" /></label>
    <label>E-Mail-Adresse
      <input type="email" required bind:value={form.email} onblur={fillServers} autocomplete="email" placeholder="name@beispiel.de" />
    </label>
    <label>Passwort
      <input type="password" required bind:value={form.password} autocomplete="current-password" />
    </label>
    {#if isGmail}
      <p class="hint">Gmail: Bis die Google-Anmeldung fertig ist, bitte ein
        <strong>App-Passwort</strong> verwenden (Google-Konto → Sicherheit → App-Passwörter).</p>
    {/if}
    <p class="hint">Das Passwort wird nur im Schlüsselbund des Systems gespeichert, nie in einer Datei.</p>

    <button type="button" class="link" onclick={() => (advanced = !advanced)}>
      {advanced ? "▾" : "▸"} Servereinstellungen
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

    {#if error}<div class="error" role="alert">{error}</div>{/if}

    <div class="actions">
      <button type="button" onclick={onclose} disabled={busy}>Abbrechen</button>
      <button type="submit" class="primary" disabled={busy}>{busy ? "Verbinde …" : "Hinzufügen"}</button>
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
    background: var(--pane); color: var(--text); border-radius: 8px;
    box-shadow: 0 12px 40px rgb(0 0 0 / 0.3); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0 0 6px; font-size: 18px; font-weight: 600; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 13px; color: var(--muted); }
  input, select {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: 4px; min-width: 0;
  }
  input:focus, select:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  fieldset { border: 1px solid var(--border); border-radius: 6px; padding: 8px 10px 10px; margin: 0; }
  legend { font-size: 12px; color: var(--muted); padding: 0 4px; }
  .row3 { display: grid; grid-template-columns: 1fr 80px 110px; gap: 6px; }
  .hint { margin: 0; font-size: 12px; color: var(--muted); }
  .link { color: var(--accent); padding: 2px 0; align-self: flex-start; }
  .error { background: #fde7e9; color: #a4262c; padding: 8px 10px; border-radius: 4px; font-size: 13px; white-space: pre-wrap; }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }
  .actions button { padding: 6px 14px; border-radius: 4px; border: 1px solid var(--border); }
  .actions .primary { background: var(--accent); color: #fff; border-color: var(--accent); }
  button:disabled { opacity: 0.6; cursor: default; }
</style>
