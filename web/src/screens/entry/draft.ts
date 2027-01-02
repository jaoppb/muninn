// The values of the form and what is wrong with them.
import { useRef, useState } from "preact/hooks";
import { today } from "../../i18n/date.ts";
import type { Methods } from "../../preferences/store.ts";
import type { Account } from "../accounts/requests.ts";
import type { Card } from "../cards/requests.ts";
import { accountIdOf, type Item } from "../entries/requests.ts";
import { mistyped } from "./installments.ts";
import { type Method, methodsFor } from "./method.ts";

type Kind = Item["type"];

interface Draft {
  kind: Kind;
  // `undefined` while the text is not an amount or a date.
  minorUnits: number | undefined;
  date: string | undefined;
  // The person's own choice; without one the account is preselected. A transfer leaves it.
  accountId: string | undefined;
  // Of an expense on a card: the card, and in how many installments.
  cardId: string | undefined;
  installments: number;
  // What was typed as that number; `installments` is the last valid one.
  installmentsText: string | undefined;
  // Where a transfer goes.
  toId: string | undefined;
  // The person's own choice; without one a new expense preselects the last one, and an income
  // does not say.
  method: Method | undefined;
  // Of a boleto: `dueText` without a `dueDate` is text that is not a date.
  dueDate: string | undefined;
  dueText: string;
  placeId: string | undefined;
  sourceId: string | undefined;
  tagIds: readonly string[];
  note: string;
}

type FieldName =
  | "amount"
  | "date"
  | "account"
  | "card"
  | "installments"
  | "to"
  | "method"
  | "due"
  | "place"
  | "source"
  | "tags"
  | "note";

type Errors = Partial<Record<FieldName, string>>;

type Problem =
  | "error.invalid_amount"
  | "account.date_invalid"
  | "entry.account_required"
  | "entry.card_required"
  | "entry.installments_range"
  | "entry.method_required"
  | "entry.place_required"
  | "entry.source_required";

type Problems = Partial<Record<FieldName, Problem>>;

// What the last saved entry used.
interface Remembered {
  readonly account?: string | undefined;
  readonly card?: string | undefined;
  readonly methods?: Methods | undefined;
}

// What is chosen, by the person or for them.
interface Chosen {
  readonly account: Account | undefined;
  readonly to: Account | undefined;
  readonly card: Card | undefined;
  readonly method: Method | undefined;
}

// What is cleared for the next entry: date, accounts, method and kind stay.
const cleared = {
  minorUnits: undefined,
  dueDate: undefined,
  dueText: "",
  installments: 1,
  installmentsText: undefined,
  placeId: undefined,
  sourceId: undefined,
  tagIds: [],
  note: "",
};

function blank(kind: Kind): Draft {
  const unchosen = {
    accountId: undefined,
    cardId: undefined,
    toId: undefined,
    method: undefined,
  };
  return { kind, date: today(), ...unchosen, ...cleared };
}

const sameCurrency = (one: Account, other: Account): boolean =>
  one.id !== other.id && one.balance.currency === other.balance.currency;

// Where a transfer from `from` can go.
function destinations(accounts: readonly Account[], from: Account | undefined): Account[] {
  return from === undefined ? [] : accounts.filter((account) => sameCurrency(from, account));
}

// The accounts a kind can be paid with: a transfer needs somewhere to go.
function payers(kind: Kind, accounts: readonly Account[]): readonly Account[] {
  return kind === "transfer"
    ? accounts.filter((account) => destinations(accounts, account).length > 0)
    : accounts;
}

// The chosen one, else the preferred one, else the only one there is.
function among<One extends { id: string }>(
  items: readonly One[],
  wanted: string | undefined,
): One | undefined {
  const found = items.find((item) => item.id === wanted);
  return found ?? (items.length === 1 ? items[0] : undefined);
}

// Nothing is guessed for an income. Amending an expense that records no method leaves the choice
// to the person.
function methodOf(draft: Draft, remembered: Remembered | undefined): Method | undefined {
  if (draft.kind === "transfer") {
    return;
  }
  const allowed = methodsFor(draft.kind);
  const own = allowed.find((method) => method === draft.method);
  if (own !== undefined || remembered === undefined || draft.kind === "income") {
    return own;
  }
  const last = remembered.methods?.expense;
  return allowed.find((method) => method === last) ?? "pix";
}

