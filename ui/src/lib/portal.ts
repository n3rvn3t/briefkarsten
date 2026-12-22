/** Hängt ein Element ans Ende der Seite, damit es über allem liegt und nirgends abgeschnitten wird. */
export function portal(node: HTMLElement) {
  document.body.appendChild(node);
  return { destroy: () => node.remove() };
}

/** Lage eines schwebenden Fensters: unter dem Knopf, bei wenig Platz darüber, immer im Fenster. */
export function placeNear(anchor: DOMRect, width: number, height: number, vw = window.innerWidth, vh = window.innerHeight) {
  const below = vh - anchor.bottom - 12;
  const top = height <= below || below >= anchor.top ? anchor.bottom + 6 : anchor.top - 6 - height;
  return {
    left: Math.max(8, Math.min(anchor.left, vw - width - 8)),
    top: Math.max(8, Math.min(top, vh - height - 8)),
  };
}

/** Liegt das Ziel in einer schwebenden Auswahl (Datum, Farbe, Liste)? Die hängt am Ende der Seite,
 *  gehört aber zu dem Fenster, aus dem sie geöffnet wurde. */
export const inFloating = (t: EventTarget | null) => !!(t as Element | null)?.closest?.(".floatpop, .selectlist, .fmtfloat");

/** Lage der schwebenden Formatierungsleiste: über der Markierung, ohne Platz darüber darunter. */
export function placeAbove(sel: { left: number; right: number; top: number; bottom: number }, width: number, height: number, vw = window.innerWidth, vh = window.innerHeight) {
  const above = sel.top - height - 8;
  return {
    left: Math.max(8, Math.min((sel.left + sel.right) / 2 - width / 2, vw - width - 8)),
    top: above >= 8 ? above : Math.max(8, Math.min(sel.bottom + 8, vh - height - 8)),
  };
}
