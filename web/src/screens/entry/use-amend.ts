// Sending the new values of an entry, at the version that was seen.
import { useRef } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { useI18n } from "../../i18n/context.ts";
import { type Item, outdated, readEntry } from "../entries/requests.ts";
import { type Draft, draftOf } from "./draft.ts";
import { entryBody, incomeBody, type Ready, transferBody } from "./posting.ts";
import { amendExpense, amendIncome, amendTransfer } from "./requests.ts";

interface Amending {
  readonly entry: Item;
  readonly onAmended: () => void;
  // The server holds another entry than the one shown: the list is read again.
  readonly onOutdated: () => void;
  // Voided meanwhile: nothing is left to amend.
  readonly onVoided: () => void;
  // A card purchase with something left is refunded instead.
  readonly onRefund: () => void;
}

interface State {
  readonly draft: { change: (next: () => Draft) => void };
  readonly problems: { warn: (message: string) => void };
  readonly refuse: (failure: Failure) => Promise<void>;
}

// Amending replaces every value.
function useSendChange() {
  const api = useApi();
  return ({ id, type, version }: Item, ready: Ready): Promise<Outcome<unknown>> => {
    const seen = { id, version };
    if (type === "transfer") {
      return amendTransfer(api, seen, transferBody(ready));
    }
    const { placeId = "", sourceId = "" } = ready.values;
    return type === "expense"
      ? amendExpense(api, seen, { ...entryBody(ready), placeId })
      : amendIncome(api, seen, { ...incomeBody(ready), sourceId });
  };
}

function useAmend(
  state: State,
  amend: Amending | undefined,
  settled: () => Promise<Ready | undefined>,
): () => Promise<boolean> {
  const api = useApi();
  const { t } = useI18n();
  const send = useSendChange();
  // The entry as last read: a refused change is retried from here.
  const seen = useRef(amend?.entry);
  const showLatest = async (entry: Item, failure: Failure): Promise<void> => {
    amend?.onOutdated();
    const latest = await readEntry(api, entry);
    if (!latest.ok) {
      await state.refuse(failure);
      return;
    }
    if (latest.data.voidedAt !== null) {
      amend?.onVoided();
      return;
    }
    seen.current = latest.data;
    state.draft.change(() => draftOf(latest.data));
    state.problems.warn(t(entry.type === "transfer" ? "transfers.changed" : "entries.changed"));
  };
  return async () => {
    const entry = seen.current;
    const ready = entry === undefined ? undefined : await settled();
    if (entry === undefined || ready === undefined) {
      return false;
    }
    const outcome = await send(entry, ready);
    if (outcome.ok) {
      amend?.onAmended();
      return true;
    }
    const { failure } = outcome;
    if (failure.kind === "api" && outdated.has(failure.code)) {
      await showLatest(entry, failure);
    } else {
      await state.refuse(failure);
    }
    return false;
  };
}

export { type Amending, useAmend };
