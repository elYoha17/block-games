import type { Snapshot } from "./types.ts";

export class SnapshotStore {
  private current: Snapshot | null = null;

  get snapshot(): Snapshot | null {
    return this.current;
  }

  accept(snapshot: Snapshot): Snapshot {
    if (!/^\d+$/.test(snapshot.revision)) {
      throw new Error("Invalid snapshot revision");
    }
    if (this.current === null || BigInt(snapshot.revision) > BigInt(this.current.revision)) {
      this.current = snapshot;
    }
    return this.current;
  }
}
