<script lang="ts">
  // Tags verwalten: Name und Farbe sind lokal, gespeichert wird auf dem
  // Server nur das Schlüsselwort an der Mail. Umbenennen ändert daher nichts
  // an bereits markierten Mails; Entfernen blendet den Tag nur aus.
  import Plus from "@lucide/svelte/icons/plus";
  import Trash2 from "@lucide/svelte/icons/trash-2";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import { CATEGORY_COLORS, DEFAULT_CATEGORIES, keywordFor } from "./categories";
  import { save, settings } from "./settings.svelte";

  let newName = $state("");
  let picking = $state<number | null>(null);

  function add() {
    const name = newName.trim();
    if (!name) return;
    const keyword = keywordFor(name, settings.categories.map((c) => c.keyword));
    const used = new Set(settings.categories.map((c) => c.color));
    const color = CATEGORY_COLORS.find((c) => !used.has(c)) ?? CATEGORY_COLORS[settings.categories.length % CATEGORY_COLORS.length];
    settings.categories = [...settings.categories, { keyword, name, color }];
    newName = "";
    save();
  }

  function remove(i: number) {
    settings.categories = settings.categories.filter((_, j) => j !== i);
    save();
  }

  function setColor(i: number, color: string) {
    settings.categories[i].color = color;
    picking = null;
    save();
  }

  function reset() {
    const own = settings.categories.filter((c) => !DEFAULT_CATEGORIES.some((d) => d.keyword === c.keyword));
    settings.categories = [...DEFAULT_CATEGORIES.map((c) => ({ ...c })), ...own];
    save();
  }
</script>

<section>
  <h4>Tags</h4>
  <p class="ct-note">Tags markieren Mails farbig. Sie werden auf dem IMAP-Server gespeichert und erscheinen so auf allen
    Geräten, die ersten fünf auch in Thunderbird. Name und Farbe gelten nur hier.</p>
  <ul class="ct-list">
    {#each settings.categories as c, i (c.keyword)}
      <li>
        <span class="ct-pick">
          <button class="ct-swatch" style:background={c.color} aria-label="Farbe von {c.name} ändern" title="Farbe ändern"
            aria-expanded={picking === i} onclick={() => (picking = picking === i ? null : i)}></button>
          {#if picking === i}
            <span class="ct-colors" role="listbox" aria-label="Farbe">
              {#each CATEGORY_COLORS as col (col)}
                <button role="option" aria-selected={col === c.color} class:sel={col === c.color} style:background={col}
                  aria-label={col} onclick={() => setColor(i, col)}></button>
              {/each}
              <label class="ct-custom" class:sel={!CATEGORY_COLORS.includes(c.color)} style:--c={c.color} title="Eigene Farbe wählen">
                <input type="color" value={c.color} aria-label="Eigene Farbe für {c.name}"
                  oninput={(e) => { settings.categories[i].color = e.currentTarget.value; }} onchange={(e) => setColor(i, e.currentTarget.value)} />
              </label>
            </span>
          {/if}
        </span>
        <input class="ct-name" bind:value={c.name} onchange={save} aria-label="Name des Tags" />
        <code class="ct-kw" title="Schlüsselwort auf dem Server">{c.keyword}</code>
        <button class="icon" onclick={() => remove(i)} aria-label="{c.name} entfernen" title="Entfernen (bereits markierte Mails behalten das Schlüsselwort)"><Trash2 size={16} /></button>
      </li>
    {/each}
  </ul>
  <form class="ct-add" onsubmit={(e) => { e.preventDefault(); add(); }}>
    <input bind:value={newName} placeholder="Neuer Tag, z. B. Projekt Müller" aria-label="Neuer Tag" maxlength="60" />
    <button type="submit" disabled={!newName.trim()}><Plus size={16} /> Hinzufügen</button>
    <button type="button" class="link" onclick={reset}><RotateCcw size={14} /> Standard-Tags wiederherstellen</button>
  </form>
</section>

<style>
  .ct-note { margin: 0 0 10px; font-size: var(--fs-md); color: var(--muted); max-width: 560px; }
  .ct-list { list-style: none; margin: 0 0 12px; padding: 0; display: flex; flex-direction: column; gap: 4px; max-width: 560px; }
  .ct-list li { display: flex; align-items: center; gap: 8px; }
  .ct-pick { position: relative; display: inline-flex; }
  .ct-swatch { width: 22px; height: 22px; border-radius: 50%; border: 2px solid var(--bg); box-shadow: 0 0 0 1px var(--border); padding: 0; }
  .ct-colors { position: absolute; z-index: 5; top: 28px; left: -6px; display: grid; grid-template-columns: repeat(5, 22px); gap: 6px;
    padding: 8px; background: var(--panel, var(--bg)); border: 1px solid var(--border); border-radius: var(--r-lg); box-shadow: var(--shadow-pop); }
  .ct-colors button { width: 22px; height: 22px; border-radius: 50%; border: 2px solid transparent; padding: 0; }
  .ct-colors button.sel { border-color: var(--text); }
  /* Eigene Farbe: Regenbogen-Kreis, das Farbfeld liegt unsichtbar darüber. */
  .ct-custom { position: relative; width: 22px; height: 22px; border-radius: 50%; border: 2px solid transparent; cursor: pointer;
    background: conic-gradient(#e81123, #ff8c00, #fff100, #16c60c, #0078d7, #886ce4, #e81123); }
  .ct-custom.sel { background: var(--c); border-color: var(--text); }
  .ct-custom input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; border: none; padding: 0; }
  .ct-name { flex: 1; min-width: 0; font: inherit; font-size: var(--fs-md); color: var(--text); background: var(--bg); padding: 5px 7px; border: 1px solid var(--border); border-radius: var(--r-sm); }
  .ct-kw { font-size: var(--fs-xs); color: var(--muted); min-width: 90px; }
  .ct-add { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; max-width: 560px; }
  .ct-add input { flex: 1; min-width: 200px; font: inherit; font-size: var(--fs-md); color: var(--text); background: var(--bg); padding: 6px 8px; border: 1px solid var(--border); border-radius: var(--r-sm); }
  .ct-add button { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: var(--r-sm); border: 1px solid var(--border); }
  .ct-add button:disabled { opacity: 0.55; cursor: default; }
  .ct-add .link { border: none; color: var(--accent); padding: 6px 4px; }
</style>
