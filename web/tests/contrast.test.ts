// @vitest-environment node
// WCAG 2.2 AA for every colour pair the components put together, in both themes.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { colorKey, type Mode, resolveColor, type Snapshot } from "../scripts/tokens/model.ts";

const snapshot = JSON.parse(
  readFileSync(new URL("../design/figma-tokens.json", import.meta.url), "utf8"),
) as Snapshot;

const textRatio = 4.5;
const interfaceRatio = 3;
const surfaces = ["bg-page", "bg-surface"];

// Foreground, backgrounds it is drawn on.
const text: [string, string[]][] = [
  ["text-primary", [...surfaces, "bg-subtle", "danger-subtle", "accent-subtle"]],
  ["text-secondary", [...surfaces, "bg-subtle"]],
  ["text-inverse", ["bg-inverse"]],
  ["accent-text", [...surfaces, "bg-subtle", "accent-subtle"]],
  ["accent-on", ["accent-solid", "accent-hover"]],
  ["danger-on", ["danger-solid", "danger-hover"]],
  ["danger-solid", surfaces],
  ["money-income", surfaces],
  ["money-expense", surfaces],
  ["money-income", ["success-subtle"]],
];

// The item tints: the glyph and the chip text on their own fill, and the check of a swatch.
const tints = ["red", "orange", "amber", "green", "teal", "blue", "purple", "pink"];
text.push(...tints.map((tint): [string, string[]] => [`tint-${tint}-fg`, [`tint-${tint}-bg`]]));

const controls: [string, string[]][] = [
  ["border-control", surfaces],
  ["accent-graphic", [...surfaces, "bg-subtle"]],
  ["danger-solid", surfaces],
];

function color(key: string, mode: Mode): string {
  const found = Object.entries(snapshot.color).find(([name]) => colorKey(name) === key);
  if (found === undefined) {
    throw new Error(`no colour ${key}`);
  }
  return resolveColor(snapshot, found[1][mode], mode);
}

function channel(hex: string): number {
  const value = Number.parseInt(hex, 16) / 255;
  return value <= 0.040_45 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
}

function luminance(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((at) => channel(hex.slice(at, at + 2)));
  return 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0);
}

function contrast(one: string, other: string): number {
  const [light, dark] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

function pairs(table: [string, string[]][]): [string, string, Mode][] {
  const modes: Mode[] = ["light", "dark"];
  return modes.flatMap((mode) =>
    table.flatMap(([front, backs]) =>
      backs.map((back): [string, string, Mode] => [front, back, mode]),
    ),
  );
}

describe("colour contrast", () => {
  it.each(pairs(text))("lets %s text be read on %s in %s", (front, back, mode) => {
    expect(contrast(color(front, mode), color(back, mode))).toBeGreaterThanOrEqual(textRatio);
  });

  it.each(pairs(controls))("makes %s visible on %s in %s", (front, back, mode) => {
    expect(contrast(color(front, mode), color(back, mode))).toBeGreaterThanOrEqual(interfaceRatio);
  });
});
