import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

async function loadTypeScript(path) {
  const source = await readFile(new URL(path, import.meta.url), "utf8");
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
  });
  return import(`data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`);
}

const { SnapshotStore } = await loadTypeScript("../src/snapshot-store.ts");
const { isSnapshot } = await loadTypeScript("../src/snapshot-validation.ts");

function snapshot(revision, viewId) {
  return {
    revision, viewId, screen: "menu", selectedGame: null, selectedDifficulty: null,
    catalog: [], grid: null, session: null, dialog: null, storageStatus: "unavailable",
  };
}

test("older or duplicate responses cannot replace the current view", () => {
  const store = new SnapshotStore();
  const latest = snapshot("9007199254740994", "3");
  assert.equal(store.accept(latest), latest);
  assert.equal(store.accept(snapshot("9007199254740993", "2")), latest);
  assert.equal(store.accept(snapshot("9007199254740994", "1")), latest);
  assert.equal(store.accept(snapshot("9007199254740995", "4")).viewId, "4");
});

test("invalid revisions are rejected without changing the current snapshot", () => {
  const store = new SnapshotStore();
  const initial = snapshot("0", "1");
  store.accept(initial);
  for (const revision of ["", "-1", "1.5", "abc"]) {
    assert.throws(() => store.accept(snapshot(revision, "1")), /Invalid snapshot revision/);
    assert.equal(store.snapshot, initial);
  }
});

test("snapshot validation rejects unknown categories and malformed session data", () => {
  const initial = snapshot("0", "1");
  assert.equal(isSnapshot(initial), true);
  assert.equal(isSnapshot({ ...initial, storageStatus: "available" }), true);
  assert.equal(isSnapshot({ ...initial, storageStatus: "unknown" }), false);
  const session = {
    sessionId: "1", gameId: "snake", difficulty: "normal", phase: "running",
    outcome: null, score: 0, activeTicks: "0", bestScore: { kind: "unavailable" },
    scoreStorageStatus: "idle", cells: [{ x: 6, y: 12, kind: "snake_head" }],
    hud: { kind: "snake" },
  };
  assert.equal(isSnapshot({ ...initial, screen: "game", session }), true);
  assert.equal(isSnapshot({ ...initial, screen: "unknown" }), false);
  assert.equal(isSnapshot({ ...initial, session: { ...session, score: -1 } }), false);
  assert.equal(isSnapshot({ ...initial, session: { ...session, cells: [{ x: 1, y: 1, kind: "unknown" }] } }), false);
  assert.equal(isSnapshot({ ...initial, session: { ...session, hud: { kind: "unknown" } } }), false);
});
