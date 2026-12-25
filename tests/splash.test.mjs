import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

const source = await readFile(new URL("../src/splash.ts", import.meta.url), "utf8");
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
});
const { revealConsole, startSplash, MINIMUM_SPLASH_MS } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`
);

test("the splash reveals the console immediately and cleans up after the crossfade", () => {
  const original = Object.fromEntries(
    ["document", "window", "requestAnimationFrame", "matchMedia"].map((key) => [key, globalThis[key]]),
  );
  const classes = new Set(["is-starting"]);
  const frames = [];
  const timers = [];
  let removed = false;
  let onTransition;
  const consoleElement = { inert: true };
  const splash = {
    remove() { removed = true; },
    addEventListener(name, callback) { assert.equal(name, "transitionend"); onTransition = callback; },
  };
  try {
    globalThis.document = {
      documentElement: { classList: {
        contains: (name) => classes.has(name),
        add: (name) => classes.add(name),
        remove: (...names) => names.forEach((name) => classes.delete(name)),
      } },
      getElementById: () => splash,
      querySelector: () => consoleElement,
    };
    globalThis.window = { setTimeout: (callback, delay) => timers.push({ callback, delay }) };
    globalThis.requestAnimationFrame = (callback) => frames.push(callback);
    globalThis.matchMedia = () => ({ matches: false });
    revealConsole();
    frames.shift()();
    frames.shift()();
    assert.equal(consoleElement.inert, false);
    assert.equal(classes.has("is-revealing"), true);
    assert.equal(removed, false);
    assert.equal(timers[0].delay, 350);
    onTransition();
    assert.equal(removed, true);
    assert.equal(classes.size, 0);
  } finally {
    Object.assign(globalThis, original);
  }
});

test("both layers use a 300 ms transition", async () => {
  const css = await readFile(new URL("../src/styles.css", import.meta.url), "utf8");
  assert.equal((css.match(/transition: opacity 300ms ease-in-out/g) ?? []).length, 2);
});

test("loading and the two-second minimum run concurrently", async () => {
  const original = { document: globalThis.document, window: globalThis.window };
  try {
    for (const first of ["load", "timer"]) {
      let timer;
      let finishLoad;
      let started = false;
      let revealed = false;
      globalThis.window = { setTimeout(callback, delay) {
        assert.equal(delay, MINIMUM_SPLASH_MS);
        assert.equal(delay, 2000);
        timer = callback;
      } };
      globalThis.document = {
        documentElement: { classList: { contains: () => false } },
        getElementById: () => { revealed = true; return null; },
        querySelector: () => null,
      };
      const loading = new Promise((resolve) => { finishLoad = resolve; });
      const startup = startSplash(() => { started = true; return loading; });
      assert.equal(started, true);
      if (first === "load") finishLoad();
      else timer();
      await Promise.resolve();
      assert.equal(revealed, false);
      if (first === "load") timer();
      else finishLoad();
      await startup;
      assert.equal(revealed, true);
    }
  } finally {
    Object.assign(globalThis, original);
  }
});
