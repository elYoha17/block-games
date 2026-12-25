import type { Difficulty, GameId, RecordValue, Snapshot } from "../types";

const cadence: Record<GameId, Record<Difficulty, string>> = {
  snake: { easy: "Déplacement · 200 ms", normal: "Déplacement · 150 ms", hard: "Déplacement · 100 ms" },
  tank: { easy: "Réaction · 650 ms", normal: "Réaction · 600 ms", hard: "Réaction · 550 ms" },
  blockfall: { easy: "Descente · 900 ms", normal: "Descente · 700 ms", hard: "Descente · 500 ms" },
};

function element(id: string): HTMLElement {
  const result = document.getElementById(id);
  if (!result) throw new Error(`Missing console element: ${id}`);
  return result;
}

export function formatRecord(record: RecordValue): string {
  switch (record.kind) {
    case "known": return String(record.score).padStart(6, "0");
    case "missing": return "—";
    case "unavailable": return "Indisponible";
  }
}

export function renderHud(snapshot: Snapshot): void {
  const session = snapshot.session;
  const game = snapshot.catalog.find((entry) => entry.gameId === snapshot.selectedGame);
  element("game-name").textContent = game?.label ?? "—";
  element("score").textContent = session ? String(session.score).padStart(6, "0") : "—";
  const record = session?.bestScore ?? (snapshot.selectedDifficulty
    ? game?.difficulties.find((entry) => entry.difficulty === snapshot.selectedDifficulty)?.bestScore
    : game?.bestScore);
  const recordDifficulty = snapshot.screen === "menu" && record?.kind === "known" && game?.bestDifficulty
    ? game.difficulties.find(entry => entry.difficulty === game.bestDifficulty)?.label : null;
  element("record").textContent = record ? `${formatRecord(record)}${recordDifficulty ? ` · ${recordDifficulty}` : ""}` : "Indisponible";
  const difficulty = session?.difficulty ?? snapshot.selectedDifficulty;
  const speed = game && difficulty ? cadence[game.gameId][difficulty] : null;
  element("speed-row").hidden = !speed;
  element("speed").textContent = speed ?? "";
  const phases = { waiting: "EN ATTENTE", running: "EN COURS", paused: "EN PAUSE", finished: "TERMINÉ" };
  element("phase").textContent = session ? phases[session.phase] : snapshot.screen === "menu" ? "MENU" : "DIFFICULTÉ";
  const commands = element("commands");
  const labels = snapshot.dialog ? ["↑ ↓ ← → Choisir", "Entrée Valider", "Échap Annuler"] : session
    ? session.phase === "finished" ? ["Entrée / Espace Rejouer", "Échap Menu", ...(session.scoreStorageStatus === "failed" ? ["R Réessayer"] : [])]
      : session.phase === "paused" ? ["P Reprendre", "Échap Abandonner"]
      : session.phase === "running" ? ["↑ ↓ ← → Direction", "P Pause", "Échap Abandonner"]
      : ["↑ ↓ ← → Démarrer", "Échap Menu"]
    : snapshot.screen === "menu" ? ["↑ ↓ Choisir", "Entrée Valider", "Échap Quitter"]
      : ["↑ ↓ Difficulté", "Entrée Valider", "Échap Retour"];
  commands.replaceChildren(...labels.map((label) => {
    const span = document.createElement("span");
    span.textContent = label;
    return span;
  }));
}

export function showNotice(message: string): void {
  element("notice").textContent = message;
}
