import type { RenderCell, Snapshot } from "../types";
import { backingSize, calculateBoardLayout } from "./layout";
import { readTheme } from "./theme";

export class GridRenderer {
  private snapshot: Snapshot | null = null;
  private frame = 0;
  private readonly theme = readTheme();
  private readonly observer: ResizeObserver;
  private densityQuery: MediaQueryList | null = null;

  constructor(private readonly canvas: HTMLCanvasElement) {
    this.observer = new ResizeObserver(this.schedule);
    this.observer.observe(canvas);
    window.addEventListener("resize", this.schedule);
    this.watchDensity();
    this.schedule();
  }

  update(snapshot: Snapshot): void {
    this.snapshot = snapshot;
    this.schedule();
  }

  dispose(): void {
    this.observer.disconnect();
    window.removeEventListener("resize", this.schedule);
    this.densityQuery?.removeEventListener("change", this.densityChanged);
    cancelAnimationFrame(this.frame);
  }

  private readonly densityChanged = () => {
    this.watchDensity();
    this.schedule();
  };

  private watchDensity(): void {
    this.densityQuery?.removeEventListener("change", this.densityChanged);
    this.densityQuery = matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    this.densityQuery.addEventListener("change", this.densityChanged);
  }

  private readonly schedule = () => {
    if (this.frame) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      this.draw();
    });
  };

  private draw(): void {
    const bounds = this.canvas.getBoundingClientRect();
    const backing = backingSize(bounds.width, bounds.height, window.devicePixelRatio);
    if (backing.width < 1 || backing.height < 1) return;
    if (this.canvas.width !== backing.width) this.canvas.width = backing.width;
    if (this.canvas.height !== backing.height) this.canvas.height = backing.height;
    const context = this.canvas.getContext("2d");
    if (!context) return;
    context.setTransform(backing.width / bounds.width, 0, 0, backing.height / bounds.height, 0, 0);
    context.clearRect(0, 0, bounds.width, bounds.height);
    const grid = this.snapshot?.grid;
    if (!grid) return;
    const layout = calculateBoardLayout(bounds.width, bounds.height, grid.width, grid.height);
    if (!layout) return;
    const { x, y, width, height, cellSize } = layout;
    context.fillStyle = this.theme.frame;
    context.fillRect(x - 1, y - 1, width + 2, height + 2);
    context.fillStyle = this.theme.background;
    context.fillRect(x, y, width, height);
    context.fillStyle = this.theme.grid;
    for (let column = 0; column < grid.width; column++) {
      context.fillRect(x + column * cellSize, y, 1, height);
    }
    for (let row = 0; row < grid.height; row++) {
      context.fillRect(x, y + row * cellSize, width, 1);
    }
    for (const cell of this.snapshot?.session?.cells ?? []) {
      if (cell.x < 0 || cell.x >= grid.width || cell.y < 0 || cell.y >= grid.height) continue;
      this.drawCell(context, cell, x + cell.x * cellSize, y + cell.y * cellSize, cellSize);
    }
    this.canvas.setAttribute("aria-label", `Terrain de jeu, ${grid.width} colonnes et ${grid.height} lignes`);
  }

  private drawCell(context: CanvasRenderingContext2D, cell: RenderCell, x: number, y: number, size: number): void {
    const inset = size >= 4 ? Math.max(1, Math.floor(size / 20)) : 0;
    context.fillStyle = this.theme.cells[cell.kind];
    context.fillRect(x + inset, y + inset, size - 2 * inset, size - 2 * inset);
    if (size < 8) return;
    context.fillStyle = this.theme.detail;
    if (cell.kind === "snake_head" || cell.kind === "player_tank" || cell.kind === "enemy_tank") {
      const mark = Math.max(2, Math.floor(size / 4));
      context.fillRect(x + Math.floor((size - mark) / 2), y + Math.floor((size - mark) / 2), mark, mark);
    } else if (cell.kind === "food") {
      const length = Math.max(4, Math.floor(size / 2));
      const center = Math.floor(size / 2);
      context.fillRect(x + center - 1, y + center - Math.floor(length / 2), 2, length);
      context.fillRect(x + center - Math.floor(length / 2), y + center - 1, length, 2);
    } else if (cell.kind === "fixed_block") {
      context.fillRect(x + inset + 1, y + Math.floor(size / 2), size - 2 * inset - 2, 1);
    }
  }
}
