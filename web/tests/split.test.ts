import { describe, expect, it } from "vitest";
import { type Built, deferred, problemsOf } from "../scripts/split/plugin.ts";

const moduleOf = (page: string): string => `/repo/web/src/screens/${page}`;

const chunk = (fileName: string, pages: string[], imports: string[] = []): Built => ({
  fileName,
  isEntry: fileName === "index.js",
  imports,
  moduleIds: pages.map(moduleOf),
});

const apart = deferred.map((page, index) => chunk(`page-${index}.js`, [page]));
const [month = "", ...others] = deferred;

describe("the build check of the split", () => {
  it("passes when every page has a chunk outside the first load", () => {
    expect(problemsOf([chunk("index.js", []), ...apart])).toEqual([]);
  });

  it("names a page bundled into the entry", () => {
    const [, ...rest] = apart;

    expect(problemsOf([chunk("index.js", [month]), ...rest])).toEqual([
      expect.stringContaining(`${month} is in the first load`),
    ]);
  });

  it("follows the static imports of the entry", () => {
    const built = [
      chunk("index.js", [], ["shared.js"]),
      chunk("shared.js", [], ["page-0.js"]),
      ...apart,
    ];

    expect(problemsOf(built)).toEqual([expect.stringContaining(`${month} is in the first load`)]);
  });

  it("names a page that no chunk holds", () => {
    const built = [chunk("index.js", []), chunk("rest.js", others)];

    expect(problemsOf(built)).toEqual([expect.stringContaining(`${month} is in no chunk`)]);
  });
});
