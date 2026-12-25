import type { Key, Request } from "../types";

const keys: Readonly<Record<string, Key>> = {
  ArrowUp: "up", ArrowRight: "right", ArrowDown: "down", ArrowLeft: "left",
  Enter: "enter", Space: "space", KeyP: "pause", Escape: "escape", KeyR: "retry",
};

export function keyForCode(code: string): Key | undefined {
  return Object.prototype.hasOwnProperty.call(keys, code) ? keys[code] : undefined;
}

export class KeyboardInput {
  private viewId: string | null = null;
  private readonly pressed = new Map<string, Key>();
  private readonly blocked = new Map<string, { key: Key; viewId: string }>();

  setView(viewId: string): void {
    if (this.viewId === viewId) return;
    this.clear();
    this.viewId = viewId;
  }

  clear(): void {
    // A held key must be released before it can act in the next view.
    if (this.viewId) {
      for (const [code, key] of this.pressed) this.blocked.set(code, { key, viewId: this.viewId });
    }
    this.pressed.clear();
  }

  reset(): void {
    this.pressed.clear();
    this.blocked.clear();
  }

  press(code: string, repeat: boolean): Request | null {
    const key = keyForCode(code);
    if (!key || !this.viewId || repeat || this.pressed.has(code) || this.blocked.has(code)) return null;
    this.pressed.set(code, key);
    return { kind: "key_down", key, viewId: this.viewId };
  }

  release(code: string): Request | null {
    const blocked = this.blocked.get(code);
    if (blocked) {
      this.blocked.delete(code);
      return { kind: "key_up", ...blocked };
    }
    const key = this.pressed.get(code);
    this.pressed.delete(code);
    return key && this.viewId ? { kind: "key_up", key, viewId: this.viewId } : null;
  }
}
