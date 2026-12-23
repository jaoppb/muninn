import { readFileSync } from "node:fs";
import { screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { Loading } from "../../src/screens/boot.tsx";
import { show, store, violations } from "../components/support.tsx";

// jsdom evaluates no media query, so reduced motion is proven from the stylesheet itself.
const css = readFileSync("src/styles/raven-loader.css", "utf8").replace(/\/\*.*?\*\//gsu, "");
const guard = "@media (prefers-reduced-motion: no-preference)";
const motion = /animation(?:-name)?:|transition/u;

// The stylesheet without the blocks that only run when motion is welcome.
function still(source: string): string {
  const start = source.indexOf(guard);
  if (start === -1) {
    return source;
  }
  let depth = 0;
  let end = source.indexOf("{", start);
  do {
    depth += source[end] === "{" ? 1 : 0;
    depth -= source[end] === "}" ? 1 : 0;
    end += 1;
  } while (depth > 0 && end < source.length);
  return source.slice(0, start) + still(source.slice(end));
}

beforeEach(() => {
  localStorage.clear();
});

describe("the loading screen", () => {
  it.each([
    ["en", "Loading…"],
    ["pt-BR", "Carregando…"],
  ] as const)("announces that it is loading in %s", (locale, text) => {
    store.save({ locale });
    show(<Loading />);

    expect(screen.getByRole("status").textContent).toBe(text);
  });

  it("hides its drawings from assistive technology", async () => {
    const { container } = show(<Loading />);

    const drawings = [...container.querySelectorAll("svg")];
    expect(drawings.map((svg) => svg.getAttribute("aria-hidden"))).toEqual(["true", "true"]);
    expect(await violations(container)).toEqual([]);
  });

  it("animates every moving part of the raven", () => {
    const { container } = show(<Loading />);

    for (const part of ["zoom", "raven-x", "raven-y", "raven-turn", "coin-x", "coin-y", "ripple"]) {
      expect(container.querySelector(`.loader-${part}`), part).toBeTruthy();
      expect(css).toMatch(
        new RegExp(`\\.loader-${part} \\{\\s*animation-name: loader-${part};`, "u"),
      );
    }
  });

  it("shows a still raven under reduced motion, as nothing moves outside the motion query", () => {
    expect(css).toContain(guard);
    expect(still(css)).not.toMatch(motion);
  });
});
