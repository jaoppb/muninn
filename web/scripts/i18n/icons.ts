// Every key of the API's catalogue has a drawing, and a name and search words in each language.
import { existsSync } from "node:fs";
import {
  brandFile,
  brands,
  glyphs,
  type IconKey,
} from "../../src/components/shared/icon-catalogue.ts";
import type { Catalog } from "../../src/i18n/message.ts";

const held = new URL("../../public/brands/", import.meta.url);

function drawnIcons(): string[] {
  const logos = brands.filter((key) => existsSync(new URL(brandFile(key), held)));
  return [...(Object.keys(glyphs) as IconKey[]), ...logos];
}

interface Icons {
  keys: readonly string[];
  drawn: readonly string[];
  catalogs: Readonly<Record<string, Catalog>>;
}

function iconProblems({ keys, drawn, catalogs }: Icons): string[] {
  const texts = keys.flatMap((key) => [`icon.${key}`, `icon.${key}.words`]);
  const unwritten = texts.flatMap((text) =>
    Object.entries(catalogs)
      .filter(([, catalog]) => !catalog[text])
      .map(([language]) => `${text}: missing in ${language}`),
  );
  const undrawn = keys.filter((key) => !drawn.includes(key)).map((key) => `${key}: no drawing`);
  return [...undrawn, ...unwritten];
}

export { drawnIcons, iconProblems };
