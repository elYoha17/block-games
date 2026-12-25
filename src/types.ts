export type GameId = "snake" | "tank" | "blockfall";
export type Difficulty = "easy" | "normal" | "hard";
export type Key = "up" | "right" | "down" | "left" | "enter" | "space" | "pause" | "escape" | "retry";
export type Phase = "waiting" | "running" | "paused" | "finished";
export type Outcome = "won" | "lost";
export type Screen = "menu" | "difficulty_select" | "game";

export type Request =
  | { kind: "key_down" | "key_up"; key: Key; viewId: string }
  | { kind: "advance"; sessionId: string; viewId: string }
  | { kind: "window_state"; focused: boolean; visible: boolean; layoutUsable: boolean }
  | { kind: "suspend_input" };

export type RecordValue =
  | { kind: "known"; score: number }
  | { kind: "missing" | "unavailable" };

export interface DifficultyEntry {
  difficulty: Difficulty;
  label: string;
  bestScore: RecordValue;
}

export interface CatalogEntry {
  gameId: GameId;
  label: string;
  difficulties: DifficultyEntry[];
  bestScore: RecordValue;
  bestDifficulty: Difficulty | null;
}

export type CellKind =
  | "snake_head" | "snake_body" | "food" | "player_tank" | "enemy_tank"
  | "player_projectile" | "enemy_projectile" | "falling_block" | "fixed_block";

export interface RenderCell { x: number; y: number; kind: CellKind }
export interface PiecePreview { pieceType: string; offsets: { x: number; y: number }[] }
export type Hud =
  | { kind: "snake" }
  | { kind: "tank"; remainingLives: number; wave: number }
  | { kind: "blockfall"; clearedLines: number; nextPiece: PiecePreview | null };

export interface SessionSnapshot {
  sessionId: string;
  gameId: GameId;
  difficulty: Difficulty;
  phase: Phase;
  outcome: Outcome | null;
  score: number;
  activeTicks: string;
  bestScore: RecordValue;
  scoreStorageStatus: "idle" | "pending" | "saved" | "failed";
  cells: RenderCell[];
  hud: Hud | null;
}

export interface Snapshot {
  revision: string;
  viewId: string;
  screen: Screen;
  selectedGame: GameId | null;
  selectedDifficulty: Difficulty | null;
  catalog: CatalogEntry[];
  grid: { width: number; height: number } | null;
  session: SessionSnapshot | null;
  dialog: {
    kind: "exit_application" | "abandon" | "discard_unsaved";
    choice: "no" | "yes";
  } | null;
  storageStatus: "available" | "unavailable";
}
