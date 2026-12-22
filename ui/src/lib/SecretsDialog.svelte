<script lang="ts">
  import { setupSecrets, unlockVault } from "./api";

  // mode "choose": erster Start der portablen Version, "unlock": Tresor öffnen.
  let { mode, ondone }: { mode: "choose" | "unlock"; ondone: () => void } = $props();

  const MIN = 8;
  let choice = $state<"vault" | "keyring">("vault");
  let password = $state("");
  let repeat = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);

  const problem = $derived.by(() => {
    if (mode === "unlock") return password ? null : "Bitte das Master-Passwort eingeben";
    if (choice === "keyring") return null;
    if (password.length < MIN) return `Mindestens ${MIN} Zeichen`;
    if (password !== repeat) return "Die Passwörter stimmen nicht überein";
    return null;
  });

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (problem || busy) return;
    busy = true;
    error = null;
    try {
      if (mode === "unlock") await unlockVault(password);
      else await setupSecrets(choice, choice === "vault" ? password : null);
      password = repeat = "";
      ondone();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop">
  <form class="dialog" onsubmit={submit} aria-labelledby="secrets-title">
    {#if mode === "unlock"}
      <h2 id="secrets-title">Briefkarsten entsperren</h2>
      <p class="hint">Zugangsdaten und Mails dieser portablen Kopie sind mit deinem Master-Passwort verschlüsselt.</p>
      <label>Master-Passwort
        <!-- svelte-ignore a11y_autofocus -->
        <input type="password" bind:value={password} autocomplete="current-password" autofocus />
      </label>
    {:else}
      <h2 id="secrets-title">Wo sollen deine Zugangsdaten liegen?</h2>
      <label class="option">
        <input type="radio" bind:group={choice} value="vault" />
        <span><strong>Master-Passwort</strong> (empfohlen für USB-Sticks)<br />
          <span class="hint">Alles bleibt verschlüsselt im Ordner <code>data</code> und funktioniert auf jedem Rechner. Ohne das Passwort lässt sich nichts wiederherstellen.</span></span>
      </label>
      <label class="option">
        <input type="radio" bind:group={choice} value="keyring" />
        <span><strong>Schlüsselbund dieses Rechners</strong><br />
          <span class="hint">Kein Passwort beim Start, aber auf einem anderen Rechner müssen die Konten neu angemeldet werden.</span></span>
      </label>
      {#if choice === "vault"}
        <label>Master-Passwort
          <input type="password" bind:value={password} autocomplete="new-password" />
        </label>
        <label>Wiederholen
          <input type="password" bind:value={repeat} autocomplete="new-password" />
        </label>
      {/if}
    {/if}

    {#if busy}<p class="hint">{mode === "unlock" ? "Wird entsperrt …" : "Wird eingerichtet …"}</p>{/if}
    {#if error}<div class="error" role="alert">{error}</div>{/if}
    {#if problem && (password || repeat) && mode === "choose"}<p class="hint">{problem}</p>{/if}

    <div class="actions">
      <button class="primary" type="submit" disabled={!!problem || busy}>
        {mode === "unlock" ? "Entsperren" : "Weiter"}
      </button>
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.35);
    display: flex; align-items: center; justify-content: center; z-index: 10;
  }
  .dialog {
    width: 460px; padding: 22px 24px; background: var(--pane); color: var(--text); border-radius: var(--r-lg);
    box-shadow: var(--shadow-dialog); display: flex; flex-direction: column; gap: 10px;
  }
  h2 { margin: 0 0 6px; font-size: var(--fs-lg); font-weight: 600; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: var(--fs-md); color: var(--muted); }
  label.option {
    flex-direction: row; align-items: flex-start; gap: 10px; color: var(--text);
    padding: 10px; border: 1px solid var(--border); border-radius: var(--r-md); cursor: pointer;
  }
  label.option:has(input:checked) { border-color: var(--accent); background: var(--accent-soft); }
  input[type="password"] {
    font: inherit; color: var(--text); background: var(--bg); padding: 6px 8px;
    border: 1px solid var(--border); border-radius: var(--r-sm);
  }
  input:focus { outline: 2px solid var(--accent); outline-offset: -1px; }
  .hint { margin: 0; font-size: var(--fs-sm); color: var(--muted); }
  .error { background: var(--error-bg); color: var(--error-text); padding: 8px 10px; border-radius: var(--r-sm); font-size: var(--fs-md); }
  .actions { display: flex; justify-content: flex-end; margin-top: 6px; }
  .actions button { padding: 6px 14px; border-radius: var(--r-sm); border: 1px solid var(--primary); background: var(--primary); color: var(--on-primary); }
  button:disabled { opacity: 0.6; cursor: default; }
</style>
