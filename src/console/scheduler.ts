import type { Request, Snapshot } from "../types";

export const UPDATE_INTERVAL_MS = 25;
type Advance = Extract<Request, { kind: "advance" }>;

export class UpdateScheduler {
  private timer: number | null = null;
  private current: Advance | null = null;

  constructor(
    private readonly request: (request: Advance) => void,
    private readonly startTimer: (callback: () => void, delay: number) => number =
      (callback, delay) => window.setInterval(callback, delay),
    private readonly clearTimer: (timer: number) => void = (timer) => window.clearInterval(timer),
  ) {}

  update(snapshot: Snapshot): void {
    const session = snapshot.session;
    if (!session || session.phase !== "running" || snapshot.dialog) {
      this.stop();
      return;
    }
    if (this.current?.sessionId === session.sessionId && this.current.viewId === snapshot.viewId) return;
    this.stop();
    const current: Advance = { kind: "advance", sessionId: session.sessionId, viewId: snapshot.viewId };
    this.current = current;
    this.timer = this.startTimer(() => {
      if (this.current === current) this.request(current);
    }, UPDATE_INTERVAL_MS);
  }

  stop(): void {
    this.current = null;
    if (this.timer !== null) this.clearTimer(this.timer);
    this.timer = null;
  }
}
