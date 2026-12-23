// The values of the form, what is wrong with them and what is sent.
import { useRef, useState } from "preact/hooks";
import { today } from "../../i18n/date.ts";
import type { Account } from "../accounts/requests.ts";
import { accountIdOf, type Entry } from "../entries/requests.ts";
import type { Lists } from "./use-lists.ts";

type Kind = "expense" | "income";

interface Draft {
  kind: Kind;
  // `undefined` while the text is not an amount or a date.
  minorUnits: number | undefined;
  date: string | undefined;
  // The person's own choice; without one the account is preselected.
  accountId: string | undefined;
  placeId: string | undefined;
  sourceId: string | undefined;
  tagIds: readonly string[];
  note: string;
}

type FieldName = "amount" | "date" | "account" | "place" | "source" | "tags" | "note";

type Errors = Partial<Record<FieldName, string>>;

type Problem =
  | "error.invalid_amount"
  | "account.date_invalid"
  | "entry.account_required"
  | "entry.place_required"
  | "entry.source_required";

type Problems = Partial<Record<FieldName, Problem>>;

// What is cleared for the next entry: date, account and kind stay.
const cleared = {
  minorUnits: undefined,
  placeId: undefined,
  sourceId: undefined,
  tagIds: [],
  note: "",
};

function blank(): Draft {
  return { kind: "expense", date: today(), accountId: undefined, ...cleared };
}

// The chosen account, else the last one used, else the only one there is.
function accountOf(draft: Draft, lists: Lists, remembered: string | undefined) {
  const wanted = draft.accountId ?? remembered;
  const found = lists.accounts.find((account) => account.id === wanted);
  return found ?? (lists.accounts.length === 1 ? lists.accounts[0] : undefined);
}

function problemsOf(draft: Draft, account: Account | undefined): Problems {
  const found: Problems = {};
  if (draft.minorUnits === undefined || draft.minorUnits <= 0) {
    found.amount = "error.invalid_amount";
  }
  if (draft.date === undefined) {
    found.date = "account.date_invalid";
  }
  if (account === undefined) {
    found.account = "entry.account_required";
  }
  if (draft.kind === "expense" && draft.placeId === undefined) {
    found.place = "entry.place_required";
  }
  if (draft.kind === "income" && draft.sourceId === undefined) {
    found.source = "entry.source_required";
  }
  return found;
}

// The form as an entry that exists fills it.
function draftOf(entry: Entry): Draft {
  return {
    kind: entry.kind,
    minorUnits: entry.value.minorUnits,
    date: entry.date,
    accountId: accountIdOf(entry),
    placeId: entry.kind === "expense" ? entry.placeId : undefined,
    sourceId: entry.kind === "income" ? entry.sourceId : undefined,
    tagIds: entry.tagIds,
    note: entry.note ?? "",
  };
}

// The ref is current at once: an answer may arrive between a change and the next render.
function useDraft(entry?: Entry) {
  const [draft, setDraft] = useState(() => (entry === undefined ? blank() : draftOf(entry)));
  const latest = useRef(draft);
  const change = (next: (before: Draft) => Partial<Draft>): void => {
    latest.current = { ...latest.current, ...next(latest.current) };
    setDraft(latest.current);
  };
  return { draft, latest, change };
}

export {
  accountOf,
  cleared,
  type Draft,
  draftOf,
  type Errors,
  type FieldName,
  type Kind,
  problemsOf,
  useDraft,
};
