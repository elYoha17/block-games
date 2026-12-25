export const MINIMUM_SPLASH_MS = 2000;

export async function startSplash(load: () => Promise<void>): Promise<void> {
  const minimum = new Promise<void>((resolve) => window.setTimeout(resolve, MINIMUM_SPLASH_MS));
  const loading = load();
  await Promise.all([minimum, loading]);
  revealConsole();
}

export function revealConsole(): void {
  const root = document.documentElement;
  const splash = document.getElementById("splash");
  const consoleElement = document.querySelector<HTMLElement>(".console");
  if (!splash || !consoleElement || !root.classList.contains("is-starting")) return;

  // Let the ready console render behind the splash before starting the crossfade.
  requestAnimationFrame(() => requestAnimationFrame(() => {
    const cleanup = () => {
      splash.remove();
      root.classList.remove("is-starting", "is-revealing");
    };
    consoleElement.inert = false;
    root.classList.remove("is-starting");
    root.classList.add("is-revealing");
    splash.addEventListener("transitionend", cleanup, { once: true });
    // Clean up even if the transition is interrupted or the window is hidden.
    window.setTimeout(cleanup, 350);
  }));
}
