// What names the rows and fills the filters: every account, place, source and tag, archived too.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import type { Named } from "../../components/shared/use-combobox.ts";
import { type Account, listAccounts } from "../accounts/requests.ts";
import { listNamed } from "../entry/requests.ts";

interface Names {
  readonly accounts: readonly Account[];
  readonly places: readonly Named[];
  readonly sources: readonly Named[];
  readonly tags: readonly Named[];
}

type Known =
  { readonly status: "loading" | "failed" } | { readonly status: "ready"; readonly names: Names };

async function fetchNames(api: Api): Promise<Names | undefined> {
  const [accounts, places, sources, tags] = await Promise.all([
    listAccounts(api),
    listNamed(api, "places"),
    listNamed(api, "sources"),
    listNamed(api, "tags"),
  ]);
  return accounts.ok && places.ok && sources.ok && tags.ok
    ? { accounts: accounts.data, places: places.data, sources: sources.data, tags: tags.data }
    : undefined;
}

function useNames(revision: number) {
  const api = useApi();
  const [known, setKnown] = useState<Known>({ status: "loading" });
  const read = useCallback(async (): Promise<void> => {
    const names = await fetchNames(api);
    setKnown((before) => {
      if (names !== undefined) {
        return { status: "ready", names };
      }
      return before.status === "ready" ? before : { status: "failed" };
    });
  }, [api]);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: a new revision reads again
  useEffect(() => {
    read();
  }, [read, revision]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: a new revision reads again
  const retry = (): void => {
    setKnown({ status: "loading" });
    read();
  };
  return { known, retry, refresh: read };
}

export { type Known, type Names, useNames };
