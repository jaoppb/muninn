// @vitest-environment node
import { describe, expect, it } from "vitest";
import { catalogProblems, readRepository, type Sources } from "../scripts/i18n/check.ts";
import { glossaryTerms } from "../scripts/i18n/glossary.ts";
import { en } from "../src/i18n/catalogs/en.ts";
import { ptBr } from "../src/i18n/catalogs/pt-br.ts";

const committed: Sources = {
  en,
  ptBr,
  glossary: readRepository("docs/glossary.md"),
  openapi: readRepository("docs/openapi/v1.json"),
};

// The problems of the committed catalogs with one message added to each language.
function withMessage(english: string, portuguese: string): string[] {
  return catalogProblems({
    ...committed,
    en: { ...en, sample: english },
    ptBr: { ...ptBr, sample: portuguese },
  });
}

describe("the catalog check", () => {
  it("passes on the committed catalogs", () => {
    expect(catalogProblems(committed)).toEqual([]);
  });

  it("reads the never-translated terms from the glossary", () => {
    expect(glossaryTerms(committed.glossary)).toEqual(["boleto", "Pix", "TED", "CPF", "CNPJ"]);
  });

  it("fails when a key is missing in a language", () => {
    const problems = catalogProblems({ ...committed, en: { ...en, sample: "Sample" } });

    expect(problems).toEqual(["sample: missing in pt-BR"]);
  });

  it("fails when parameters differ", () => {
    expect(withMessage("Hello {name}", "Olá {nome}")).toEqual(["sample: parameters differ"]);
  });

  it("fails when a documented error code has no message", () => {
    const { "error.email_taken": _, ...rest } = en;
    const { "error.email_taken": __, ...others } = ptBr;

    expect(catalogProblems({ ...committed, en: rest, ptBr: others })).toEqual([
      "error.email_taken: the API documents this code and it has no message",
    ]);
  });

  it.each([
    ["Pay the boleto with Pix", "Pague o boleto com Pix"],
    ["Boletos due. Boleto paid", "Boletos vencendo. Boleto pago"],
    ["Your CPFs", "Seus CPFs"],
  ])("accepts %j", (english, portuguese) => {
    expect(withMessage(english, portuguese)).toEqual([]);
  });

  it.each([
    ["Pay with PIX", "Pague com PIX"],
    ["Pay with Pix", "Pague com pix"],
    ["Pay the Boleto", "Pague o boleto"],
    ["Your CPF", "Seu Cpf"],
    ["A bank slip", "Um boleto"],
    ["Pix or TED", "Pix"],
  ])("fails on %j and %j", (english, portuguese) => {
    expect(withMessage(english, portuguese)).not.toEqual([]);
  });
});
