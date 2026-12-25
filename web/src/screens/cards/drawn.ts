// A card as its face draws it.
import type { FilledCard } from "../../components/types.ts";
import { type Bank, shownColor, shownIcon } from "../accounts/requests.ts";
import { bankedOf, type Card } from "./requests.ts";

function faceOf(card: Card, banks: readonly Bank[]): FilledCard {
  const banked = bankedOf(card);
  return {
    known: banks.find((bank) => bank.id === card.issuer.bank.id)?.known,
    bank: card.issuer.bank.name,
    product: card.issuer.product ?? undefined,
    icon: shownIcon(banked),
    color: shownColor(banked),
    name: card.name,
    lastFour: card.issuer.lastFour ?? undefined,
    limit: card.limit,
    closingDay: card.cycle.closingDay,
    dueDay: card.cycle.dueDay,
  };
}

export { faceOf };
