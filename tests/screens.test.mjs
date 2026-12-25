import assert from "node:assert/strict";
import test from "node:test";
import { loadTypeScript } from "./load-typescript.mjs";

const { screenLines } = await loadTypeScript("../src/rendering/screens.ts");
const levels = ["easy", "normal", "hard"].map((difficulty, i) => ({ difficulty, label: ["FACILE", "NORMAL", "DIFFICILE"][i], bestScore: { kind: "missing" } }));
const catalog = ["snake", "tank"].map(gameId => ({ gameId, label: gameId.toUpperCase(), difficulties: levels }));

test("C04: menu displays the selected game and handles an empty catalog", () => {
  assert.deepEqual(screenLines({ screen: "menu", catalog, selectedGame: "tank" }), { title: "JEUX", lines: ["SNAKE", "TANK"], selected: 1 });
  assert.deepEqual(screenLines({ screen: "menu", catalog: [], selectedGame: null }), { title: "JEUX", lines: ["Aucun jeu disponible"], selected: -1 });
});

test("C05: difficulty and return display the selection supplied by Rust", () => {
  const state = { screen: "difficulty_select", catalog, selectedGame: "tank", selectedDifficulty: "normal" };
  assert.deepEqual(screenLines(state), { title: "DIFFICULTÉ", lines: ["Facile", "Normal", "Difficile"], selected: 1 });
  assert.equal(screenLines({ ...state, selectedDifficulty: "hard" }).selected, 2);
  assert.equal(screenLines({ ...state, screen: "menu" }).selected, 1);
});

test("C06: difficulty options omit records regardless of their availability", () => {
  const difficulties = levels.map((level, index) => ({
    ...level, bestScore: [{ kind: "known", score: 0 }, { kind: "missing" }, { kind: "unavailable" }][index],
  }));
  const state = { screen: "difficulty_select", selectedGame: "snake", selectedDifficulty: "normal",
    catalog: [{ gameId: "snake", difficulties }] };
  assert.deepEqual(screenLines(state), {
    title: "DIFFICULTÉ", lines: ["Facile", "Normal", "Difficile"], selected: 1,
  });
});

test("dialogs display the current choice over the underlying screen", () => {
  assert.deepEqual(screenLines({ dialog: { kind: "exit_application", choice: "no" } }), { title: "Quitter l’application ?", lines: ["Non", "Oui"], selected: 0 });
  assert.equal(screenLines({ dialog: { kind: "abandon", choice: "yes" } }).selected, 1);
});

test("game screens display pause and the complete final score and outcome", () => {
  const game = { screen: "game", session: { phase: "paused" } };
  assert.equal(screenLines(game).title, "En pause");
  assert.equal(screenLines({ ...game, session: { phase: "running" } }).title, "");
  const finished = { phase: "finished", outcome: "won", score: 1234567, scoreStorageStatus: "failed" };
  assert.deepEqual(screenLines({ ...game, session: finished }), {
    title: "Victoire", lines: ["Score final · 1234567", "Enregistrement du record impossible"], selected: -1,
  });
  assert.deepEqual(screenLines({ ...game, session: { ...finished, outcome: "lost", score: 3, scoreStorageStatus: "saved" } }), {
    title: "Défaite", lines: ["Score final · 000003"], selected: -1,
  });
  for (const scoreStorageStatus of ["idle", "pending"]) {
    assert.deepEqual(screenLines({ ...game, session: { ...finished, scoreStorageStatus } }).lines, ["Score final · 1234567"]);
  }
  assert.deepEqual(screenLines({ ...game, session: { ...finished, score: 0, scoreStorageStatus: "saved" } }).lines, ["Score final · -"]);
});
