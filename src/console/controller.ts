import type { ConsoleClient } from "../tauri";
import type { Snapshot } from "../types";
import { KeyboardInput, keyForCode } from "./input";
import { RequestQueue } from "./queue";
import { UpdateScheduler } from "./scheduler";

export class ConsoleController {
  private readonly input = new KeyboardInput();
  private readonly queue: RequestQueue;
  private readonly scheduler: UpdateScheduler;
  private unsubscribe: (() => void) | null = null;
  private focused = false;
  private visible = false;

  private get windowUsable(): boolean { return this.focused && this.visible; }

  constructor(private readonly client: ConsoleClient, showError: () => void) {
    this.queue = new RequestQueue((request) => client.dispatch(request), (error) => {
      console.error("Console request failed", error);
      this.input.clear();
      this.scheduler.stop();
      showError();
    });
    this.scheduler = new UpdateScheduler((request) => this.queue.enqueue(request));
  }

  start(snapshot: Snapshot): void {
    if (this.unsubscribe) return;
    this.focused = document.hasFocus();
    this.visible = document.visibilityState !== "hidden";
    this.sync(snapshot);
    this.unsubscribe = this.client.subscribe((next) => this.sync(next));
    window.addEventListener("keydown", this.onKeyDown);
    window.addEventListener("keyup", this.onKeyUp);
    window.addEventListener("blur", this.onBlur);
    window.addEventListener("focus", this.onFocus);
    document.addEventListener("visibilitychange", this.onVisibility);
    this.publishWindowState();
  }

  stop(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
    window.removeEventListener("keydown", this.onKeyDown);
    window.removeEventListener("keyup", this.onKeyUp);
    window.removeEventListener("blur", this.onBlur);
    window.removeEventListener("focus", this.onFocus);
    document.removeEventListener("visibilitychange", this.onVisibility);
    this.input.reset();
    this.scheduler.stop();
  }

  private sync(snapshot: Snapshot): void {
    this.input.setView(snapshot.viewId);
    this.queue.setSnapshot(snapshot);
    if (this.queue.suspended || !this.windowUsable) this.scheduler.stop();
    else this.scheduler.update(snapshot);
  }

  private publishWindowState(): void {
    if (!this.windowUsable) {
      this.input.reset();
      this.scheduler.stop();
    }
    this.queue.enqueue({ kind: "window_state", focused: this.focused, visible: this.visible, layoutUsable: true });
  }

  private readonly onBlur = (): void => { this.focused = false; this.publishWindowState(); };
  private readonly onFocus = (): void => { this.focused = true; this.publishWindowState(); };
  private readonly onVisibility = (): void => {
    this.visible = document.visibilityState !== "hidden";
    this.focused = document.hasFocus();
    this.publishWindowState();
  };

  private readonly onKeyDown = (event: KeyboardEvent): void => {
    if (!this.windowUsable || !keyForCode(event.code) || event.ctrlKey || event.altKey || event.metaKey ||
      document.documentElement.classList.contains("is-starting")) return;
    event.preventDefault();
    const request = this.input.press(event.code, event.repeat);
    if (request) this.queue.enqueue(request);
  };

  private readonly onKeyUp = (event: KeyboardEvent): void => {
    const request = this.input.release(event.code);
    if (request) {
      event.preventDefault();
      this.queue.enqueue(request);
    }
  };
}
