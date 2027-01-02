import { describe, expect, it } from "vitest";
import { formatShortMoney } from "../src/i18n/money.ts";

// Intl separates a symbol and a unit with no-break spaces.
const short = (minorUnits: number, locale: "en" | "pt-BR", currency = "BRL"): string =>
  formatShortMoney({ minorUnits, currency }, locale).replace(/\s/gu, " ");

describe("a limit on a card face", () => {
  it("is whole below 100,000", () => {
    expect(short(9_999_999, "en")).toBe("R$99,999.99");
    expect(short(9_999_999, "pt-BR")).toBe("R$ 99.999,99");
  });

  it.each([
    [10_000_000, "R$100K", "R$ 100 mil"],
    [15_099_999, "R$150.9K", "R$ 150,9 mil"],
    [99_999_999, "R$999.9K", "R$ 999,9 mil"],
    [100_000_000, "R$1M", "R$ 1 mi"],
    [129_999_999, "R$1.2M", "R$ 1,2 mi"],
    [100_000_000_000, "R$1B", "R$ 1 bi"],
  ])("shortens %d with one decimal, never rounding up", (minorUnits, english, portuguese) => {
    expect(short(minorUnits, "en")).toBe(english);
    expect(short(minorUnits, "pt-BR")).toBe(portuguese);
  });

  it("rounds a negative amount toward zero", () => {
    expect(short(-129_999_999, "en")).toBe("-R$1.2M");
    expect(short(-9_999_999, "en")).toBe("-R$99,999.99");
  });

  it("takes the same threshold in a currency without cents", () => {
    expect(short(99_999, "en", "JPY")).toBe("¥99,999");
    expect(short(100_000, "en", "JPY")).toBe("¥100K");
  });
});
