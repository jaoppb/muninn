// @vitest-environment node
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { checkTokens, repositoryFiles, type TokenFiles } from "../scripts/tokens/files.ts";

// A writable copy of the three committed files, one of them altered.
function altered(which: keyof TokenFiles, from: string, to: string): TokenFiles {
  const directory = mkdtempSync(join(tmpdir(), "muninn-tokens-"));
  const copy = (name: keyof TokenFiles): URL => {
    const text = readFileSync(repositoryFiles[name], "utf8");
    const path = join(directory, name);
    writeFileSync(path, name === which ? text.replace(from, to) : text);
    return pathToFileURL(path);
  };
  return { snapshot: copy("snapshot"), css: copy("css"), design: copy("design") };
}

describe("the token check", () => {
  it("passes on the committed files", () => {
    expect(checkTokens(repositoryFiles)).toEqual([]);
  });

  it("fails when the generated CSS was edited by hand", () => {
    const files = altered("css", "#f5f5f3", "#ff0000");

    expect(checkTokens(files)).toEqual(["tokens.css is stale"]);
  });

  it("fails when DESIGN.md disagrees with the snapshot", () => {
    const files = altered("design", 'bg-page: "#f5f5f3"', 'bg-page: "#ff0000"');

    expect(checkTokens(files)).toEqual(["colors.bg-page: snapshot #f5f5f3, DESIGN.md #ff0000"]);
  });

  it("fails when the snapshot changes without regenerating", () => {
    const files = altered("snapshot", '"space/4": 16', '"space/4": 18');

    expect(checkTokens(files)).toEqual([
      "tokens.css is stale",
      "spacing.4: snapshot 18px, DESIGN.md 16px",
    ]);
  });
});
