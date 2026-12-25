import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import ts from "typescript";

const source = await readFile(new URL("../src/rendering/layout.ts", import.meta.url), "utf8");
const { outputText } = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
});
const { calculateBoardLayout, backingSize } = await import(
  `data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`
);

test("C02: the complete board fits at the minimum and after enlargement", () => {
  // At 520 × 640, the chassis reserves 274 × 142 pixels for its other elements.
  for (const [width, height] of [[246, 498], [526, 758], [1000, 900]]) {
    const layout = calculateBoardLayout(width, height, 12, 24);
    assert.ok(layout);
    assert.equal(layout.width, layout.cellSize * 12);
    assert.equal(layout.height, layout.cellSize * 24);
    assert.ok(layout.x >= 1 && layout.y >= 1);
    assert.ok(layout.x + layout.width + 1 <= width);
    assert.ok(layout.y + layout.height + 1 <= height);
  }
  assert.equal(calculateBoardLayout(246, 498, 12, 24).cellSize, 20);
});

test("C18: square CSS cells retain their proportions across display densities", () => {
  const layout = calculateBoardLayout(526, 758, 12, 24);
  for (const ratio of [1, 1.25, 1.5, 2, 3]) {
    const backing = backingSize(526, 758, ratio);
    const pixelWidth = layout.cellSize * backing.width / 526;
    const pixelHeight = layout.cellSize * backing.height / 758;
    assert.ok(Math.abs(pixelWidth - pixelHeight) < 0.1);
    assert.equal(layout.height, 2 * layout.width);
  }
  assert.equal(calculateBoardLayout(1, 1, 12, 24), null);
  assert.equal(calculateBoardLayout(500, 500, 0, 24), null);
});
