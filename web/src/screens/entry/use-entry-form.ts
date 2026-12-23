// The Add entry form: its values, what the server refuses and sending them.
import { useRef, useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import { usePreferences } from "../../preferences/context.ts";
import type { Account } from "../accounts/requests.ts";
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
import { type Catalog, registerExpense, registerIncome } from "./requests.ts";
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
  const [alert, setAlert] = useState<Failure>();
  const check = (draft: Draft, account: Account | undefined): boolean => {
    const found = Object.entries(problemsOf(draft, account));
    setErrors(Object.fromEntries(found.map(([field, key]) => [field, t(key)])));
    setAlert(undefined);
    return found.length === 0;
  };
  const refuse = (failure: Failure): void => {
    const field = failure.kind === "api" ? blamed.get(failure.code) : undefined;
    if (field === undefined) {
      setAlert(failure);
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
  return { errors, alert, check, refuse, report, clear };
}

function useSend() {
  const api = useApi();
  return (id: string, draft: Draft, account: Account): Promise<Outcome<unknown>> => {
    const value = { minorUnits: draft.minorUnits ?? 0, currency: account.balance.currency };
    const note = draft.note.trim() === "" ? null : draft.note;
    const posting = { id, value, date: draft.date ?? "", accountId: account.id, note };
    const tagIds = [...draft.tagIds];
    return draft.kind === "expense"
      ? registerExpense(api, { ...posting, tagIds, placeId: draft.placeId ?? "" })
      : registerIncome(api, { ...posting, tagIds, sourceId: draft.sourceId ?? "" });
  };
}

// The server has it: either it said so now, or an earlier answer was lost.
function accepted(outcome: Outcome<unknown>): boolean {
  if (outcome.ok) {
    return true;
  }
  return outcome.failure.kind === "api" && outcome.failure.code === "already_exists";
}

function useSubmit(
  state: ReturnType<typeof useValues>,
  { onSaved }: Callbacks,
): (another: boolean) => Promise<boolean> {
  const { lists, draft, problems, remembered } = state;
  const send = useSend();
  const preferences = usePreferences();
  // One id until the server has the entry, so sending twice records it once.
  const [id, setId] = useState(() => uuidV7());
  return async (another) => {
    if (!(await state.creating.settle())) {
      return false;
    }
    const values = draft.latest.current;
    const account = accountOf(values, lists.lists, remembered);
    if (!problems.check(values, account) || account === undefined) {
      return false;
    }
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
      draft.change(() => ({ ...cleared, accountId: account.id }));
    }
    onSaved(values.kind, another);
    return true;
  };
}

function useValues() {
  const preferences = usePreferences();
  const [remembered] = useState(() => preferences.load().account);
  const lists = useLists();
  const draft = useDraft();
  const problems = useProblems();
  const creating = useCreate({ lists, change: draft.change, report: problems.report });
  const refuse = async (failure: Failure): Promise<void> => {
    if (failure.kind === "api" && stale.has(failure.code)) {
      await lists.reload();
    }
    problems.refuse(failure);
  };
  return { remembered, lists, draft, problems, creating, refuse };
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

function useEntryForm(callbacks: Callbacks) {
  const state = useValues();
  const submit = useSubmit(state, callbacks);
  const sender = useSender();
  const form = useForm(() => submit(sender.pressed.current));
  const account = accountOf(state.draft.draft, state.lists.lists, state.remembered);
  return { ...state, account, form, ...sender };
}

type EntryForm = ReturnType<typeof useEntryForm>;

export { type EntryForm, useEntryForm };
