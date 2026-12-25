import { readFile } from "node:fs/promises";
import ts from "typescript";

async function moduleUrl(url) {
  const source = await readFile(url, "utf8");
  let { outputText } = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ESNext },
  });
  for (const match of [...outputText.matchAll(/from ["'](\.[^"']+)["']/g)]) {
    const dependency = await moduleUrl(new URL(`${match[1]}.ts`, url));
    outputText = outputText.replace(match[0], `from ${JSON.stringify(dependency)}`);
  }
  return `data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`;
}

export async function loadTypeScript(path) {
  return import(await moduleUrl(new URL(path, import.meta.url)));
}
