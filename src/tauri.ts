import { invoke } from "@tauri-apps/api/core";
import { SnapshotStore } from "./snapshot-store";
import { isSnapshot } from "./snapshot-validation";
import type { Request, Snapshot } from "./types";

export class ConsoleClient {
  private readonly store = new SnapshotStore();
  private readonly listeners = new Set<(snapshot: Snapshot) => void>();

  get snapshot(): Snapshot | null {
    return this.store.snapshot;
  }

  subscribe(listener: (snapshot: Snapshot) => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  async getSnapshot(): Promise<Snapshot> {
    return this.receive(await invoke<unknown>("get_snapshot"));
  }

  async dispatch(request: Request): Promise<Snapshot> {
    return this.receive(await invoke<unknown>("dispatch", { request }));
  }

  private receive(value: unknown): Snapshot {
    if (!isSnapshot(value)) throw new Error("Invalid console snapshot");
    const previous = this.store.snapshot;
    const current = this.store.accept(value);
    if (current !== previous) {
      for (const listener of this.listeners) listener(current);
    }
    return current;
  }
}

export const consoleClient = new ConsoleClient();
