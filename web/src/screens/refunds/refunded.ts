// What the refunds of a purchase hold in place.
import type { Failure } from "../../api/client.ts";
import type { Money } from "../../i18n/money.ts";
import type { Item } from "../entries/requests.ts";

const balanceOf = (entry: Item) =>
  entry.type === "expense" && entry.paidFrom.type === "credit_card"
    ? entry.paidFrom.refunds
    : undefined;

// `undefined` unless something of the entry was refunded.
function refundedOf(entry: Item): Money | undefined {
  const balance = balanceOf(entry);
  return balance !== undefined && balance.refunded.minorUnits > 0 ? balance.refunded : undefined;
}

// Only a card purchase with something left takes a refund.
function refundable(entry: Item): boolean {
  const balance = balanceOf(entry);
  return entry.voidedAt === null && balance !== undefined && balance.refundable.minorUnits > 0;
}

interface Changed {
  readonly minorUnits: number | undefined;
  readonly date: string | undefined;
  readonly cardId: string | undefined;
}

const sameCard = (entry: Item, cardId: string | undefined): boolean =>
  entry.type === "expense" &&
  entry.paidFrom.type === "credit_card" &&
  entry.paidFrom.cardId === cardId;

// The server refuses every change a refund holds in place with one code. With the card kept, the
// amount or the date that was changed says which field it is about.
function heldFailure(failure: Failure, entry: Item, changed: Changed): Failure {
  const { minorUnits = 0, date, cardId } = changed;
  if (failure.kind !== "api" || failure.code !== "expense_refunded" || !sameCard(entry, cardId)) {
    return failure;
  }
  if (minorUnits < (refundedOf(entry)?.minorUnits ?? 0)) {
    return { ...failure, code: "refund_exceeds_purchase" };
  }
  return date === entry.date ? failure : { ...failure, code: "refund_before_purchase" };
}

export { heldFailure, refundable, refundedOf };
