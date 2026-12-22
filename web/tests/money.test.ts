// @vitest-environment node
import { describe, expect, it } from "vitest";
import { formatMoney, parseMoney } from "../src/i18n/money.ts";

const brl = (minorUnits: number) => ({ minorUnits, currency: "BRL" });

describe("typed money", () => {
  it("reads the same minor units from either locale's separators", () => {
    expect(parseMoney("R$ 1.234,56", "pt-BR", "BRL")).toEqual(brl(123_456));
    expect(parseMoney("R$1,234.56", "en", "BRL")).toEqual(brl(123_456));
  });

  it.each(["en", "pt-BR"] as const)("round-trips what %s formats", (locale) => {
    for (const minorUnits of [0, 5, 123_456, -123_456, 9_007_199_254_740_991]) {
      const text = formatMoney(brl(minorUnits), locale);

      expect(parseMoney(text, locale, "BRL")).toEqual(brl(minorUnits));
    }
  });

  it("accepts a bare amount, one decimal and a sign after the symbol", () => {
    expect(parseMoney("1234,5", "pt-BR", "BRL")).toEqual(brl(123_450));
    expect(parseMoney("R$ -1", "pt-BR", "BRL")).toEqual(brl(-100));
  });

  it.each(["12.50", "1.23,00", "1,234.56", "1,234", "12,", ",5", "", "-R$ -1", "US$ 1", "1e3"])(
    "refuses %j in Portuguese",
    (text) => {
      expect(parseMoney(text, "pt-BR", "BRL")).toBeUndefined();
    },
  );

  it("refuses an amount beyond the safe integers", () => {
    expect(parseMoney("90071992547409.92", "en", "BRL")).toBeUndefined();
  });

  it("uses the ISO 4217 digits of the currency, not the ones Intl displays", () => {
    expect(parseMoney("1,50", "pt-BR", "HUF")).toEqual({ minorUnits: 150, currency: "HUF" });
    expect(parseMoney("150", "en", "JPY")).toEqual({ minorUnits: 150, currency: "JPY" });
    expect(parseMoney("1.5", "en", "JPY")).toBeUndefined();
    expect(parseMoney("1.234", "en", "KWD")).toEqual({ minorUnits: 1234, currency: "KWD" });
  });
});
