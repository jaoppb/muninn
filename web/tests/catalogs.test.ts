// @vitest-environment node

import { describe, expect, it } from "vitest";
import { catalogProblems, readRepository, type Sources } from "../scripts/i18n/check.ts";
import { glossaryTerms } from "../scripts/i18n/glossary.ts";
import { drawnIcons } from "../scripts/i18n/icons.ts";
import { catalogs } from "../src/i18n/catalogs/all.ts";
import { en } from "../src/i18n/catalogs/en.ts";
import { ptBr } from "../src/i18n/catalogs/pt-br.ts";
import type { Catalog } from "../src/i18n/message.ts";

const committed: Sources = {
  en,
  ptBr,
  glossary: readRepository("docs/glossary.md"),
  openapi: readRepository("docs/openapi/v1.json"),
  icons: drawnIcons(),
};

// The problems of the committed catalogs with one message added to each language.
function withMessage(english: string, portuguese: string): string[] {
  return catalogProblems({
    ...committed,
    en: { ...en, sample: english },
    ptBr: { ...ptBr, sample: portuguese },
  });
}

const refundWord = /estorn/iu;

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

describe("the icon check", () => {
  const without = (catalog: Catalog, key: string): Catalog =>
    Object.fromEntries(Object.entries(catalog).filter(([name]) => name !== key));

  it("fails when a key of the API has no drawing", () => {
    const icons = committed.icons.filter((key) => key !== "bakery");

    expect(catalogProblems({ ...committed, icons })).toEqual(["bakery: no drawing"]);
  });

  it.each(["icon.bakery", "icon.bakery.words"])("fails when neither language has %s", (key) => {
    const problems = catalogProblems({
      ...committed,
      en: without(en, key),
      ptBr: without(ptBr, key),
    });

    expect(problems).toEqual([`${key}: missing in en`, `${key}: missing in pt-BR`]);
  });
});

// "Estorno" only ever means a card refund in Portuguese.
const aboutRefunds = /^(?:error|refunds)\./u;

describe("voiding in Portuguese", () => {
  it("is always anular", () => {
    const said = Object.entries(catalogs["pt-BR"])
      // Refunds themselves, and the server's refusals about them, rightly say "estorno".
      .filter(([key]) => key.includes("void") && !aboutRefunds.test(key))
      .map(([key, message]) => `${key}: ${JSON.stringify(message)}`);

    expect(said.length).toBeGreaterThan(0);
    expect(said.filter((one) => refundWord.test(one))).toEqual([]);
    expect(catalogs["pt-BR"]["entry.voided"]).toBe("Anulado");
    expect(catalogs["pt-BR"]["refunds.void_title"]).toBe("Anular estorno");
  });
});
