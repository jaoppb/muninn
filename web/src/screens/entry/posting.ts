// What the form's values are sent as, besides the id or version.
import type { Account } from "../accounts/requests.ts";
import type { Card } from "../cards/requests.ts";
import type { Chosen, Draft } from "./draft.ts";
import { methodInput } from "./method.ts";

// The values once nothing is missing: an account or, for a card expense, a card.
interface Ready extends Chosen {
  readonly values: Draft;
}

// What the amount is in: the card's currency, else the account's.
function currencyOf({ card, account }: Chosen): string | undefined {
  return card === undefined ? account?.balance.currency : card.limit.currency;
}

function movementOf(ready: Ready) {
  const { values } = ready;
  return {
    value: { minorUnits: values.minorUnits ?? 0, currency: currencyOf(ready) ?? "" },
    date: values.date ?? "",
    note: values.note.trim() === "" ? null : values.note,
    tagIds: [...values.tagIds],
  };
}

// A card is not paid from an account: the method is then none.
function recordedOf({ values, method }: Ready) {
  return method === undefined || method === "credit_card"
    ? undefined
    : methodInput(method, values.dueDate);
}

function onAccount(ready: Ready) {
  const method = recordedOf(ready) ?? { type: "pix" as const };
  return { accountId: ready.account?.id ?? "", method };
}

const onCard = ({ values }: Ready, { id }: Card) => ({
  type: "credit_card" as const,
  cardId: id,
  installments: { count: values.installments },
});

// An expense names what paid it: a card, which records no method, or an account.
function entryBody(ready: Ready) {
  if (ready.card !== undefined) {
    return { ...movementOf(ready), paidFrom: onCard(ready, ready.card) };
  }
  return { ...movementOf(ready), paidFrom: { type: "account" as const, ...onAccount(ready) } };
}

// An income names the account beside it, and its method only when the person says it.
function incomeBody(ready: Ready) {
  const method = recordedOf(ready);
  return {
    ...movementOf(ready),
    accountId: ready.account?.id ?? "",
    ...(method === undefined ? {} : { method }),
  };
}

function transferBody(ready: Ready) {
  const { account, to }: { account: Account | undefined; to: Account | undefined } = ready;
  return {
    ...movementOf(ready),
    sourceAccountId: account?.id ?? "",
    destinationAccountId: to?.id ?? "",
  };
}

export { currencyOf, entryBody, incomeBody, type Ready, transferBody };
