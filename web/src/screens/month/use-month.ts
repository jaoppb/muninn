// The month on screen: read on arrival, and again behind what is shown when something was saved.
import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { listAccounts } from "../accounts/requests.ts";
import { listNamed } from "../entry/requests.ts";
import { type Month, readMonth, type TagIcons } from "./requests.ts";

type Found =
  | { readonly status: "failed" }
  // Nothing was recorded in the month; with no open account nothing can be.
  | { readonly status: "empty"; readonly noAccount: boolean }
  | { readonly status: "ready"; readonly report: Month; readonly tagIcons: TagIcons };

type Listing = Found | { readonly status: "loading" };

const failed: Found = { status: "failed" };
const loading: Listing = { status: "loading" };

// The report names its tags without their icons. Without the list, each draws the default.
async function readTagIcons(api: Api): Promise<TagIcons> {
  const tags = await listNamed(api, "tags");
  return new Map(tags.ok ? tags.data.map((tag) => [tag.id, tag.icon]) : []);
}

async function find(api: Api, month: string): Promise<Found> {
  const read = await readMonth(api, month);
  if (!read.ok) {
    return failed;
  }
  const quiet = read.data.currencies.every(
    ({ income, expenses }) => income.minorUnits === 0 && expenses.minorUnits === 0,
  );
  if (!quiet) {
    return { status: "ready", report: read.data, tagIcons: await readTagIcons(api) };
  }
  // A month before the first account has no currency either: only the accounts can tell.
  const accounts = await listAccounts(api);
  return accounts.ok
    ? { status: "empty", noAccount: accounts.data.every((account) => account.archived) }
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
