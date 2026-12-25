// The values of the card form, and what is wrong with them.
import { useState } from "preact/hooks";
import type { Picked } from "../../components/shared/brand-aliases.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { usual } from "../accounts/currencies.ts";
import type { Rule } from "../refunds/requests.ts";
import type { Card } from "./requests.ts";

interface Values {
  name: string;
  bankId: string | undefined;
  // `null` is "Other card".
  product: string | null;
  // The icon picked: nothing yet suggests the brand of the bank's name.
  picked: Picked;
  color: ColorKey | null;
  currency: string;
  // `undefined` while the text is not an amount.
  limit: number | undefined;
  closingDay: string;
  dueDay: string;
  lastFour: string;
  // What a refund of an installment purchase does unless the refund says.
  rule: Rule;
}

type FieldName = "name" | "bank" | "limit" | "closing" | "due" | "digits" | "currency" | "product";

type Problem =
  | "account.name_required"
  | "account.bank_required"
  | "error.invalid_amount"
  | "error.invalid_day"
  | "error.invalid_last_four";

const monthDays = 31;
const oneOrTwoDigits = /^\d{1,2}$/u;
const fourDigits = /^\d{4}$/u;

// `undefined` unless the text is a day a month can have.
function dayOf(text: string): number | undefined {
  const day = oneOrTwoDigits.test(text.trim()) ? Number(text) : 0;
  return day >= 1 && day <= monthDays ? day : undefined;
}

function problemsOf(values: Values): Partial<Record<FieldName, Problem>> {
  const { name, bankId, limit, closingDay, dueDay, lastFour } = values;
  const found: Partial<Record<FieldName, Problem>> = {};
  if (name.trim() === "") {
    found.name = "account.name_required";
  }
  if (bankId === undefined) {
    found.bank = "account.bank_required";
  }
  if (limit === undefined || limit <= 0) {
    found.limit = "error.invalid_amount";
  }
  if (dayOf(closingDay) === undefined) {
    found.closing = "error.invalid_day";
  }
  if (dayOf(dueDay) === undefined) {
    found.due = "error.invalid_day";
  }
  if (lastFour.trim() !== "" && !fourDigits.test(lastFour.trim())) {
    found.digits = "error.invalid_last_four";
  }
  return found;
}

// What is sent about the card, besides its id, icon and color.
function termsOf(values: Values, bankId: string) {
  const { name, product, currency, limit = 0, closingDay, dueDay, lastFour } = values;
  return {
    name: name.trim(),
    issuer: { bankId, product, lastFour: lastFour.trim() === "" ? null : lastFour.trim() },
    limit: { minorUnits: limit, currency },
    cycle: { closingDay: dayOf(closingDay) ?? 0, dueDay: dayOf(dueDay) ?? 0 },
  };
}

function valuesOf(card: Card | undefined): Values {
  return {
    name: card?.name ?? "",
    bankId: card?.issuer.bank.id,
    product: card?.issuer.product?.key ?? null,
    picked: card?.look.icon ?? undefined,
    color: card?.look.color ?? null,
    currency: card?.limit.currency ?? usual,
    limit: card?.limit.minorUnits,
    closingDay: card === undefined ? "" : String(card.cycle.closingDay),
    dueDay: card === undefined ? "" : String(card.cycle.dueDay),
    lastFour: card?.issuer.lastFour ?? "",
    rule: card?.installmentRefund ?? "credit",
  };
}

function useCardValues(card: Card | undefined) {
  const [values, setValues] = useState<Values>(() => valuesOf(card));
  const change = <Key extends keyof Values>(key: Key, value: Values[Key]): void =>
    setValues((before) => ({ ...before, [key]: value }));
  // Another bank has other products.
  const changeBank = (bankId: string | undefined): void =>
    setValues((before) =>
      before.bankId === bankId ? before : { ...before, bankId, product: null },
    );
  // Minor units mean another amount in a currency with other decimals: start over.
  const changeCurrency = (currency: string): void =>
    setValues((before) => {
      const same = minorDigits(currency) === minorDigits(before.currency);
      return { ...before, currency, limit: same ? before.limit : undefined };
    });
  return { values, change, changeBank, changeCurrency };
}

export { dayOf, type FieldName, problemsOf, termsOf, useCardValues, type Values };
