import "./styles.css";
import { isTauri } from "@tauri-apps/api/core";
import { consoleClient } from "./tauri";

if (isTauri()) {
  void consoleClient.getSnapshot().catch((error: unknown) => {
    console.error("Failed to read the console snapshot", error);
  });
}
