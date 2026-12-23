import process from "node:process";
import { en } from "../../src/i18n/catalogs/en.ts";
import { ptBr } from "../../src/i18n/catalogs/pt-br.ts";
import { catalogProblems, readRepository } from "./check.ts";
import { drawnIcons } from "./icons.ts";

const problems = catalogProblems({
  en,
  ptBr,
  glossary: readRepository("docs/glossary.md"),
  openapi: readRepository("docs/openapi/v1.json"),
  icons: drawnIcons(),
});

if (problems.length > 0) {
  process.stderr.write(`${problems.join("\n")}\n`);
  process.exitCode = 1;
}
