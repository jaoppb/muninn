// Sending the new values of an entry, at the version that was seen.
import { useRef } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { useI18n } from "../../i18n/context.ts";
import type { Account } from "../accounts/requests.ts";
import { type Entry, outdated, readEntry } from "../entries/requests.ts";
import { type Draft, draftOf } from "./draft.ts";
import { amendExpense, amendIncome, paidByAccount, unchosenMethod } from "./requests.ts";

interface Amending {
  readonly entry: Entry;
  readonly onAmended: () => void;
  // The server holds another entry than the one shown: the list is read again.
  readonly onOutdated: () => void;
  // Voided meanwhile: nothing is left to amend.
  readonly onVoided: () => void;
}

interface State {
  readonly draft: { change: (next: () => Draft) => void };
  readonly problems: { warn: (message: string) => void };
  readonly refuse: (failure: Failure) => Promise<void>;
}

interface Ready {
  readonly values: Draft;
  readonly account: Account;
}

type Body = (
  draft: Draft,
  account: Account,
) => {
  value: { minorUnits: number; currency: string };
  date: string;
  accountId: string;
  note: string | null;
  tagIds: string[];
};

function useAmend(
  state: State,
  amend: Amending | undefined,
  settled: () => Promise<Ready | undefined>,
  bodyOf: Body,
): () => Promise<boolean> {
  const api = useApi();
  const { t } = useI18n();
  // The entry as last read: a refused change is retried from here.
  const seen = useRef(amend?.entry);
  const send = (entry: Entry, { values, account }: Ready): Promise<Outcome<unknown>> => {
    // Amending replaces every value, so the stored method is sent back (#41 lets it change).
    const method = entry.method ?? unchosenMethod;
    const posting = { ...bodyOf(values, account), method, version: entry.version };
    return entry.kind === "expense"
      ? amendExpense(api, entry.id, { ...paidByAccount(posting), placeId: values.placeId ?? "" })
      : amendIncome(api, entry.id, { ...posting, sourceId: values.sourceId ?? "" });
  };
  const showLatest = async (entry: Entry, failure: Failure): Promise<void> => {
    amend?.onOutdated();
    const latest = await readEntry(api, entry);
    if (!latest.ok) {
      await state.refuse(failure);
      return;
    }
    if (latest.data.voided) {
      amend?.onVoided();
      return;
    }
    seen.current = latest.data;
    state.draft.change(() => draftOf(latest.data));
    state.problems.warn(t("entries.changed"));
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
