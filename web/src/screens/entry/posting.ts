// What the form's values are sent as, besides the id or version.
import type { Account } from "../accounts/requests.ts";
import type { Chosen, Draft } from "./draft.ts";
import { methodInput } from "./method.ts";

// The values once nothing is missing.
interface Ready extends Chosen {
  readonly values: Draft;
  readonly account: Account;
}

function movementOf({ values, account }: Ready) {
  return {
    value: { minorUnits: values.minorUnits ?? 0, currency: account.balance.currency },
    date: values.date ?? "",
    note: values.note.trim() === "" ? null : values.note,
    tagIds: [...values.tagIds],
  };
}

// An expense names what paid it: always an account here (#42 adds cards). An income names the
// account beside it.
function entryBody(ready: Ready) {
  const { values, account, method = "pix" } = ready;
  const paidFrom = { type: "account" as const, accountId: account.id };
  return { ...movementOf(ready), paidFrom, method: methodInput(method, values.dueDate) };
}

function incomeBody(ready: Ready) {
  const { paidFrom, ...rest } = entryBody(ready);
  return { ...rest, accountId: paidFrom.accountId };
}

function transferBody(ready: Ready) {
  const { account, to } = ready;
  return {
    ...movementOf(ready),
    sourceAccountId: account.id,
    destinationAccountId: to?.id ?? "",
  };
}

export { entryBody, incomeBody, type Ready, transferBody };
