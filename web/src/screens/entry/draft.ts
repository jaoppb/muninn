// The values of the form and what is wrong with them.
import { useRef, useState } from "preact/hooks";
import { today } from "../../i18n/date.ts";
import type { Methods } from "../../preferences/store.ts";
import type { Account } from "../accounts/requests.ts";
import { accountIdOf, type Item } from "../entries/requests.ts";
import { type Method, methodsFor } from "./method.ts";

type Kind = Item["kind"];

interface Draft {
  kind: Kind;
  // `undefined` while the text is not an amount or a date.
  minorUnits: number | undefined;
  date: string | undefined;
  // The person's own choice; without one the account is preselected. A transfer leaves it.
  accountId: string | undefined;
  // Where a transfer goes.
  toId: string | undefined;
  // The person's own choice; without one a new entry preselects the last one of its kind.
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
  "amount" | "date" | "account" | "to" | "method" | "due" | "place" | "source" | "tags" | "note";

type Errors = Partial<Record<FieldName, string>>;

type Problem =
  | "error.invalid_amount"
  | "account.date_invalid"
  | "entry.account_required"
  | "entry.method_required"
  | "entry.place_required"
  | "entry.source_required";

type Problems = Partial<Record<FieldName, Problem>>;

// What the last saved entry used.
interface Remembered {
  readonly account?: string | undefined;
  readonly methods?: Methods | undefined;
}

// What is chosen, by the person or for them.
interface Chosen {
  readonly account: Account | undefined;
  readonly to: Account | undefined;
  readonly method: Method | undefined;
}

// What is cleared for the next entry: date, accounts, method and kind stay.
const cleared = {
  minorUnits: undefined,
  dueDate: undefined,
  dueText: "",
  placeId: undefined,
  sourceId: undefined,
  tagIds: [],
  note: "",
};

function blank(kind: Kind): Draft {
  const unchosen = { accountId: undefined, toId: undefined, method: undefined };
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
function among(accounts: readonly Account[], wanted: string | undefined): Account | undefined {
  const found = accounts.find((account) => account.id === wanted);
  return found ?? (accounts.length === 1 ? accounts[0] : undefined);
}

// Amending an entry that records no method leaves the choice to the person.
function methodOf(draft: Draft, remembered: Remembered | undefined): Method | undefined {
  if (draft.kind === "transfer") {
    return;
  }
  const allowed = methodsFor(draft.kind);
  const own = allowed.find((method) => method === draft.method);
  if (own !== undefined || remembered === undefined) {
    return own;
  }
  const last = remembered.methods?.[draft.kind];
  return allowed.find((method) => method === last) ?? "pix";
}

// `remembered` is `undefined` when an entry is amended: nothing is chosen for it.
function chosenOf(
  draft: Draft,
  accounts: readonly Account[],
  remembered: Remembered | undefined,
): Chosen {
  const account = among(payers(draft.kind, accounts), draft.accountId ?? remembered?.account);
  const to =
    draft.kind === "transfer" ? among(destinations(accounts, account), draft.toId) : undefined;
  return { account, to, method: methodOf(draft, remembered) };
}

// What only an expense or an income can lack.
function entryProblems(draft: Draft, { method }: Chosen): Problems {
  const found: Problems = {};
  if (method === undefined) {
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
  if (chosen.account === undefined) {
    found.account = "entry.account_required";
  }
  if (draft.kind === "transfer" && chosen.to === undefined) {
    found.to = "entry.account_required";
  }
  return found;
}

// What only an expense or an income has, as one that exists fills it.
function detailsOf(entry: Item) {
  if (entry.kind === "transfer") {
    return { toId: entry.destinationAccountId };
  }
  const { method } = entry;
  return {
    method: method?.type,
    dueDate: method?.type === "boleto" ? (method.dueDate ?? undefined) : undefined,
    placeId: entry.kind === "expense" ? entry.placeId : undefined,
    sourceId: entry.kind === "income" ? entry.sourceId : undefined,
  };
}

// The form as an entry that exists fills it.
function draftOf(entry: Item): Draft {
  return {
    ...blank(entry.kind),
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
