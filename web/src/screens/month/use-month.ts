// The month on screen: read on arrival, and again behind what is shown when something was saved.
import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { listAccounts } from "../accounts/requests.ts";
import { withBankIcons } from "./bank-icons.ts";
import { type Month, readMonth } from "./requests.ts";

type Found =
  | { readonly status: "failed" }
  // Nothing was recorded in the month; with no open account nothing can be.
  | { readonly status: "empty"; readonly noAccount: boolean }
  | { readonly status: "ready"; readonly report: Month };

type Listing = Found | { readonly status: "loading" };

const failed: Found = { status: "failed" };
const loading: Listing = { status: "loading" };

async function find(api: Api, month: string): Promise<Found> {
  const [read, accounts] = await Promise.all([readMonth(api, month), listAccounts(api)]);
  if (!read.ok) {
    return failed;
  }
  // A month with something to pay or moved is not an empty one.
  const quiet = read.data.currencies.every(
    ({ income, expenses, statementsDue = [], transfers = [] }) =>
      income.minorUnits === 0 &&
      expenses.minorUnits === 0 &&
      statementsDue.length === 0 &&
      transfers.length === 0,
  );
  if (!quiet) {
    // Without the accounts the report still shows, with the icons it answers.
    return { status: "ready", report: withBankIcons(read.data, accounts.ok ? accounts.data : []) };
  }
  // A month before the first account has no currency either: only the accounts can tell.
  return accounts.ok
    ? { status: "empty", noAccount: accounts.data.every((account) => account.archivedAt !== null) }
    : failed;
}

interface Held {
  readonly month: string;
  readonly found: Found;
}

function useMonth(month: string, revision: number) {
  const api = useApi();
  const [held, setHeld] = useState<Held>();
  // Only the answer to the latest question counts.
  const asked = useRef(0);
  const read = useCallback(async (): Promise<void> => {
    asked.current += 1;
    const mine = asked.current;
    const found = await find(api, month);
    if (mine === asked.current) {
      // A server that cannot answer a refresh leaves what is shown.
      setHeld((before) =>
        found.status === "failed" && before?.month === month ? before : { month, found },
      );
    }
  }, [api, month]);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: a new revision reads again
  useEffect(() => {
    read();
  }, [read, revision]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: a new revision reads again
  const retry = (): void => {
    setHeld(undefined);
    read();
  };
  const listing: Listing = held?.month === month ? held.found : loading;
  return { listing, retry, refresh: read };
}

export { type Listing, useMonth };
