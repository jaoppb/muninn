// What the form chooses from: the open accounts, places, sources and tags.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import type { Named } from "../../components/shared/use-combobox.ts";
import { type Account, listAccounts } from "../accounts/requests.ts";
import { type Catalog, listNamed } from "./requests.ts";

type Catalogs = Record<Catalog, readonly Named[]>;

interface Lists extends Catalogs {
  readonly status: "loading" | "failed" | "ready";
  readonly accounts: readonly Account[];
}

const nothing = { accounts: [], places: [], sources: [], tags: [] };

async function fetchLists(api: Api): Promise<Lists | undefined> {
  const [accounts, places, sources, tags] = await Promise.all([
    listAccounts(api),
    listNamed(api, "places"),
    listNamed(api, "sources"),
    listNamed(api, "tags"),
  ]);
  if (!(accounts.ok && places.ok && sources.ok && tags.ok)) {
    return;
  }
  return {
    status: "ready",
    accounts: accounts.data.filter((account) => !account.archived),
    places: places.data,
    sources: sources.data,
    tags: tags.data,
  };
}

function useLists() {
  const api = useApi();
  const [lists, setLists] = useState<Lists>({ status: "loading", ...nothing });
  // Behind what is shown, which stays when the server cannot answer.
  const reload = useCallback(async (): Promise<Lists | undefined> => {
    const found = await fetchLists(api);
    if (found !== undefined) {
      setLists(found);
    }
    return found;
  }, [api]);
  const load = useCallback(async (): Promise<void> => {
    setLists({ status: "loading", ...nothing });
    if ((await reload()) === undefined) {
      setLists({ status: "failed", ...nothing });
    }
  }, [reload]);
  useEffect(() => {
    load();
  }, [load]);
  const put = (catalog: Catalog, item: Named): void =>
    setLists((before) => ({
      ...before,
      [catalog]: [item, ...before[catalog].filter((other) => other.id !== item.id)],
    }));
  const drop = (catalog: Catalog, id: string): void =>
    setLists((before) => ({
      ...before,
      [catalog]: before[catalog].filter((other) => other.id !== id),
    }));
  return { lists, load, reload, put, drop };
}

export { type Lists, useLists };
