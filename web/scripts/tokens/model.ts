// The shape of design/figma-tokens.json, the committed export of the Figma variables.

interface ModeValues {
  light: string;
  dark: string;
}

interface TextStyle {
  family: string;
  weight: number;
  size: number;
  lineHeight: number;
  letterSpacing: number;
  tabular: boolean;
}

interface Snapshot {
  fileKey: string;
  primitives: Record<string, string>;
  color: Record<string, ModeValues>;
  size: Record<string, number>;
  text: Record<string, TextStyle>;
}

type Mode = keyof ModeValues;

// A colour value is a hex literal, a primitive name or another colour variable, and an alias
// resolves in the mode that reads it.
function resolveColor(snapshot: Snapshot, value: string, mode: Mode): string {
  let current = value;
  while (!current.startsWith("#")) {
    const next = snapshot.primitives[current] ?? snapshot.color[current]?.[mode];
    if (next === undefined) {
      throw new Error(`unknown colour variable: ${current}`);
    }
    current = next;
  }
  return current;
}

const COLOR_PREFIX = /^color\//u;

// `color/bg/page` becomes `bg-page`, `theme/light/bg` becomes `theme-light-bg`.
function colorKey(name: string): string {
  return name.replace(COLOR_PREFIX, "").replaceAll("/", "-");
}

// The `space/*` or `radius/*` entries of the Size collection, keyed by their suffix.
function sizes(snapshot: Snapshot, group: "space" | "radius"): [string, number][] {
  const prefix = `${group}/`;
  return Object.entries(snapshot.size)
    .filter(([name]) => name.startsWith(prefix))
    .map(([name, value]) => [name.slice(prefix.length), value]);
}

export { colorKey, type Mode, type ModeValues, resolveColor, type Snapshot, sizes, type TextStyle };
