/**
 * Undo and redo as whole snapshots. Controls change the theme directly; a
 * burst of changes (one slider drag, one typed word) becomes one step.
 */
export class History {
  private past: string[] = [];
  private future: string[] = [];
  constructor(private now: string, private limit = 200) {}

  /** Records the state after a change. False when nothing changed. */
  commit(state: string): boolean {
    if (state === this.now) return false;
    this.past.push(this.now);
    if (this.past.length > this.limit) this.past.shift();
    this.future = [];
    this.now = state;
    return true;
  }
  undo(): string | null {
    const prev = this.past.pop();
    if (prev === undefined) return null;
    this.future.push(this.now);
    return (this.now = prev);
  }
  redo(): string | null {
    const next = this.future.pop();
    if (next === undefined) return null;
    this.past.push(this.now);
    return (this.now = next);
  }
  get canUndo() { return this.past.length > 0; }
  get canRedo() { return this.future.length > 0; }
}
