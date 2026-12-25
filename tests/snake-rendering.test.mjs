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
