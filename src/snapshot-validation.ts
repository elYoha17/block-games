import type { Snapshot } from "./types.ts";

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function oneOf(value: unknown, values: readonly string[]): boolean {
  return typeof value === "string" && values.includes(value);
}

function isInteger(value: unknown): boolean {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

const games = ["snake", "tank", "blockfall"];
const difficulties = ["easy", "normal", "hard"];
const cellKinds = [
  "snake_head", "snake_body", "food", "player_tank", "enemy_tank",
  "player_projectile", "enemy_projectile", "falling_block", "fixed_block",
];

function isRecord(value: unknown): boolean {
  return isObject(value) && (oneOf(value.kind, ["missing", "unavailable"])
    || (value.kind === "known" && isInteger(value.score)));
}

function isCatalogEntry(value: unknown): boolean {
  return isObject(value) && oneOf(value.gameId, games) && typeof value.label === "string"
    && isRecord(value.bestScore) && (value.bestDifficulty === null || oneOf(value.bestDifficulty, difficulties))
    && Array.isArray(value.difficulties) && value.difficulties.every((entry: unknown) =>
      isObject(entry) && oneOf(entry.difficulty, difficulties)
      && typeof entry.label === "string" && isRecord(entry.bestScore));
}

function isHud(value: unknown): boolean {
  if (value === null) return true;
  if (!isObject(value)) return false;
  if (value.kind === "snake") return true;
  if (value.kind === "tank") return isInteger(value.remainingLives) && isInteger(value.wave);
  if (value.kind !== "blockfall" || !isInteger(value.clearedLines)) return false;
  const piece = value.nextPiece;
  return piece === null || (isObject(piece) && typeof piece.pieceType === "string"
    && Array.isArray(piece.offsets) && piece.offsets.every(isCellPosition));
}

function isCellPosition(value: unknown): boolean {
  return isObject(value) && Number.isSafeInteger(value.x) && Number.isSafeInteger(value.y);
}

function isSession(value: unknown): boolean {
  return value === null || (isObject(value) && typeof value.sessionId === "string"
    && /^\d+$/.test(value.sessionId) && oneOf(value.gameId, games)
    && oneOf(value.difficulty, difficulties) && oneOf(value.phase, ["waiting", "running", "paused", "finished"])
    && (value.outcome === null || oneOf(value.outcome, ["won", "lost"]))
    && isInteger(value.score) && typeof value.activeTicks === "string" && /^\d+$/.test(value.activeTicks)
    && isRecord(value.bestScore) && oneOf(value.scoreStorageStatus, ["idle", "pending", "saved", "failed"])
    && Array.isArray(value.cells) && value.cells.every((cell: unknown) =>
      isObject(cell) && isCellPosition(cell) && oneOf(cell.kind, cellKinds))
    && isHud(value.hud));
}

export function isSnapshot(value: unknown): value is Snapshot {
  if (!isObject(value)) return false;
  const grid = value.grid;
  const dialog = value.dialog;
  return typeof value.revision === "string" && /^\d+$/.test(value.revision)
    && typeof value.viewId === "string" && /^\d+$/.test(value.viewId)
    && oneOf(value.screen, ["menu", "difficulty_select", "game"])
    && (value.selectedGame === null || oneOf(value.selectedGame, games))
    && (value.selectedDifficulty === null || oneOf(value.selectedDifficulty, difficulties))
    && Array.isArray(value.catalog) && value.catalog.every(isCatalogEntry)
    && (grid === null || (isObject(grid) && isInteger(grid.width) && isInteger(grid.height)))
    && isSession(value.session)
    && (dialog === null || (isObject(dialog) && oneOf(dialog.kind, ["exit_application", "abandon", "discard_unsaved"])
      && oneOf(dialog.choice, ["no", "yes"])))
    && oneOf(value.storageStatus, ["available", "unavailable"]);
}

