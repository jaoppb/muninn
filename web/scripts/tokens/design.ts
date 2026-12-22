// Compares the frontmatter of DESIGN.md with the snapshot.
import { parse } from "yaml";
import {
  colorKey,
  type Mode,
  resolveColor,
  type Snapshot,
  sizes,
  type TextStyle,
} from "./model.ts";

type Values = Record<string, string>;

const FRONTMATTER = /^---\n(?<yaml>.*?)\n---\n/su;

function colorValues(snapshot: Snapshot, mode: Mode, suffix: string): [string, string][] {
  return Object.entries(snapshot.color).map(([name, modes]) => [
    `colors.${colorKey(name)}${suffix}`,
    resolveColor(snapshot, modes[mode], mode),
  ]);
}

function textValues([name, style]: [string, TextStyle]): [string, string][] {
  const key = `typography.${name}`;
  const values: [string, string][] = [
    [`${key}.fontFamily`, style.family],
    [`${key}.fontSize`, `${style.size}px`],
    [`${key}.fontWeight`, `${style.weight}`],
    [`${key}.lineHeight`, `${style.lineHeight}px`],
    [`${key}.letterSpacing`, `${style.letterSpacing}em`],
  ];
  return style.tabular ? [...values, [`${key}.fontFeature`, "tnum"]] : values;
}

function expectedValues(snapshot: Snapshot): Values {
  return Object.fromEntries([
    ...colorValues(snapshot, "light", ""),
    ...colorValues(snapshot, "dark", "-dark"),
    ...sizes(snapshot, "space").map(([key, value]) => [`spacing.${key}`, `${value}px`]),
    ...sizes(snapshot, "radius").map(([key, value]) => [`rounded.${key}`, `${value}px`]),
    ...Object.entries(snapshot.text).flatMap(textValues),
  ]);
}

function flatten(prefix: string, value: unknown): [string, string][] {
  if (typeof value !== "object" || value === null) {
    return [[prefix, String(value)]];
  }
  return Object.entries(value).flatMap(([key, child]) => flatten(`${prefix}.${key}`, child));
}

function documentedValues(markdown: string): Values {
  const frontmatter = FRONTMATTER.exec(markdown)?.groups?.yaml;
  if (frontmatter === undefined) {
    throw new Error("DESIGN.md has no frontmatter");
  }
  const document = parse(frontmatter) as Record<string, unknown>;
  const groups = ["colors", "typography", "rounded", "spacing"];
  return Object.fromEntries(groups.flatMap((group) => flatten(group, document[group] ?? {})));
}

// One line per token that differs, is missing or is only in DESIGN.md.
export function designDifferences(snapshot: Snapshot, markdown: string): string[] {
  const expected = expectedValues(snapshot);
  const documented = documentedValues(markdown);
  const keys = [...new Set([...Object.keys(expected), ...Object.keys(documented)])].sort();
  return keys
    .filter((key) => expected[key] !== documented[key])
    .map((key) => `${key}: snapshot ${expected[key] ?? "-"}, DESIGN.md ${documented[key] ?? "-"}`);
}
