import { describe, expect, it } from "vitest";
import { type Box, outOfSight, place } from "../../src/components/shared/place.ts";

const viewport = { width: 1000, height: 600 };

// A 40px button, 200px wide, at `top`.
function button(top: number, left = 100): Box {
  return { top, bottom: top + 40, left, right: left + 200 };
}

const menu = { width: 180, height: 100 };
const calendar = { width: 330, height: 340 };

describe("where a popup opens", () => {
  it("is below its button when it fits there", () => {
    const at = place(button(100), menu, viewport, { align: "start", fit: "move" });

    expect(at).toEqual({ top: 144, left: 100, maxHeight: undefined });
  });

  it("is above when only there does it fit", () => {
    const at = place(button(520), menu, viewport, { align: "start", fit: "move" });

    expect(at.top).toBe(416);
    expect(at.maxHeight).toBeUndefined();
  });

  it("is a list shrunk to the larger side when it fits neither", () => {
    const list = { width: 200, height: 400 };

    const at = place(button(250), list, viewport, { align: "start", fit: "shrink" });

    expect(at).toEqual({ top: 294, left: 100, maxHeight: 298 });
  });

  it("is a shrunk list above, ending at its button, when there is more room there", () => {
    const list = { width: 200, height: 400 };

    const at = place(button(350), list, viewport, { align: "start", fit: "shrink" });

    expect(at).toEqual({ top: 8, left: 100, maxHeight: 338 });
  });

  it("is a calendar moved inside the window, over its button, when it fits neither", () => {
    const at = place(button(280), calendar, viewport, { align: "start", fit: "move" });

    expect(at).toEqual({ top: 252, left: 100, maxHeight: undefined });
  });

  it("scrolls a calendar taller than the window", () => {
    const short = { width: 1000, height: 300 };

    const at = place(button(100), calendar, short, { align: "start", fit: "move" });

    expect(at).toEqual({ top: 8, left: 100, maxHeight: 284 });
  });

  it.each([
    ["end" as const, 300, 320],
    ["end" as const, -60, 8],
    ["start" as const, 900, 812],
  ])("lines up its %s edge with the button and stays inside", (align, left, expected) => {
    const at = place(button(100, left), menu, viewport, { align, fit: "move" });

    expect(at.left).toBe(expected);
  });
});

describe("a button scrolled away", () => {
  const scroller = { top: 100, bottom: 500, left: 0, right: 1000 };

  it.each([
    [button(120), false],
    [button(70), false],
    [button(40), true],
    [button(500), true],
  ])("is out of sight only when nothing of it shows", (anchor, gone) => {
    expect(outOfSight(anchor, [scroller])).toBe(gone);
  });
});
