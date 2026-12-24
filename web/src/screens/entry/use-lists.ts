// What the form chooses from: the open accounts, and the places, sources and tags it holds.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { type Account, listAccounts } from "../accounts/requests.ts";
import { type Card, listCards } from "../cards/requests.ts";
import { type Catalog, type Item, newestItems, readItem } from "../items/requests.ts";

// Newest first: what a picker offers before anything is typed, then what was asked for by id.
type Catalogs = Record<Catalog, readonly Item[]>;

interface Lists extends Catalogs {
  readonly status: "loading" | "failed" | "ready";
  readonly accounts: readonly Account[];
  readonly cards: readonly Card[];
}

const nothing = { accounts: [], cards: [], places: [], sources: [], tags: [] };

// The ids an amended entry already has: offered even when archived.
type Kept = ReadonlySet<string>;

// The ids the form shows now, by catalog.
type Chosen = () => Record<Catalog, readonly string[]>;

const none: Kept = new Set();

// The newest active ones and every `wanted` one; `undefined` when the server cannot answer.
async function fetchCatalog(
  api: Api,
  catalog: Catalog,
  wanted: readonly string[],
): Promise<Item[] | undefined> {
  const newest = await newestItems(api, catalog);
  if (!newest.ok) {
    return;
  }
  const missing = wanted.filter((id) => !newest.data.some((item) => item.id === id));
  const read = await Promise.all(missing.map((id) => readItem(api, catalog, id)));
  const gone = read.every(
    (one) => one.ok || (one.failure.kind === "api" && one.failure.code === "not_found"),
  );
  return gone ? [...newest.data, ...read.flatMap((one) => (one.ok ? [one.data] : []))] : undefined;
}

async function fetchLists(api: Api, chosen: Chosen, kept: Kept): Promise<Lists | undefined> {
  const ids = chosen();
  const wanted = (catalog: Catalog) => [...new Set(ids[catalog])];
  const [accounts, cards, places, sources, tags] = await Promise.all([
    listAccounts(api),
    listCards(api),
    fetchCatalog(api, "places", wanted("places")),
    fetchCatalog(api, "sources", wanted("sources")),
    fetchCatalog(api, "tags", wanted("tags")),
  ]);
  if (!(accounts.ok && cards.ok && places && sources && tags)) {
    return;
  }
  const offered = <One extends { id: string; archivedAt: string | null }>(items: One[]): One[] =>
    items.filter((item) => item.archivedAt === null || kept.has(item.id));
  return {
    status: "ready",
    accounts: offered(accounts.data),
    cards: offered(cards.data),
    places: offered(places),
    sources: offered(sources),
    tags: offered(tags),
  };
}

const without = (items: readonly Item[], id: string) => items.filter((other) => other.id !== id);

function useLists(chosen: Chosen, kept: Kept = none) {
  const api = useApi();
  const [lists, setLists] = useState<Lists>({ status: "loading", ...nothing });
  // Behind what is shown, which stays when the server cannot answer.
  const reload = useCallback(async (): Promise<Lists | undefined> => {
    const found = await fetchLists(api, chosen, kept);
    if (found !== undefined) {
      setLists(found);
    }
    return found;
  }, [api, kept, chosen]);
  const load = useCallback(async (): Promise<void> => {
    setLists({ status: "loading", ...nothing });
    if ((await reload()) === undefined) {
      setLists({ status: "failed", ...nothing });
    }
  }, [reload]);
  useEffect(() => {
    load();
  }, [load]);
  // A new or restored one is the newest.
  const put = (catalog: Catalog, item: Item): void =>
    setLists((before) => ({ ...before, [catalog]: [item, ...without(before[catalog], item.id)] }));
  // One picked from a search keeps its place, or goes last.
  const keep = (catalog: Catalog, item: Item): void =>
    setLists((before) =>
      before[catalog].some((other) => other.id === item.id)
        ? before
        : { ...before, [catalog]: [...before[catalog], item] },
    );
  return { lists, load, reload, put, keep };
}

export { type Lists, useLists };
