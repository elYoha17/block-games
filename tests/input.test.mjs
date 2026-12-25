import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

async function loadModule(path, dependencies = {}) {
  const source = await readFile(new URL(path, import.meta.url), "utf8");
  let { outputText } = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
  });
  for (const [name, url] of Object.entries(dependencies)) {
    outputText = outputText.replaceAll(`"${name}"`, `"${url}"`);
  }
  const url = `data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`;
  return { url, exports: await import(url) };
}

const inputModule = await loadModule("../src/console/input.ts");
const queueModule = await loadModule("../src/console/queue.ts");
const schedulerModule = await loadModule("../src/console/scheduler.ts");
const { ConsoleController } = (await loadModule("../src/console/controller.ts", {
  "./input": inputModule.url, "./queue": queueModule.url, "./scheduler": schedulerModule.url,
})).exports;
const { KeyboardInput, keyForCode } = inputModule.exports;
const { RequestQueue } = queueModule.exports;
const { UpdateScheduler, UPDATE_INTERVAL_MS } = schedulerModule.exports;

const flush = () => new Promise((resolve) => setImmediate(resolve));
const snapshot = (viewId = "1", phase = null, sessionId = "s1") => ({
  viewId, screen: phase ? "game" : "menu", dialog: null,
  session: phase ? { sessionId, phase } : null,
});
const down = (viewId = "1", key = "enter") => ({ kind: "key_down", key, viewId });
const advance = (viewId = "1", sessionId = "s1") => ({ kind: "advance", viewId, sessionId });

test("physical keys distinguish presses, repeats, releases and view changes", () => {
  assert.equal(keyForCode("ArrowLeft"), "left");
  assert.equal(keyForCode("KeyP"), "pause");
  assert.equal(keyForCode("KeyR"), "retry");
  assert.equal(keyForCode("toString"), undefined);
  const input = new KeyboardInput();
  input.setView("1");
  assert.deepEqual(input.press("Enter", false), down());
  assert.equal(input.press("Enter", true), null);
  assert.equal(input.press("Enter", false), null);
  input.setView("2");
  assert.equal(input.press("Enter", false), null);
  assert.deepEqual(input.release("Enter"), { kind: "key_up", key: "enter", viewId: "1" });
  assert.deepEqual(input.press("Enter", false), down("2"));
  assert.deepEqual(input.release("Enter"), { kind: "key_up", key: "enter", viewId: "2" });
  assert.equal(input.release("Enter"), null);
});

test("requests are serialized, advances coalesced and stale commands discarded", async () => {
  const sent = [];
  const completions = [];
  let active = 0;
  let maximum = 0;
  const queue = new RequestQueue((request) => {
    sent.push(request);
    maximum = Math.max(maximum, ++active);
    return new Promise((resolve) => completions.push(() => { active--; resolve(); }));
  }, assert.fail);
  queue.setSnapshot(snapshot("1", "running"));
  queue.enqueue(advance());
  queue.enqueue(advance());
  queue.enqueue(down());
  queue.enqueue(advance());
  assert.equal(sent.length, 1);
  queue.setSnapshot(snapshot("2", "running"));
  queue.enqueue(advance("2"));
  completions.shift()();
  await flush();
  assert.equal(sent.length, 1);
  queue.enqueue(advance("2"));
  assert.deepEqual(sent[1], advance("2"));
  completions.shift()();
  await flush();
  assert.equal(maximum, 1);
  assert.equal(sent.length, 2);
});

test("transport errors suspend without replaying queued input", async () => {
  const sent = [];
  const errors = [];
  let rejectFirst;
  const queue = new RequestQueue((request) => {
    sent.push(request);
    if (sent.length === 1) return new Promise((_, reject) => { rejectFirst = reject; });
    return Promise.resolve();
  }, (error) => errors.push(error));
  queue.setSnapshot(snapshot());
  queue.enqueue(down());
  queue.enqueue(down("1", "down"));
  rejectFirst(new Error("IPC unavailable"));
  await flush();
  assert.deepEqual(sent, [down(), { kind: "suspend_input" }]);
  assert.equal(errors.length, 1);
  assert.equal(queue.suspended, false);
});

test("a waiting advance is coalesced and removed when the session pauses", async () => {
  const sent = [];
  let complete;
  const queue = new RequestQueue((request) => {
    sent.push(request);
    return new Promise((resolve) => { complete = resolve; });
  }, assert.fail);
  queue.setSnapshot(snapshot("1", "running"));
  queue.enqueue(down());
  queue.enqueue(advance());
  queue.enqueue(advance());
  queue.setSnapshot(snapshot("2", "paused"));
  complete();
  await flush();
  assert.deepEqual(sent, [down()]);
});

test("overflow clears pending commands and prioritizes suspension", async () => {
  const sent = [];
  const errors = [];
  let complete;
  const queue = new RequestQueue((request) => {
    sent.push(request);
    if (sent.length === 1) return new Promise((resolve) => { complete = resolve; });
    return Promise.resolve();
  }, (error) => errors.push(error));
  queue.setSnapshot(snapshot());
  for (let i = 0; i < 40; i++) queue.enqueue(down());
  assert.equal(queue.suspended, true);
  complete();
  await flush();
  assert.deepEqual(sent, [down(), { kind: "suspend_input" }]);
  assert.equal(errors.length, 1);
});

