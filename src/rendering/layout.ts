export interface BoardLayout {
  cellSize: number;
  width: number;
  height: number;
  x: number;
  y: number;
}

export function calculateBoardLayout(
  availableWidth: number,
  availableHeight: number,
  columns: number,
  rows: number,
): BoardLayout | null {
  if (![availableWidth, availableHeight, columns, rows].every(Number.isFinite)
    || !Number.isInteger(columns) || !Number.isInteger(rows) || columns <= 0 || rows <= 0) {
    return null;
  }
  // Reserve one CSS pixel on each side for the frame.
  const cellSize = Math.floor(Math.min((availableWidth - 2) / columns, (availableHeight - 2) / rows));
  if (cellSize < 1) return null;
  const width = columns * cellSize;
  const height = rows * cellSize;
  return {
    cellSize, width, height,
    x: Math.floor((availableWidth - width) / 2),
    y: Math.floor((availableHeight - height) / 2),
  };
}

export function backingSize(width: number, height: number, ratio: number): { width: number; height: number } {
  const scale = Number.isFinite(ratio) && ratio > 0 ? ratio : 1;
  return { width: Math.round(width * scale), height: Math.round(height * scale) };
}
