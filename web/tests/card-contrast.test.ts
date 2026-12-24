// @vitest-environment node
// WCAG 2.2 AA for the text written on every card face, over every colour it lies on.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const css = readFileSync(new URL("../src/styles/card-faces.css", import.meta.url), "utf8");
const textRatio = 4.5;
const channels = [1, 3, 5] as const;
const weights = [0.2126, 0.7152, 0.0722] as const;
const rule = /\.card-face(?:\[data-face="(?<face>[\w-]+)"\])? \{(?<body>[^}]*)\}/gu;
const hex = /#[\da-f]{6}/gu;
const inkLine = /--ink: (?<ink>#[\da-f]{6})/u;
const fillLines = /--fill:(?<fill>[^;]*);/u;

const channelsOf = (color: string): number[] =>
  channels.map((at) => Number.parseInt(color.slice(at, at + 2), 16) / 255);

function luminance(rgb: readonly number[]): number {
  return rgb.reduce((sum, value, index) => {
    const linear = value <= 0.040_45 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    return sum + linear * (weights[index] ?? 0);
  }, 0);
}

function contrast(one: readonly number[], other: readonly number[]): number {
  const [light, dark] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return ((light ?? 0) + 0.05) / ((dark ?? 0) + 0.05);
}

// The colours of a fill, and what a gradient passes through between two of them.
function under(fill: string): number[][] {
  const stops = (fill.match(hex) ?? []).map(channelsOf);
  const between = stops
    .slice(1)
    .map((stop, index) =>
      stop.map((value, channel) => (value + (stops[index]?.[channel] ?? 0)) / 2),
    );
  return [...stops, ...between];
}

const faces = [...css.matchAll(rule)].map(({ groups }) => {
  const body = groups?.body ?? "";
  const ink = inkLine.exec(body)?.groups?.ink ?? "#ffffff";
  const fill = fillLines.exec(body)?.groups?.fill ?? "";
  return { face: groups?.face ?? "default", ink, fill };
});

describe("the text on a card face", () => {
  it("is found for every face", () => {
    expect(faces.length).toBeGreaterThan(18);
    expect(faces.filter(({ fill }) => under(fill).length === 0)).toEqual([]);
  });

  it.each(faces)("reads on $face", ({ ink, fill }) => {
    const ratios = under(fill).map((color) => contrast(channelsOf(ink), color));

    expect(Math.min(...ratios)).toBeGreaterThanOrEqual(textRatio);
  });
});
