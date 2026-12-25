import assert from "node:assert/strict";
import test from "node:test";
import { loadTypeScript as loadModule } from "./load-typescript.mjs";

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

test("records follow the selected game, difficulty and active session", () => {
  const elements = new Map();
  globalThis.document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, { hidden: false, textContent: "", replaceChildren() {} });
      return elements.get(id);
    },
    createElement() { return { textContent: "" }; },
  };
  try {
    const catalog = [
      { gameId: "snake", label: "SNAKE", bestScore: { kind: "known", score: 100 }, bestDifficulty: "hard",
        difficulties: [
          { difficulty: "easy", label: "FACILE", bestScore: { kind: "known", score: 0 } },
          { difficulty: "normal", label: "NORMAL", bestScore: { kind: "missing" } },
          { difficulty: "hard", label: "DIFFICILE", bestScore: { kind: "known", score: 100 } },
        ] },
      { gameId: "tank", label: "TANK", bestScore: { kind: "unavailable" }, bestDifficulty: null, difficulties: [] },
    ];
    const base = { screen: "menu", selectedGame: "snake", selectedDifficulty: null, catalog, session: null };
    renderHud(base);
    assert.equal(elements.get("score").textContent, "-");
    assert.equal(elements.get("record").textContent, "000100 · DIFFICILE");
    assert.equal(elements.get("record-row").hidden, true);
    assert.equal(elements.get("menu-records-row").hidden, false);
    assert.equal(elements.get("menu-record-easy").textContent, "-");
    assert.equal(elements.get("menu-record-normal").textContent, "-");
    assert.equal(elements.get("menu-record-hard").textContent, "000100");
    renderHud({ ...base, selectedGame: "tank", catalog: [catalog[0], {
      gameId: "tank", label: "TANK", bestScore: { kind: "known", score: 42 }, bestDifficulty: "normal",
      difficulties: [
        { difficulty: "easy", bestScore: { kind: "known", score: 12 } },
        { difficulty: "normal", bestScore: { kind: "known", score: 42 } },
        { difficulty: "hard", bestScore: { kind: "missing" } },
      ],
    }] });
    assert.equal(elements.get("menu-record-easy").textContent, "000012");
    assert.equal(elements.get("menu-record-normal").textContent, "000042");
    assert.equal(elements.get("menu-record-hard").textContent, "-");
    renderHud({ ...base, catalog: [{ ...catalog[0], bestScore: { kind: "known", score: 0 }, bestDifficulty: "easy" }] });
    assert.equal(elements.get("record").textContent, "-");
    renderHud({ ...base, screen: "game", session: { gameId: "snake", difficulty: "easy", score: 0, phase: "waiting" } });
    assert.equal(elements.get("score").textContent, "-");
    assert.equal(elements.get("record-row").hidden, false);
    assert.equal(elements.get("menu-records-row").hidden, true);
    renderHud({ ...base, selectedGame: "tank" });
    assert.equal(elements.get("record").textContent, "Records indisponibles");
    for (const [difficulty, expected] of [["easy", "-"], ["normal", "-"], ["hard", "000100"]]) {
      renderHud({ ...base, screen: "difficulty_select", selectedDifficulty: difficulty });
      assert.equal(elements.get("record").textContent, expected);
      renderHud({ ...base, screen: "game", selectedGame: "tank", session: {
        gameId: "snake", difficulty, score: 7, phase: "running",
        bestScore: catalog[0].difficulties.find(level => level.difficulty === difficulty).bestScore,
      } });
      assert.equal(elements.get("game-name").textContent, "SNAKE");
      assert.equal(elements.get("score").textContent, "000007");
      assert.equal(elements.get("record").textContent, expected);
    }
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

test("storage recovery is offered only outside active play", () => {
  const elements = new Map();
  globalThis.document = {
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, {
        hidden: false, textContent: "", children: [],
        replaceChildren(...children) { this.children = children; },
      });
      return elements.get(id);
    },
    createElement() { return { textContent: "" }; },
  };
  try {
    const base = { screen: "menu", selectedGame: null, selectedDifficulty: null, catalog: [], session: null, storageStatus: "unavailable" };
    for (const state of [base, { ...base, screen: "difficulty_select" }, { ...base, screen: "game", session: { phase: "waiting", score: 0 } }]) {
      renderHud(state);
      assert.equal(elements.get("storage-notice").hidden, false);
      assert.ok(elements.get("commands").children.some(item => item.textContent === "R Réessayer"));
    }
    renderHud({ ...base, screen: "game", session: { phase: "running", score: 0 } });
    assert.equal(elements.get("storage-notice").hidden, true);
    assert.ok(!elements.get("commands").children.some(item => item.textContent === "R Réessayer"));
    renderHud({ ...base, storageStatus: "available" });
    assert.equal(elements.get("storage-notice").hidden, true);
  } finally {
    delete globalThis.document;
  }
});