// What can pay.
interface Payers {
  readonly accounts: readonly Account[];
  readonly cards: readonly Card[];
}

// `remembered` is `undefined` when an entry is amended: nothing is chosen for it.
function chosenOf(draft: Draft, payable: Payers, remembered: Remembered | undefined): Chosen {
  const { accounts, cards } = payable;
  const method = methodOf(draft, remembered);
  const account = among(payers(draft.kind, accounts), draft.accountId ?? remembered?.account);
  const to =
    draft.kind === "transfer" ? among(destinations(accounts, account), draft.toId) : undefined;
  const card =
    method === "credit_card" ? among(cards, draft.cardId ?? remembered?.card) : undefined;
  return { account, to, method, card };
}

// What only an expense or an income can lack.
function entryProblems(draft: Draft, { method }: Chosen): Problems {
  const found: Problems = {};
  if (draft.kind === "expense" && method === undefined) {
    found.method = "entry.method_required";
  }
  if (method === "boleto" && draft.dueDate === undefined && draft.dueText !== "") {
    found.due = "account.date_invalid";
  }
  if (draft.kind === "expense" && draft.placeId === undefined) {
    found.place = "entry.place_required";
  }
  if (draft.kind === "income" && draft.sourceId === undefined) {
    found.source = "entry.source_required";
  }
  return found;
}

function problemsOf(draft: Draft, chosen: Chosen): Problems {
  const found: Problems = draft.kind === "transfer" ? {} : entryProblems(draft, chosen);
  if (draft.minorUnits === undefined || draft.minorUnits <= 0) {
    found.amount = "error.invalid_amount";
  }
  if (draft.date === undefined) {
    found.date = "account.date_invalid";
  }
  if (chosen.method === "credit_card") {
    if (chosen.card === undefined) {
      found.card = "entry.card_required";
    }
    if (mistyped(draft.installmentsText)) {
      found.installments = "entry.installments_range";
    }
  } else if (chosen.account === undefined) {
    found.account = "entry.account_required";
  }
  if (draft.kind === "transfer" && chosen.to === undefined) {
    found.to = "entry.account_required";
  }
  return found;
}

// How one that exists was paid; a card purchase records no method.
function paymentOf(entry: Exclude<Item, { type: "transfer" }>) {
  if (entry.type === "income") {
    return { method: entry.method };
  }
  const { paidFrom } = entry;
  return paidFrom.type === "account"
    ? { method: paidFrom.method }
    : {
        method: null,
        card: { cardId: paidFrom.cardId, installments: paidFrom.installments.count },
      };
}

// What only an expense or an income has, as one that exists fills it.
function detailsOf(entry: Item) {
  if (entry.type === "transfer") {
    return { toId: entry.destinationAccountId };
  }
  const { method, card } = paymentOf(entry);
  const onCard =
    card === undefined ? { method: method?.type } : { method: "credit_card" as const, ...card };
  return {
    ...onCard,
    dueDate: method?.type === "boleto" ? (method.dueDate ?? undefined) : undefined,
    placeId: entry.type === "expense" ? entry.placeId : undefined,
    sourceId: entry.type === "income" ? entry.sourceId : undefined,
  };
}

// The form as an entry that exists fills it.
function draftOf(entry: Item): Draft {
  return {
    ...blank(entry.type),
    minorUnits: entry.value.minorUnits,
    date: entry.date,
    accountId: accountIdOf(entry),
    ...detailsOf(entry),
    tagIds: entry.tagIds,
    note: entry.note ?? "",
  };
}

// The ref is current at once: an answer may arrive between a change and the next render.
function useDraft(entry?: Item, start: Kind = "expense") {
  const [draft, setDraft] = useState(() => (entry === undefined ? blank(start) : draftOf(entry)));
  const latest = useRef(draft);
  const change = (next: (before: Draft) => Partial<Draft>): void => {
    latest.current = { ...latest.current, ...next(latest.current) };
    setDraft(latest.current);
  };
  return { draft, latest, change };
}

export {
  type Chosen,
  chosenOf,
  cleared,
  type Draft,
  destinations,
  draftOf,
  type Errors,
  type FieldName,
  type Kind,
  payers,
  problemsOf,
  type Remembered,
  useDraft,
};
