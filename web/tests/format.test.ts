// @vitest-environment node
import { describe, expect, it } from "vitest";
import { errorMessageKey } from "../src/i18n/error-message.ts";
import { formatDate, formatInstant, formatNumber } from "../src/i18n/format.ts";
import { browserLocale } from "../src/i18n/locale.ts";
import { translator } from "../src/i18n/translate.ts";

const fixture = {
  greeting: "Hello, {name}",
  entries: { one: "{count} entry", other: "{count} entries" },
} as const;

describe("formatting", () => {
  it("writes numbers with the locale's separators", () => {
    expect(formatNumber(1234.5, "pt-BR")).toBe("1.234,5");
    expect(formatNumber(1234.5, "en")).toBe("1,234.5");
  });

  it("keeps a calendar date on its day", () => {
    expect(formatDate("2026-03-01", "en")).toBe("Mar 1, 2026");
    expect(formatDate("2026-03-01", "pt-BR")).toBe("1 de mar. de 2026");
  });

  it("writes an instant with its time", () => {
    expect(formatInstant("2026-03-01T12:00:00Z", "en")).toContain("2026");
  });
});

describe("a message", () => {
  const t = translator<typeof fixture>(fixture, "en");

  it("takes its parameters", () => {
    expect(t("greeting", { name: "Ana" })).toBe("Hello, Ana");
  });

  it("picks the plural form and formats the count", () => {
    expect(t("entries", { count: 1 })).toBe("1 entry");
    expect(t("entries", { count: 1000 })).toBe("1,000 entries");
  });

  it("falls back to the other form when a locale has no form for millions", () => {
    const portuguese = translator<typeof fixture>(fixture, "pt-BR");

    expect(portuguese("entries", { count: 1_000_000 })).toBe("1.000.000 entries");
  });

  it("is chosen by the API's error code, generic for an unknown one", () => {
    expect(errorMessageKey("email_taken")).toBe("error.email_taken");
    expect(errorMessageKey("brand_new_code")).toBe("error.unknown");
  });

  it("is in Portuguese for any Portuguese browser and English otherwise", () => {
    expect(browserLocale("pt-PT")).toBe("pt-BR");
    expect(browserLocale("de-DE")).toBe("en");
  });
});
