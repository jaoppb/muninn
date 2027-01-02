// Money on screen and as typed, exact to the minor unit: no floating point at any step.
import { minorDigits } from "./currency.ts";
import type { Locale } from "./locale.ts";

// The wire shape of ADR 0017.
interface Money {
  minorUnits: number;
  currency: string;
}

interface Separators {
  group: string;
  decimal: string;
  symbol: string;
}

// Large and fractional, so every separator shows up.
const sample = 1_234_567.8;
const nonDigits = /\D/gu;

function formatter(locale: Locale, currency: string): Intl.NumberFormat {
  const digits = minorDigits(currency);
  return new Intl.NumberFormat(locale, {
    style: "currency",
    currency,
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
}

function decimalText({ minorUnits, currency }: Money): `${number}` {
  const digits = minorDigits(currency);
  const padded = String(Math.abs(minorUnits)).padStart(digits + 1, "0");
  const whole = padded.slice(0, padded.length - digits);
  const fraction = digits === 0 ? "" : `.${padded.slice(-digits)}`;
  return `${minorUnits < 0 ? "-" : ""}${whole}${fraction}` as `${number}`;
}

function formatMoney(money: Money, locale: Locale): string {
  return formatter(locale, money.currency).format(decimalText(money));
}

// From 100,000 on, in any currency, a limit on a card face is shortened.
const shortFrom = 100_000;

const shortened = (money: Money): boolean => Math.abs(Number(decimalText(money))) >= shortFrom;

// At most one decimal, rounded toward zero, so it never reads as more than it is.
function formatShortMoney(money: Money, locale: Locale): string {
  if (!shortened(money)) {
    return formatMoney(money, locale);
  }
  return new Intl.NumberFormat(locale, {
    style: "currency",
    currency: money.currency,
    notation: "compact",
    minimumFractionDigits: 0,
    maximumFractionDigits: 1,
    roundingMode: "trunc",
  }).format(decimalText(money));
}

// The amount as typed in a field: no symbol and no grouping surprises.
function formatAmount(money: Money, locale: Locale): string {
  return formatter(locale, money.currency)
    .formatToParts(decimalText(money))
    .filter((part) => part.type !== "currency" && part.type !== "literal")
    .map((part) => part.value)
    .join("");
}

function currencySymbol(locale: Locale, currency: string): string {
  return separators(locale, currency).symbol;
}

function separators(locale: Locale, currency: string): Separators {
  const parts = formatter(locale, currency).formatToParts(sample);
  const part = (type: Intl.NumberFormatPartTypes): string =>
    parts.find((candidate) => candidate.type === type)?.value ?? "";
  return { group: part("group"), decimal: part("decimal") || ".", symbol: part("currency") };
}

function escaped(text: string): string {
  return text.replace(/[$()*+.?[\\\]^{|}]/gu, "\\$&");
}

// Groups must be whole: `12.50` in Portuguese is refused, never read as 1250.
function amountPattern({ group, decimal, symbol }: Separators, digits: number): RegExp {
  const whole = `\\d+|[1-9]\\d{0,2}(?:${escaped(group)}\\d{3})+`;
  const fraction = digits === 0 ? "" : `(?:${escaped(decimal)}(?<fraction>\\d{1,${digits}}))?`;
  const prefix = `(?<sign>-)?\\s*(?:${escaped(symbol)})?\\s*(?<innerSign>-)?`;
  return new RegExp(`^${prefix}(?<whole>${whole})${fraction}$`, "u");
}

function signed(text: string, negative: boolean): number | undefined {
  const size = Number(text);
  if (!Number.isSafeInteger(size)) {
    return;
  }
  return negative && size !== 0 ? -size : size;
}

// `undefined` when the text is not an amount of this currency in this locale.
function parseMoney(text: string, locale: Locale, currency: string): Money | undefined {
  const digits = minorDigits(currency);
  const found = amountPattern(separators(locale, currency), digits).exec(text.trim())?.groups;
  const { sign, innerSign, whole, fraction = "" } = found ?? {};
  if (whole === undefined || (sign !== undefined && innerSign !== undefined)) {
    return;
  }
  const units = `${whole.replace(nonDigits, "")}${fraction.padEnd(digits, "0")}`;
  const minorUnits = signed(units, (sign ?? innerSign) !== undefined);
  return minorUnits === undefined ? undefined : { minorUnits, currency };
}

export {
  currencySymbol,
  formatAmount,
  formatMoney,
  formatShortMoney,
  type Money,
  parseMoney,
  shortened,
};
