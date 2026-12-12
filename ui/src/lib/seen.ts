// Gelesen-Status wie in Outlook mit „Als gelesen markieren, wenn die Auswahl wechselt“:
// Eine geöffnete Mail gilt erst als gelesen, wenn man eine andere Mail oder einen anderen
// Ordner wählt. So verschwindet sie beim Filter „Ungelesen“ nicht unter dem Mauszeiger.

/** Merkt sich die gerade geöffnete ungelesene Mail und markiert sie beim Wechsel. */
export class SeenOnLeave<T extends { seen: boolean }> {
  private pending: T | null = null;

  constructor(private readonly apply: (m: T) => void) {}

  /** Eine Mail wurde geöffnet: die vorige jetzt als gelesen markieren, diese vormerken. */
  open(m: T): void {
    if (this.pending === m) return;
    this.flush();
    if (!m.seen) this.pending = m;
  }

  /** Auswahl verlassen (andere Mail, anderer Ordner, Filter gewechselt): vorgemerkte Mail markieren. */
  flush(): void {
    const m = this.pending;
    this.pending = null;
    if (m && !m.seen) {
      m.seen = true;
      this.apply(m);
    }
  }

  /** Die vorgemerkte Mail wurde anderweitig erledigt (etwa gelöscht oder von Hand umgeschaltet). */
  forget(m?: T): void {
    if (!m || this.pending === m) this.pending = null;
  }
}
