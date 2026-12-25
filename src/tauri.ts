import { invoke } from "@tauri-apps/api/core";
import { SnapshotStore } from "./snapshot-store";
import { isSnapshot } from "./snapshot-validation";
import type { Request, Snapshot } from "./types";

export class ConsoleClient {
  private readonly store = new SnapshotStore();

  get snapshot(): Snapshot | null {
    return this.store.snapshot;
  }

  async getSnapshot(): Promise<Snapshot> {
    return this.receive(await invoke<unknown>("get_snapshot"));
  }

  async dispatch(request: Request): Promise<Snapshot> {
    return this.receive(await invoke<unknown>("dispatch", { request }));
  }

  private receive(value: unknown): Snapshot {
    if (!isSnapshot(value)) throw new Error("Invalid console snapshot");
    return this.store.accept(value);
  }
}

export const consoleClient = new ConsoleClient();
