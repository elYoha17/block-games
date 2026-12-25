import type { Request, Snapshot } from "../types";

const MAX_PENDING_REQUESTS = 32;

export class RequestQueue {
  private readonly pending: Request[] = [];
  private inFlight: Request | null = null;
  private snapshot: Snapshot | null = null;
  private draining = false;
  private needsSuspend = false;
  private stopped = false;

  constructor(
    private readonly send: (request: Request) => Promise<unknown>,
    private readonly onError: (error: unknown) => void,
  ) {}

  get suspended(): boolean { return this.stopped; }

  setSnapshot(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    for (let i = this.pending.length - 1; i >= 0; i--) {
      if (!this.applicable(this.pending[i])) this.pending.splice(i, 1);
    }
  }

  enqueue(request: Request): void {
    if (this.stopped || !this.applicable(request)) return;
    if (request.kind === "window_state" && (!request.focused || !request.visible || !request.layoutUsable)) {
      // The server clears held keys on suspension. Discard unsent gameplay input.
      this.pending.length = 0;
    }
    if (request.kind === "advance" &&
      [this.inFlight, ...this.pending].some((item) => item?.kind === "advance")) return;
    if (this.pending.length >= MAX_PENDING_REQUESTS) {
      this.fail(new Error("Console request queue overflow"));
      return;
    }
    this.pending.push(request);
    void this.drain();
  }

  private applicable(request: Request): boolean {
    // Releases can clear a key held in an earlier view without acting on this view.
    if (request.kind === "key_up") return true;
    if (request.kind === "key_down") {
      return request.viewId === this.snapshot?.viewId;
    }
    if (request.kind === "advance") {
      return request.viewId === this.snapshot?.viewId &&
        request.sessionId === this.snapshot?.session?.sessionId &&
        this.snapshot.session.phase === "running" && !this.snapshot.dialog;
    }
    return true;
  }

  private fail(error: unknown): void {
    this.pending.length = 0;
    this.stopped = true;
    this.needsSuspend = true;
    this.onError(error);
    void this.drain();
  }

  private async drain(): Promise<void> {
    if (this.draining) return;
    this.draining = true;
    try {
      while (this.needsSuspend || this.pending.length) {
        const suspending = this.needsSuspend;
        const request: Request = suspending ? { kind: "suspend_input" } : this.pending.shift()!;
        this.needsSuspend = false;
        if (!suspending && !this.applicable(request)) continue;
        this.inFlight = request;
        try {
          await this.send(request);
          if (suspending) this.stopped = false;
        } catch (error: unknown) {
          if (suspending) {
            this.onError(error);
          } else if (!this.stopped) {
            this.fail(error);
          }
        } finally {
          this.inFlight = null;
        }
      }
    } finally {
      this.draining = false;
    }
  }
}
