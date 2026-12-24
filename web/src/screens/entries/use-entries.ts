// The pages of the list: read when the filters change, read again behind what is shown after a
// change, and extended by "Load more".
import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { type Filters, searchOf } from "./filters.ts";
import { anyEntry, type Item, listEntries } from "./requests.ts";

interface Loaded {
  readonly items: readonly Item[];
  readonly next: string | null;
  readonly pages: number;
  // With nothing listed: whether anything was ever recorded.
  readonly recorded: boolean;
}

type Listing =
  | { readonly status: "loading" }
  | { readonly status: "failed" }
  | ({ readonly status: "ready" } & Loaded);

type More = "idle" | "loading" | "failed";

async function readPages(
  api: Api,
  filters: Filters,
  wanted: number,
  before?: Loaded,
): Promise<Loaded | undefined> {
  const page = await listEntries(api, filters, before?.next ?? undefined);
  if (!page.ok) {
    return;
  }
  const items = [...(before?.items ?? []), ...page.data.items];
  const read = { items, next: page.data.next, pages: (before?.pages ?? 0) + 1, recorded: true };
  return read.next !== null && read.pages < wanted ? readPages(api, filters, wanted, read) : read;
}

async function find(api: Api, filters: Filters, pages: number): Promise<Listing> {
  const read = await readPages(api, filters, pages);
  if (read === undefined) {
    return { status: "failed" };
  }
  if (read.items.length > 0) {
    return { status: "ready", ...read };
  }
  const any = await anyEntry(api, filters.tab);
  return any.ok
    ? { status: "ready", ...read, recorded: any.data.items.length > 0 }
    : { status: "failed" };
}

interface Held {
  readonly key: string;
  readonly listing: Listing;
}

// Only the answer to the latest question counts.
function useLatest() {
  const asked = useRef(0);
  return useCallback(() => {
    asked.current += 1;
    const mine = asked.current;
    return (): boolean => mine === asked.current;
  }, []);
}

function useEntries(filters: Filters, revision: number) {
  const api = useApi();
  const key = searchOf(filters).toString();
  const [held, setHeld] = useState<Held>();
  const [more, setMore] = useState<More>("idle");
  const latest = useLatest();
  const shown = useRef<Held | undefined>(held);
  shown.current = held;
  const wanted = useRef(filters);
  wanted.current = filters;
  const read = useCallback(async (): Promise<void> => {
    const current = latest();
    const before = shown.current?.key === key ? shown.current.listing : undefined;
    const pages = before?.status === "ready" ? before.pages : 1;
    setMore("idle");
    const listing = await find(api, wanted.current, pages);
    if (current()) {
      // A server that cannot answer a refresh leaves what is shown.
      const kept = listing.status === "failed" && before?.status === "ready";
      setHeld({ key, listing: kept ? before : listing });
    }
  }, [api, key, latest]);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: a new revision reads again
  useEffect(() => {
    read();
  }, [read, revision]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: a new revision reads again
  const listing: Listing = held?.key === key ? held.listing : { status: "loading" };
  const loadMore = async (): Promise<void> => {
    if (listing.status !== "ready" || listing.next === null) {
      return;
    }
    const current = latest();
    setMore("loading");
    const longer = await readPages(api, filters, listing.pages + 1, listing);
    if (current()) {
      setMore(longer === undefined ? "failed" : "idle");
      if (longer !== undefined) {
        setHeld({ key, listing: { status: "ready", ...longer } });
      }
    }
  };
  const retry = (): void => {
    setHeld(undefined);
    read();
  };
  return { listing, more, loadMore, retry, refresh: read };
}

export { type Listing, type More, useEntries };
