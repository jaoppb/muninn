// Renders the snapshot as the Tailwind theme.
import { colorKey, resolveColor, type Snapshot, sizes, type TextStyle } from "./model.ts";

const PIXELS_PER_REM = 16;
const DISPLAY_FAMILY = "Familjen Grotesk";

const HEADER = `/* Generated from design/figma-tokens.json by \`just web-tokens\`. Do not edit. */

/* Only the Figma tokens exist: the default palette, type scale, radii and shadows are removed. */
@theme static {
  --color-*: initial;
  --text-*: initial;
  --radius-*: initial;
  --shadow-*: initial;
  --font-sans: "Inter Variable", system-ui, sans-serif;
  --font-display: "Familjen Grotesk Variable", system-ui, sans-serif;`;

// The system theme, unless data-theme on <html> overrides it.
const SCHEMES = `@layer base {
  :root {
    color-scheme: light dark;
  }

  :root[data-theme="light"] {
    color-scheme: light;
  }

  :root[data-theme="dark"] {
    color-scheme: dark;
  }
}`;

function rem(pixels: number): string {
  return `${pixels / PIXELS_PER_REM}rem`;
}

function colors(snapshot: Snapshot): string[] {
  return Object.entries(snapshot.color).map(([name, modes]) => {
    const light = resolveColor(snapshot, modes.light, "light");
    const dark = resolveColor(snapshot, modes.dark, "dark");
    return `  --color-${colorKey(name)}: light-dark(${light}, ${dark});`;
  });
}

function textStyle([name, style]: [string, TextStyle]): string[] {
  return [
    `  --text-${name}: ${rem(style.size)};`,
    `  --text-${name}--line-height: ${rem(style.lineHeight)};`,
    `  --text-${name}--font-weight: ${style.weight};`,
    `  --text-${name}--letter-spacing: ${style.letterSpacing}em;`,
  ];
}

// Tailwind's `text-*` carries no family, so the styles set in another font add theirs.
function families(snapshot: Snapshot): string[] {
  return Object.entries(snapshot.text)
    .filter(([, style]) => style.family === DISPLAY_FAMILY)
    .map(([name]) => `@utility text-${name} {\n  font-family: var(--font-display);\n}`);
}

export function renderCss(snapshot: Snapshot): string {
  const theme = [
    ...colors(snapshot),
    ...sizes(snapshot, "space").map(([key, value]) => `  --spacing-${key}: ${rem(value)};`),
    ...sizes(snapshot, "radius").map(([key, value]) => `  --radius-${key}: ${value}px;`),
    ...Object.entries(snapshot.text).flatMap(textStyle),
  ];
  return `${HEADER}\n${theme.join("\n")}\n}\n\n${families(snapshot).join("\n\n")}\n\n${SCHEMES}\n`;
}
