// The three files that must agree: the snapshot, the generated CSS and DESIGN.md.
import { readFileSync, writeFileSync } from "node:fs";
import { renderCss } from "./css.ts";
import { designDifferences } from "./design.ts";
import type { Snapshot } from "./model.ts";

interface TokenFiles {
  snapshot: URL;
  css: URL;
  design: URL;
}

const web = new URL("../../", import.meta.url);

const repositoryFiles: TokenFiles = {
  snapshot: new URL("design/figma-tokens.json", web),
  css: new URL("src/styles/tokens.css", web),
  design: new URL("../DESIGN.md", web),
};

function read(url: URL): string {
  return readFileSync(url, "utf8");
}

function readSnapshot(files: TokenFiles): Snapshot {
  return JSON.parse(read(files.snapshot)) as Snapshot;
}

function writeTokens(files: TokenFiles): void {
  writeFileSync(files.css, renderCss(readSnapshot(files)));
}

function checkTokens(files: TokenFiles): string[] {
  const snapshot = readSnapshot(files);
  const stale = read(files.css) === renderCss(snapshot) ? [] : ["tokens.css is stale"];
  return [...stale, ...designDifferences(snapshot, read(files.design))];
}

export { checkTokens, repositoryFiles, type TokenFiles, writeTokens };
