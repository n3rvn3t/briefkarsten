/** Hängt ein Element ans Ende der Seite, damit es über allem liegt und nirgends abgeschnitten wird. */
export function portal(node: HTMLElement) {
  document.body.appendChild(node);
  return { destroy: () => node.remove() };
}