test("the scheduler runs only for an admissible running session", () => {
  const timers = new Map();
  const requests = [];
  let id = 0;
  const scheduler = new UpdateScheduler((request) => requests.push(request), (callback, delay) => {
    assert.equal(delay, UPDATE_INTERVAL_MS);
    timers.set(++id, callback);
    return id;
  }, (timer) => timers.delete(timer));
  for (const phase of [null, "waiting", "paused", "finished"]) scheduler.update(snapshot("1", phase));
  assert.equal(timers.size, 0);
  scheduler.update(snapshot("1", "running"));
  const oldCallback = timers.get(id);
  oldCallback();
  assert.deepEqual(requests, [advance()]);
  scheduler.update(snapshot("1", "running"));
  assert.equal(timers.size, 1);
  scheduler.update({ ...snapshot("2", "running"), dialog: { kind: "abandon" } });
  assert.equal(timers.size, 0);
  oldCallback();
  assert.equal(requests.length, 1);
});

test("C17: holding Enter cannot confirm the selector, and mouse events do nothing", async () => {
  const original = { window: globalThis.window, document: globalThis.document };
  const handlers = new Map();
  const sent = [];
  let listener;
  let current = snapshot();
  const client = {
    subscribe(callback) { listener = callback; return () => { listener = null; }; },
    async dispatch(request) {
      sent.push(request);
      if (request.kind === "key_down" && request.key === "enter") {
        current = { ...snapshot(String(Number(current.viewId) + 1)), screen:
          current.screen === "menu" ? "difficulty_select" : "game" };
        listener?.(current);
      }
      return current;
    },
  };
  try {
    globalThis.window = {
      addEventListener(name, fn) { handlers.set(name, fn); },
      removeEventListener(name) { handlers.delete(name); },
    };
    globalThis.document = {
      documentElement: { classList: { contains: () => false } },
      hasFocus: () => true, visibilityState: "visible",
      addEventListener(name, fn) { handlers.set(name, fn); },
      removeEventListener(name) { handlers.delete(name); },
    };
    const controller = new ConsoleController(client, assert.fail);
    controller.start(current);
    const event = (repeat = false) => ({ code: "Enter", repeat, preventDefault() {} });
    handlers.get("keydown")(event());
    await flush();
    handlers.get("keydown")(event(true));
    handlers.get("keydown")(event());
    await flush();
    assert.equal(current.screen, "difficulty_select");
    assert.equal(sent.filter((request) => request.kind === "key_down").length, 1);
    assert.equal(handlers.has("click"), false);
    assert.equal(handlers.has("mouseover"), false);
    handlers.get("keyup")(event());
    await flush();
    handlers.get("keydown")(event());
    await flush();
    assert.equal(current.screen, "game");
    controller.stop();
    assert.equal(handlers.size, 0);
  } finally {
    Object.assign(globalThis, original);
  }
});

test("C10: focus loss clears held input and does not resume automatically", async () => {
  const original = { window: globalThis.window, document: globalThis.document };
  const handlers = new Map();
  const sent = [];
  let focused = true;
  let current = snapshot();
  const client = {
    subscribe() { return () => {}; },
    async dispatch(request) { sent.push(request); return current; },
  };
  try {
    globalThis.window = {
      addEventListener(name, fn) { handlers.set(name, fn); },
      removeEventListener(name) { handlers.delete(name); },
    };
    globalThis.document = {
      documentElement: { classList: { contains: () => false } },
      hasFocus: () => focused, visibilityState: "visible",
      addEventListener(name, fn) { handlers.set(name, fn); },
      removeEventListener(name) { handlers.delete(name); },
    };
    const controller = new ConsoleController(client, assert.fail);
    controller.start(current);
    await flush();
    const arrow = (repeat = false) => ({ code: "ArrowUp", repeat, preventDefault() {} });
    handlers.get("keydown")(arrow());
    await flush();
    focused = false;
    handlers.get("blur")();
    await flush();
    assert.deepEqual(sent.at(-1), { kind: "window_state", focused: false, visible: true, layoutUsable: true });
    const before = sent.length;
    handlers.get("keydown")(arrow());
    handlers.get("keyup")(arrow());
    await flush();
    assert.equal(sent.length, before);
    focused = true;
    handlers.get("focus")();
    await flush();
    assert.deepEqual(sent.at(-1), { kind: "window_state", focused: true, visible: true, layoutUsable: true });
    handlers.get("keydown")(arrow(true));
    handlers.get("keydown")(arrow());
    await flush();
    assert.equal(sent.at(-1).kind, "key_down");
    controller.stop();
    assert.equal(handlers.size, 0);
  } finally {
    Object.assign(globalThis, original);
  }
});

test("focus loss discards queued gameplay input before suspension", async () => {
  const sent = [];
  const completions = [];
  const queue = new RequestQueue((request) => {
    sent.push(request);
    return new Promise((resolve) => completions.push(resolve));
  }, assert.fail);
  queue.setSnapshot(snapshot("1", "running"));
  queue.enqueue(advance());
  queue.enqueue(down("1", "up"));
  queue.enqueue({ kind: "window_state", focused: false, visible: true, layoutUsable: true });
  queue.enqueue({ kind: "window_state", focused: true, visible: true, layoutUsable: true });
  completions.shift()();
  await flush();
  assert.equal(sent[1].focused, false);
  completions.shift()();
  await flush();
  assert.equal(sent[2].focused, true);
  completions.shift()();
  await flush();
  assert.equal(sent.length, 3);
});
