import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { CardMark } from "../../src/components/atoms/card-mark.tsx";
import { show } from "./support.tsx";

// Where the letters of the Itaú mark are cut out of its tile, in the units of its drawing.
const letters = { left: 6.52, top: 17.42, right: 33.25, bottom: 29.9 };
// What one unit of margin must be for the edges to fall in different pixels of a thumbnail.
const margin = 1.5;
const paintedFace = /data-face="(?<face>[^"]+)"\][^}]*--mark-line: #/gu;

// The back is drawn under the letters and the line after them.
const rectFilled = (container: Element, fill: string): Element =>
  [...container.querySelectorAll("rect")].find((rect) =>
    rect.getAttribute("fill")?.includes(fill),
  ) ?? container;

const sides = (rect: Element) => {
  const read = (name: string): number => Number(rect.getAttribute(name));
  const left = read("x");
  const top = read("y");
  return { left, top, right: left + read("width"), bottom: top + read("height") };
};

describe("the mark of a card face", () => {
  it("has its white back under every letter, so the card does not show through", () => {
    const { container } = show(<CardMark mark="itau" />);
    const back = sides(rectFilled(container, "mark-back"));

    expect(back.left).toBeLessThanOrEqual(letters.left - margin);
    expect(back.top).toBeLessThanOrEqual(letters.top - margin);
    expect(back.right).toBeGreaterThanOrEqual(letters.right + margin);
    expect(back.bottom).toBeGreaterThanOrEqual(letters.bottom + margin);
    // Inside the tile, which runs from 3 to 37, so no white shows around it.
    expect(back.left).toBeGreaterThan(4);
    expect(back.right).toBeLessThan(36);
  });

  it.each([
    ["on a card", false],
    ["on a thumbnail", true],
  ])("has a line under it %s, painted only where the face gives it a colour", (_, small) => {
    const { container } = show(<CardMark mark="itau" small={small} />);
    const line = rectFilled(container, "mark-line");

    expect(sides(line).top).toBeGreaterThan(37);
  });

  it("colours that line on the Personnalité face alone", () => {
    const css = readFileSync("src/styles/card-faces.css", "utf8");
    const painted = [...css.matchAll(paintedFace)];

    expect(painted.map(({ groups }) => groups?.face)).toEqual(["personnalite"]);
  });
});
