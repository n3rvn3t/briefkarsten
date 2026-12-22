// Kurzhinweise im Aussehen der App. Das `title` eines Elements zeichnet sonst das
// Betriebssystem. Alle Stellen behalten ihr `title`; solange die Maus darauf steht, wird es
// beiseitegelegt und als eigenes Kärtchen gezeigt.

const DELAY = 450;
/** Kurz nach einem Hinweis erscheint der nächste ohne Wartezeit (Fahren über eine Knopfleiste). */
const WARM = 400;

/** Lage des Kärtchens: mittig unter dem Element, ohne Platz darüber, immer im Fenster. */
export function place(
  el: { left: number; top: number; bottom: number; width: number },
  tip: { width: number; height: number },
  view: { width: number; height: number },
): { left: number; top: number } {
  const left = Math.max(6, Math.min(el.left + el.width / 2 - tip.width / 2, view.width - tip.width - 6));
  const below = el.bottom + 7;
  const top = below + tip.height + 6 <= view.height ? below : Math.max(6, el.top - 7 - tip.height);
  return { left, top };
}

/** Wiederholt der Hinweis nur, was vollständig zu lesen ist? Dann entfällt er. */
export function redundant(tip: string, text: string, cut: boolean): boolean {
  const norm = (s: string) => s.replace(/\s+/g, " ").trim();
  return !cut && norm(tip) === norm(text);
}

export function installTooltips() {
  const box = document.createElement("div");
  box.className = "tip";
  box.setAttribute("aria-hidden", "true");
  document.body.appendChild(box);

  let owner: HTMLElement | null = null;
  let text = "";
  let timer: ReturnType<typeof setTimeout> | undefined;
  let closedAt = 0;

  // Ändert sich der Hinweis, während die Maus darauf steht, den neuen übernehmen.
  const watch = new MutationObserver(() => {
    const t = owner?.getAttribute("title");
    if (!owner || !t) return;
    text = t;
    owner.removeAttribute("title");
    if (box.classList.contains("on")) show();
  });

  function show() {
    if (!owner?.isConnected || !text) return leave();
    const cut = [owner, ...owner.querySelectorAll<HTMLElement>("*")].some((n) => n.scrollWidth > n.clientWidth + 1 && n.clientWidth > 0);
    if (redundant(text, owner.innerText ?? "", cut)) return;
    box.textContent = text;
    const p = place(owner.getBoundingClientRect(), { width: box.offsetWidth, height: box.offsetHeight }, { width: innerWidth, height: innerHeight });
    box.style.left = `${p.left}px`;
    box.style.top = `${p.top}px`;
    box.classList.add("on");
  }

  function leave() {
    clearTimeout(timer);
    if (box.classList.contains("on")) closedAt = Date.now();
    box.classList.remove("on");
    watch.disconnect();
    if (owner && text && !owner.hasAttribute("title")) owner.setAttribute("title", text);
    owner = null;
    text = "";
  }

  document.addEventListener("mouseover", (e) => {
    const target = e.target as Element | null;
    // Innerhalb desselben Elements ohne eigenen Hinweis dazwischen: nichts zu tun.
    const el = target?.closest?.<HTMLElement>("[title]") ?? null;
    if (owner && owner.contains(target) && (!el || !owner.contains(el))) return;
    leave();
    if (!el || !el.title) return;
    owner = el;
    text = el.title;
    el.removeAttribute("title");
    watch.observe(el, { attributes: true, attributeFilter: ["title"] });
    timer = setTimeout(show, Date.now() - closedAt < WARM ? 60 : DELAY);
  }, true);
  document.addEventListener("mouseout", (e) => { if (!e.relatedTarget) leave(); }, true);
  // Nach einem Klick, beim Scrollen, Tippen oder Fensterwechsel stört das Kärtchen nur.
  const quiet = () => { clearTimeout(timer); box.classList.remove("on"); };
  for (const type of ["mousedown", "wheel", "keydown", "dragstart"]) document.addEventListener(type, quiet, { capture: true, passive: true });
  window.addEventListener("blur", leave);
}
