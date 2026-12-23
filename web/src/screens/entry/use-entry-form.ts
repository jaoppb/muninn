// The Add and Amend entry form: its values, what the server refuses and sending them.
import { useRef, useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import { usePreferences } from "../../preferences/context.ts";
import type { Account } from "../accounts/requests.ts";
import { accountIdOf, type Entry } from "../entries/requests.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import {
  accountOf,
  cleared,
  type Draft,
  type Errors,
  type FieldName,
  type Kind,
  problemsOf,
  useDraft,
} from "./draft.ts";
import {
  type Catalog,
  paidByAccount,
  registerExpense,
  registerIncome,
  unchosenMethod,
} from "./requests.ts";
import { type Amending, useAmend } from "./use-amend.ts";
import { useCreate } from "./use-create.ts";
import { useLists } from "./use-lists.ts";

// Something chosen was archived or removed elsewhere: read the lists again.
const stale: ReadonlySet<string> = new Set([
  "unknown_account",
  "account_archived",
  "currency_mismatch",
  "unknown_place",
  "place_archived",
  "unknown_source",
  "source_archived",
  "unknown_tag",
  "tag_archived",
]);

const blamed: ReadonlyMap<string, FieldName> = new Map([
  ["invalid_amount", "amount"],
  ["invalid_note", "note"],
  ["too_many_tags", "tags"],
]);

const fields: Record<Catalog, FieldName> = { places: "place", sources: "source", tags: "tags" };

interface Callbacks {
  // `another` keeps the dialog open for the next entry.
  readonly onSaved: (kind: Kind, another: boolean) => void;
}

function useProblems() {
  const { t } = useI18n();
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<string>();
  const check = (draft: Draft, account: Account | undefined): boolean => {
    const found = Object.entries(problemsOf(draft, account));
    setErrors(Object.fromEntries(found.map(([field, key]) => [field, t(key)])));
    setAlert(undefined);
    return found.length === 0;
  };
  const refuse = (failure: Failure): void => {
    const field = failure.kind === "api" ? blamed.get(failure.code) : undefined;
    if (field === undefined) {
      setAlert(failureMessage(failure, t));
    } else {
      setErrors({ [field]: failureMessage(failure, t) });
    }
  };
  const report = (catalog: Catalog, failure: Failure | undefined): void => {
    const message = failure === undefined ? undefined : failureMessage(failure, t);
    setErrors((before) => ({ ...before, [fields[catalog]]: message }));
  };
  const clear = (): void => {
    setErrors({});
    setAlert(undefined);
  };
  return { errors, alert, warn: setAlert, check, refuse, report, clear };
}

// What both a new entry and a changed one send, besides its id or version.
function bodyOf(draft: Draft, account: Account) {
  const value = { minorUnits: draft.minorUnits ?? 0, currency: account.balance.currency };
  const note = draft.note.trim() === "" ? null : draft.note;
  const tagIds = [...draft.tagIds];
  return { value, date: draft.date ?? "", accountId: account.id, note, tagIds };
}

function useSend() {
  const api = useApi();
  return (id: string, draft: Draft, account: Account): Promise<Outcome<unknown>> => {
    const posting = { id, ...bodyOf(draft, account), method: unchosenMethod };
    return draft.kind === "expense"
      ? registerExpense(api, { ...paidByAccount(posting), placeId: draft.placeId ?? "" })
      : registerIncome(api, { ...posting, sourceId: draft.sourceId ?? "" });
  };
}

// The server has it: either it said so now, or an earlier answer was lost.
function accepted(outcome: Outcome<unknown>): boolean {
  if (outcome.ok) {
    return true;
  }
  return outcome.failure.kind === "api" && outcome.failure.code === "already_exists";
}

// The values once every name being created is saved and nothing is missing.
async function settled(state: ReturnType<typeof useValues>) {
  if (!(await state.creating.settle())) {
    return;
  }
  const values = state.draft.latest.current;
  const account = accountOf(values, state.lists.lists, state.remembered);
  return state.problems.check(values, account) && account !== undefined
    ? { values, account }
    : undefined;
}

function useSubmit(
  state: ReturnType<typeof useValues>,
  { onSaved }: Callbacks,
): (another: boolean) => Promise<boolean> {
  const send = useSend();
  const preferences = usePreferences();
  // One id until the server has the entry, so sending twice records it once.
  const [id, setId] = useState(() => uuidV7());
  return async (another) => {
    const ready = await settled(state);
    if (ready === undefined) {
      return false;
    }
    const { values, account } = ready;
    const outcome = await send(id, values, account);
    if (!accepted(outcome)) {
      if (!outcome.ok) {
        await state.refuse(outcome.failure);
      }
      return false;
    }
    preferences.save({ ...preferences.load(), account: account.id });
    if (another) {
      setId(uuidV7());
      state.draft.change(() => ({ ...cleared, accountId: account.id }));
    }
    onSaved(values.kind, another);
    return true;
  };
}

// What the entry being amended already has, so that an archived one stays offered.
function idsOf(entry: Entry | undefined): ReadonlySet<string> {
  if (entry === undefined) {
    return new Set();
  }
  const who = entry.kind === "expense" ? entry.placeId : entry.sourceId;
  const accountId = accountIdOf(entry);
  const paid = accountId === undefined ? [] : [accountId];
  return new Set([...paid, who, ...entry.tagIds]);
}

function useValues(entry?: Entry) {
  const preferences = usePreferences();
  const [remembered] = useState(() =>
    entry === undefined ? preferences.load().account : undefined,
  );
  const [kept] = useState(() => idsOf(entry));
  const lists = useLists(kept);
  const draft = useDraft(entry);
  const problems = useProblems();
  const creating = useCreate({ lists, change: draft.change, report: problems.report });
  const refuse = async (failure: Failure): Promise<void> => {
    if (failure.kind === "api" && stale.has(failure.code)) {
      await lists.reload();
    }
    problems.refuse(failure);
  };
  return { remembered, lists, draft, problems, creating, refuse, amending: entry };
}

// Which button sends; Enter is always Save. The form is sent before the next render, so what it
// reads is a ref and only the spinner follows the state.
function useSender() {
  const pressed = useRef(false);
  const [another, setAnother] = useState(false);
  const press = (next: boolean): void => {
    pressed.current = next;
    setAnother(next);
  };
  return { pressed, another, press };
}

function useEntryForm(callbacks: Callbacks, amend?: Amending) {
  const state = useValues(amend?.entry);
  const add = useSubmit(state, callbacks);
  const change = useAmend(state, amend, () => settled(state), bodyOf);
  const sender = useSender();
  const form = useForm(() => (amend === undefined ? add(sender.pressed.current) : change()));
  const account = accountOf(state.draft.draft, state.lists.lists, state.remembered);
  return { ...state, account, form, ...sender };
}

type EntryForm = ReturnType<typeof useEntryForm>;

export { type Callbacks, type EntryForm, useEntryForm };
