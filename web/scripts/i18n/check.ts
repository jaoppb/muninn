import { readFileSync } from "node:fs";
import type { Catalog } from "../../src/i18n/message.ts";
import { glossaryProblems, glossaryTerms } from "./glossary.ts";
import { iconProblems } from "./icons.ts";
import { parityProblems } from "./parity.ts";

interface Sources {
  en: Catalog;
  ptBr: Catalog;
  glossary: string;
  openapi: string;
  // The catalogue keys the web app can draw.
  icons: readonly string[];
}

// Just enough of the OpenAPI document to reach the error codes.
type Node = { readonly [key: string]: Node } & {
  readonly "x-extensible-enum"?: string[];
  readonly enum?: string[];
};

const repository = new URL("../../../", import.meta.url);

function readRepository(path: string): string {
  return readFileSync(new URL(path, repository), "utf8");
}

// Every code the API documents has a message; a catalog may hold more.
function codeProblems(openapi: string, en: Catalog): string[] {
  const document = JSON.parse(openapi) as Node;
  const codes = document.components?.schemas?.ErrorCode?.["x-extensible-enum"];
  if (codes === undefined) {
    return ["docs/openapi/v1.json lists no error code"];
  }
  return codes
    .filter((code) => !Object.hasOwn(en, `error.${code}`))
    .map((code) => `error.${code}: the API documents this code and it has no message`);
}

function iconKeys(openapi: string): string[] {
  const document = JSON.parse(openapi) as Node;
  return document.components?.schemas?.Icon?.enum ?? [];
}

function catalogProblems({ en, ptBr, glossary, openapi, icons }: Sources): string[] {
  const terms = glossaryTerms(glossary);
  if (terms.length === 0) {
    return ["docs/glossary.md lists no never-translated term"];
  }
  return [
    ...parityProblems(en, ptBr),
    ...glossaryProblems(terms, en, ptBr),
    ...codeProblems(openapi, en),
    ...iconProblems({ keys: iconKeys(openapi), drawn: icons, catalogs: { en, "pt-BR": ptBr } }),
  ];
}

export { catalogProblems, readRepository, type Sources };
