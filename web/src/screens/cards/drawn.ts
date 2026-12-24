// A card as its face draws it.
import type { FilledCard } from "../../components/types.ts";
import { type Bank, shownColor, shownIcon } from "../accounts/requests.ts";
import type { Card } from "./requests.ts";

function faceOf(card: Card, banks: readonly Bank[]): FilledCard {
  return {
    known: banks.find((bank) => bank.id === card.bank.id)?.known,
    bank: card.bank.name,
    product: card.product ?? undefined,
    icon: shownIcon(card),
    color: shownColor(card),
    name: card.name,
    lastFour: card.lastFour ?? undefined,
    limit: card.limit,
    closingDay: card.closingDay,
    dueDay: card.dueDay,
  };
}

export { faceOf };
