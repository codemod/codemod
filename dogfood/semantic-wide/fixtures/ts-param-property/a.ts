export class Box {
  private other?: Box;

  constructor(private parent?: Box, public peer: Box | null = null) {}

  get(): number {
    if (this.parent) {
      return this.parent.get();
    }
    if (this.peer) {
      this.peer.get();
    }
    return this.other ? this.other.get() : 0;
  }
}
