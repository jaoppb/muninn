import { today } from "../../i18n/date.ts";
import type { EntryForm } from "./use-entry-form.ts";

// An entry being amended is not edited before its lists have arrived.
function waiting({ form, amending, lists }: EntryForm): boolean {
  return form.busy || (amending !== undefined && lists.lists.status !== "ready");
}

// Once a statement of a purchase has closed, what is billed no longer changes.
function billed({ amending }: EntryForm): boolean {
  const closing = amending?.kind === "expense" ? amending.statementClosingDate : null;
  return closing !== null && closing !== undefined && closing <= today();
}

// The amount, the date, the method and the card of a purchase.
function fixed(state: EntryForm): boolean {
  return waiting(state) || billed(state);
}

// The lists have arrived and hold no card.
function cardless({ lists }: EntryForm): boolean {
  return lists.lists.status === "ready" && lists.lists.cards.length === 0;
}

export { billed, cardless, fixed, waiting };
