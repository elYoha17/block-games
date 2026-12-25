import type { Difficulty, Snapshot } from "../types";
import { formatRecord, formatScore } from "./record-format";

const difficultyLabels: Record<Difficulty, string> = { easy: "Facile", normal: "Normal", hard: "Difficile" };

function element(id: string): HTMLElement {
  const result = document.getElementById(id);
  if (!result) throw new Error(`Missing console element: ${id}`);
  return result;
}

export function renderHud(snapshot: Snapshot): void {
  const session = snapshot.session;
  const game = snapshot.catalog.find((entry) => entry.gameId === (session?.gameId ?? snapshot.selectedGame));
  element("game-name").textContent = game?.label ?? "—";
  element("score").textContent = formatScore(session?.score);
  const isMenu = snapshot.screen === "menu";
  element("record-row").hidden = isMenu;
  element("menu-records-row").hidden = !isMenu;
  if (isMenu) {
    for (const difficulty of ["easy", "normal", "hard"] as const) {
      const record = game?.difficulties.find(entry => entry.difficulty === difficulty)?.bestScore;
      element(`menu-record-${difficulty}`).textContent = record ? formatRecord(record) : "-";
    }
  }
  const record = session?.bestScore ?? (snapshot.selectedDifficulty
    ? game?.difficulties.find((entry) => entry.difficulty === snapshot.selectedDifficulty)?.bestScore
    : game?.bestScore);
  const recordDifficulty = snapshot.screen === "menu" && record?.kind === "known" && record.score !== 0 && game?.bestDifficulty
    ? game.difficulties.find(entry => entry.difficulty === game.bestDifficulty)?.label : null;
  const recordStale = session?.scoreStorageStatus === "failed" && record?.kind === "known" && record.score !== 0;
  element("record").textContent = record && record.kind !== "unavailable"
    ? `${formatRecord(record)}${recordDifficulty ? ` · ${recordDifficulty}` : ""}${recordStale ? " · non actualisé" : ""}` : record ? "Records indisponibles" : "-";
  const difficulty = session?.difficulty ?? snapshot.selectedDifficulty;
  element("difficulty-row").hidden = !difficulty;
  element("difficulty").textContent = difficulty ? difficultyLabels[difficulty] : "";
  const phases = { waiting: "EN ATTENTE", running: "EN COURS", paused: "EN PAUSE", finished: "TERMINÉ" };
  element("phase").textContent = session ? phases[session.phase] : snapshot.screen === "menu" ? "MENU" : "DIFFICULTÉ";
  const commands = element("commands");
  const canRetryStorage = snapshot.storageStatus === "unavailable" && !snapshot.dialog && (!session || session.phase === "waiting");
  element("storage-notice").hidden = !canRetryStorage;
  const labels = snapshot.dialog ? ["↑ ↓ ← → Choisir", "Entrée Valider", "Échap Annuler"] : session
    ? session.phase === "finished" ? ["Entrée / Espace Rejouer", "Échap Menu", ...(session.scoreStorageStatus === "failed" ? ["R Réessayer"] : [])]
      : session.phase === "paused" ? ["P Reprendre", "Échap Abandonner"]
      : session.phase === "running" ? ["↑ ↓ ← → Direction", "P Pause", "Échap Abandonner"]
      : ["↑ ↓ ← → Démarrer", "Échap Menu"]
    : snapshot.screen === "menu" ? ["↑ ↓ Choisir", "Entrée Valider", "Échap Quitter"]
      : ["↑ ↓ Difficulté", "Entrée Valider", "Échap Retour"];
  if (canRetryStorage) labels.push("R Réessayer");
  commands.replaceChildren(...labels.map((label) => {
    const span = document.createElement("span");
    span.textContent = label;
    return span;
  }));
}

export function showNotice(message: string): void {
  element("notice").textContent = message;
}
