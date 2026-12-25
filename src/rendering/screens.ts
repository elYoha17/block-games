import type { Snapshot } from "../types";

export function screenLines(snapshot: Snapshot): { title: string; lines: string[]; selected: number } {
  if (snapshot.dialog) {
    const titles = { exit_application: "Quitter l’application ?", abandon: "Abandonner la partie ?", discard_unsaved: "Le score n’a pas pu être sauvegardé. Continuer ?" };
    return { title: titles[snapshot.dialog.kind], lines: ["NON", "OUI"], selected: snapshot.dialog.choice === "yes" ? 1 : 0 };
  }
  if (snapshot.screen === "menu") {
    return { title: "JEUX", lines: snapshot.catalog.length ? snapshot.catalog.map(game => game.label) : ["Aucun jeu disponible"], selected: snapshot.catalog.findIndex(game => game.gameId === snapshot.selectedGame) };
  }
  if (snapshot.screen === "difficulty_select") {
    const levels = snapshot.catalog.find(game => game.gameId === snapshot.selectedGame)?.difficulties ?? [];
    return { title: "DIFFICULTÉ", lines: levels.map(level => level.label), selected: levels.findIndex(level => level.difficulty === snapshot.selectedDifficulty) };
  }
  const phases = { waiting: "Prêt à jouer", running: "", paused: "En pause", finished: "Partie terminée" };
  return { title: snapshot.session ? phases[snapshot.session.phase] : "", lines: [], selected: -1 };
}

export function renderScreen(snapshot: Snapshot): void {
  const container = document.getElementById("screen-content");
  if (!container) return;
  const { title, lines, selected } = screenLines(snapshot);
  container.hidden = !title;
  const content = JSON.stringify([title, lines, selected]);
  if (container.dataset.content === content) return;
  container.dataset.content = content;
  const heading = document.createElement("h2");
  heading.textContent = title;
  container.replaceChildren(heading, ...lines.map((line, index) => {
    const item = document.createElement("p");
    item.textContent = line;
    if (index === selected) item.className = "selected";
    return item;
  }));
}
