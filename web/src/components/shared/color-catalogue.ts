// The closed palette of the server and the tints that draw it (Figma `Tint swatch`). The class
// names are written out so Tailwind finds them.
import type { Schemas } from "../../api/client.ts";

type ColorKey = Schemas["Color"];

interface Tint {
  readonly fill: string;
  readonly ink: string;
  readonly edge: string;
}

const tints: Readonly<Record<ColorKey, Tint>> = {
  red: { fill: "bg-tint-red-bg", ink: "text-tint-red-fg", edge: "border-tint-red-fg" },
  orange: { fill: "bg-tint-orange-bg", ink: "text-tint-orange-fg", edge: "border-tint-orange-fg" },
  amber: { fill: "bg-tint-amber-bg", ink: "text-tint-amber-fg", edge: "border-tint-amber-fg" },
  green: { fill: "bg-tint-green-bg", ink: "text-tint-green-fg", edge: "border-tint-green-fg" },
  teal: { fill: "bg-tint-teal-bg", ink: "text-tint-teal-fg", edge: "border-tint-teal-fg" },
  blue: { fill: "bg-tint-blue-bg", ink: "text-tint-blue-fg", edge: "border-tint-blue-fg" },
  purple: { fill: "bg-tint-purple-bg", ink: "text-tint-purple-fg", edge: "border-tint-purple-fg" },
  pink: { fill: "bg-tint-pink-bg", ink: "text-tint-pink-fg", edge: "border-tint-pink-fg" },
};

const colorKeys = Object.keys(tints) as ColorKey[];

// Nothing for no color, or for one a newer server knows and this build does not.
function tintOf(color: ColorKey | null | undefined): Tint | undefined {
  return color === null || color === undefined ? undefined : tints[color];
}

export { type ColorKey, colorKeys, type Tint, tintOf };
