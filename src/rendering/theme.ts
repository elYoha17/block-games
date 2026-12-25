import type { CellKind } from "../types";

const cellVariables: Record<CellKind, string> = {
  snake_head: "--snake-head",
  snake_body: "--snake-body",
  food: "--food",
  player_tank: "--player-tank",
  enemy_tank: "--enemy-tank",
  player_projectile: "--player-projectile",
  enemy_projectile: "--enemy-projectile",
  falling_block: "--falling-block",
  fixed_block: "--fixed-block",
};

export function readTheme() {
  const styles = getComputedStyle(document.documentElement);
  const color = (name: string) => styles.getPropertyValue(name).trim();
  const cells = Object.fromEntries(
    Object.entries(cellVariables).map(([kind, variable]) => [kind, color(variable)]),
  ) as Record<CellKind, string>;
  return {
    background: color("--board-background"),
    grid: color("--grid-line"),
    frame: color("--frame"),
    detail: color("--chassis"),
    cells,
  };
}
