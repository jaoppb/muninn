// The Add and Amend entry form: its values, what the server refuses and sending them.
import { useRef, useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import { usePreferences } from "../../preferences/context.ts";
import type { Preferences } from "../../preferences/store.ts";
import { accountIdOf, type Item } from "../entries/requests.ts";
import type { Catalog } from "../items/requests.ts";
import { failureMessage } from "../messages.ts";
import { heldFailure } from "../refunds/refunded.ts";
import { useForm } from "../use-form.ts";
import {
  type Chosen,
  chosenOf,
  cleared,
  type Draft,
  type Errors,
  type FieldName,
  type Kind,
  problemsOf,
  useDraft,
} from "./draft.ts";
import { entryBody, incomeBody, type Ready, transferBody } from "./posting.ts";
import { registerExpense, registerIncome, registerTransfer } from "./requests.ts";
import { type Amending, useAmend } from "./use-amend.ts";
import { useCreate } from "./use-create.ts";
import { useLists } from "./use-lists.ts";

// Something chosen was archived or removed elsewhere: read the lists again.
const stale: ReadonlySet<string> = new Set([
  "unknown_account",
  "unknown_card",
  "card_archived",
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
  ["method_not_accepted", "method"],
  ["same_account", "to"],
  ["refund_exceeds_purchase", "amount"],
  ["refund_before_purchase", "date"],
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
  const check = (draft: Draft, chosen: Chosen): boolean => {
    const found = Object.entries(problemsOf(draft, chosen));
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
  const mark = (field: FieldName, message: string | undefined): void => {
    setErrors((before) => ({ ...before, [field]: message }));
  };
  const forget = (catalog: Catalog): void => mark(fields[catalog], undefined);
  const clear = (): void => {
    setErrors({});
    setAlert(undefined);
  };
  return { errors, alert, warn: setAlert, check, refuse, mark, forget, clear };
}

function useSend() {
  const api = useApi();
  return (id: string, ready: Ready): Promise<Outcome<unknown>> => {
    const { kind, placeId = "", sourceId = "" } = ready.values;
    if (kind === "transfer") {
      return registerTransfer(api, { id, ...transferBody(ready) });
    }
    return kind === "expense"
      ? registerExpense(api, { id, ...entryBody(ready), placeId })
      : registerIncome(api, { id, ...incomeBody(ready), sourceId });
  };
}

// What the next new entry preselects; a transfer records no method and keeps the account.
function remembering(before: Preferences, { values, account, card, method }: Ready): Preferences {
  if (values.kind === "transfer") {
    return before;
  }
  const spent = values.kind === "expense" && method !== undefined;
  const methods = { ...before.methods, ...(spent ? { expense: method } : {}) };
  const paid = card === undefined ? { account: account?.id } : { card: card.id };
  return { ...before, ...(JSON.parse(JSON.stringify(paid)) as Preferences), methods };
}

// The server has it: either it said so now, or an earlier answer was lost.
function accepted(outcome: Outcome<unknown>): boolean {
  if (outcome.ok) {
    return true;
  }
  return outcome.failure.kind === "api" && outcome.failure.code === "already_exists";
}

// The values once every name being looked up is found and nothing is missing.
async function settled(state: ReturnType<typeof useValues>): Promise<Ready | undefined> {
  await state.creating.settle();
  const values = state.draft.latest.current;
  const chosen = chosenOf(values, state.lists.lists, state.remembered);
  return state.problems.check(values, chosen) ? { ...chosen, values } : undefined;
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
    const outcome = await send(id, ready);
    if (!accepted(outcome)) {
      if (!outcome.ok) {
        await state.refuse(outcome.failure);
      }
      return false;
    }
    preferences.save(remembering(preferences.load(), ready));
    const { values, account, card, to, method } = ready;
    if (another) {
      setId(uuidV7());
      const paid = { accountId: account?.id, cardId: card?.id, toId: to?.id, method };
      state.draft.change(() => ({ ...cleared, ...paid }));
    }
    onSaved(values.kind, another);
    return true;
  };
}

// What the entry being amended already has, so that an archived one stays offered.
function idsOf(entry: Item | undefined): ReadonlySet<string> {
  if (entry === undefined) {
    return new Set();
  }
  const accountId = accountIdOf(entry);
  const card =
    entry.type === "expense" && entry.paidFrom.type === "credit_card"
      ? entry.paidFrom.cardId
      : undefined;
  const paid = [accountId, card].flatMap((id) => (id === undefined ? [] : [id]));
  if (entry.type === "transfer") {
    return new Set([...paid, entry.destinationAccountId, ...entry.tagIds]);
  }
  const who = entry.type === "expense" ? entry.placeId : entry.sourceId;
  return new Set([...paid, who, ...entry.tagIds]);
}

// What the form shows by id, which the lists must hold.
function shown({ placeId, sourceId, tagIds }: Draft) {
  const one = (id: string | undefined) => (id === undefined ? [] : [id]);
  return { places: one(placeId), sources: one(sourceId), tags: tagIds };
}

function useValues(entry?: Item, start?: Kind) {
  const preferences = usePreferences();
  const [remembered] = useState(() => (entry === undefined ? preferences.load() : undefined));
  const [kept] = useState(() => idsOf(entry));
  const draft = useDraft(entry, start);
  const { latest } = draft;
  const [chosen] = useState(() => () => shown(latest.current));
  const lists = useLists(chosen, kept);
  const problems = useProblems();
  const creating = useCreate({ lists, change: draft.change, forget: problems.forget });
  const refuse = async (failure: Failure): Promise<void> => {
    if (failure.kind === "api" && stale.has(failure.code)) {
      await lists.reload();
    }
    problems.refuse(entry === undefined ? failure : heldFailure(failure, entry, latest.current));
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

interface Opening {
  readonly amend?: Amending | undefined;
  // The kind a new entry starts on.
  readonly start?: Kind | undefined;
}

function useEntryForm(callbacks: Callbacks, { amend, start }: Opening) {
  const state = useValues(amend?.entry, start);
  const add = useSubmit(state, callbacks);
  const change = useAmend(state, amend, () => settled(state));
  const sender = useSender();
  const form = useForm(() => (amend === undefined ? add(sender.pressed.current) : change()));
  const chosen = chosenOf(state.draft.draft, state.lists.lists, state.remembered);
  return { ...state, ...chosen, form, ...sender };
}

type EntryForm = ReturnType<typeof useEntryForm>;

export { type Callbacks, type EntryForm, useEntryForm };
