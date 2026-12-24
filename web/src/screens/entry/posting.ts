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

function onAccount({ values, account, method }: Ready) {
  const recorded = method === undefined || method === "credit_card" ? "pix" : method;
  return { accountId: account?.id ?? "", method: methodInput(recorded, values.dueDate) };
}

const onCard = ({ values }: Ready, { id }: Card) => ({
  type: "credit_card" as const,
  cardId: id,
  installments: values.installments,
});

// An expense names what paid it: a card, which records no method, or an account.
function entryBody(ready: Ready) {
  if (ready.card !== undefined) {
    return { ...movementOf(ready), paidFrom: onCard(ready, ready.card), method: null };
  }
  const { accountId, method } = onAccount(ready);
  return { ...movementOf(ready), paidFrom: { type: "account" as const, accountId }, method };
}

// An income names the account beside it.
function incomeBody(ready: Ready) {
  return { ...movementOf(ready), ...onAccount(ready) };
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
