import { isTauri } from "@tauri-apps/api/core";
import { consoleClient } from "./tauri";
import { GridRenderer } from "./rendering/grid";
import { renderHud, showNotice } from "./rendering/hud";
import { startSplash } from "./splash";
import { ConsoleController } from "./console/controller";
import { renderScreen } from "./rendering/screens";

void startSplash(async () => {
  try {
    const canvas = document.querySelector<HTMLCanvasElement>("#board");
    if (!canvas) throw new Error("Missing console canvas");
    const renderer = new GridRenderer(canvas);
    consoleClient.subscribe((snapshot) => {
      renderer.update(snapshot);
      renderHud(snapshot);
      renderScreen(snapshot);
    });
    if (isTauri()) {
      const snapshot = await consoleClient.getSnapshot();
      new ConsoleController(consoleClient, () => {
        showNotice("La communication avec la console a été interrompue.");
      }).start(snapshot);
    }
  } catch (error: unknown) {
    console.error("Failed to initialize the console", error);
    showNotice("Impossible de charger la console.");
  }
});
