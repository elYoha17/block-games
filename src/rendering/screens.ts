import type { Snapshot } from "../types";
import { formatRecord } from "./record-format";

export function screenLines(snapshot: Snapshot): { title: string; lines: string[]; selected: number } {
  if (snapshot.dialog) {
    const titles = { exit_application: "Quitter l’application ?", abandon: "Abandonner la partie ?", discard_unsaved: "Le score n’a pas pu être sauvegardé. Continuer ?" };
    return { title: titles[snapshot.dialog.kind], lines: ["Non", "Oui"], selected: snapshot.dialog.choice === "yes" ? 1 : 0 };
  }
  if (snapshot.screen === "menu") {
    return { title: "JEUX", lines: snapshot.catalog.length ? snapshot.catalog.map(game => game.label) : ["Aucun jeu disponible"], selected: snapshot.catalog.findIndex(game => game.gameId === snapshot.selectedGame) };
  }
  if (snapshot.screen === "difficulty_select") {
    const levels = snapshot.catalog.find(game => game.gameId === snapshot.selectedGame)?.difficulties ?? [];
    return { title: "DIFFICULTÉ", lines: levels.map(level => `${level.label} · ${formatRecord(level.bestScore)}`), selected: levels.findIndex(level => level.difficulty === snapshot.selectedDifficulty) };
  }
  const session = snapshot.session;
  if (session?.phase === "finished") {
    const title = session.outcome === "won" ? "Victoire" : "Défaite";
    const storage = {
      idle: "", pending: "Enregistrement en cours", saved: "Enregistrement effectué",
      failed: "Enregistrement du record impossible",
    }[session.scoreStorageStatus];
    const lines = [`Score final · ${String(session.score).padStart(6, "0")}`];
    if (storage) lines.push(storage);
    return { title, lines, selected: -1 };
  }
  const title = session?.phase === "waiting" ? "Prêt à jouer" : session?.phase === "paused" ? "En pause" : "";
  return { title, lines: [], selected: -1 };
}

export function renderScreen(snapshot: Snapshot): void {
  const menu = document.getElementById("screen-content");
  const game = document.getElementById("game-status");
  if (!menu || !game) return;
  const container = snapshot.screen === "game" ? game : menu;
  (container === game ? menu : game).hidden = true;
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
    if (snapshot.dialog) {
      item.className = index === selected ? "dialog-option selected" : "dialog-option";
      if (index === selected) item.setAttribute("aria-current", "true");
    } else if (index === selected) item.className = "selected";
    return item;
  }));
}
