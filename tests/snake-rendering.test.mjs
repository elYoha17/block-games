import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

async function loadModule(path) {
  const source = await readFile(new URL(path, import.meta.url), "utf8");
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
  });
  return import(`data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`);
}

const { renderHud } = await loadModule("../src/rendering/hud.ts");
const { renderScreen } = await loadModule("../src/rendering/screens.ts");

test("Snake HUD preserves the full score and places results outside the board", () => {
  const elements = new Map();
  const makeElement = () => ({
    textContent: "", hidden: false, dataset: {}, children: [],
    setAttribute() {},
    replaceChildren(...children) { this.children = children; },
  });
  globalThis.document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, makeElement());
      return elements.get(id);
    },
    createElement: makeElement,
  };
  try {
    const snapshot = {
      screen: "game", selectedGame: "snake", selectedDifficulty: null,
      catalog: [{ gameId: "snake", label: "SNAKE", difficulties: [] }],
      session: { phase: "finished", outcome: "lost", score: 1234567, scoreStorageStatus: "failed", difficulty: "normal" },
    };
    renderHud(snapshot);
    renderScreen(snapshot);
    assert.equal(elements.get("score").textContent, "1234567");
    assert.equal(elements.get("phase").textContent, "TERMINÉ");
    assert.deepEqual(elements.get("commands").children.map(item => item.textContent), ["Entrée / Espace Rejouer", "Échap Menu", "R Réessayer"]);
    assert.equal(elements.get("screen-content").hidden, true);
    assert.equal(elements.get("game-status").hidden, false);
    assert.deepEqual(elements.get("game-status").children.map(item => item.textContent), ["Défaite", "Score final · 1234567", "Enregistrement du record impossible"]);
    renderScreen({ ...snapshot, screen: "menu", session: null });
    assert.equal(elements.get("game-status").hidden, true);
    assert.equal(elements.get("screen-content").hidden, false);
  } finally {
    delete globalThis.document;
  }
});

test("HUD displays each selected difficulty without technical cadence", () => {
  const elements = new Map();
  globalThis.document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, { hidden: false, textContent: "", replaceChildren() {} });
      return elements.get(id);
    },
    createElement() { return { textContent: "" }; },
  };
  try {
    const base = { screen: "difficulty_select", selectedGame: "snake", catalog: [{ gameId: "snake", difficulties: [] }], session: null };
    for (const [difficulty, label] of [["easy", "Facile"], ["normal", "Normal"], ["hard", "Difficile"]]) {
      renderHud({ ...base, selectedDifficulty: difficulty });
      assert.equal(elements.get("difficulty").textContent, label);
      assert.equal(elements.get("difficulty-row").hidden, false);
      renderHud({ ...base, screen: "game", selectedDifficulty: null, session: { difficulty, phase: "waiting", score: 0 } });
      assert.equal(elements.get("difficulty").textContent, label);
    }
    renderHud({ ...base, screen: "menu", selectedDifficulty: null });
    assert.equal(elements.get("difficulty-row").hidden, true);
  } finally {
    delete globalThis.document;
  }
});

test("abandon confirmation updates the selected option in the right panel", () => {
  const elements = new Map();
  const makeElement = () => ({
    dataset: {}, children: [], attributes: {}, hidden: false,
    setAttribute(key, value) { this.attributes[key] = value; },
    replaceChildren(...children) { this.children = children; },
  });
  globalThis.document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, makeElement());
      return elements.get(id);
    },
    createElement: makeElement,
  };
  try {
    const state = { screen: "game", dialog: { kind: "abandon", choice: "no" } };
    for (const [choice, selectedIndex] of [["no", 1], ["yes", 2], ["no", 1]]) {
      renderScreen({ ...state, dialog: { ...state.dialog, choice } });
      const options = elements.get("game-status").children;
      assert.equal(elements.get("screen-content").hidden, true);
      assert.equal(elements.get("game-status").hidden, false);
      assert.deepEqual(options.slice(1).map(item => item.textContent), ["Non", "Oui"]);
      assert.equal(options[selectedIndex].className, "dialog-option selected");
      assert.equal(options[selectedIndex].attributes["aria-current"], "true");
      assert.equal(options[selectedIndex === 1 ? 2 : 1].className, "dialog-option");
    }
  } finally {
    delete globalThis.document;
  }
});
