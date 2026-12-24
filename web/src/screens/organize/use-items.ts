// The items on screen: read on arrival, then kept up to date by what the person does.
import { useCallback, useEffect, useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import type { Collection, Item } from "./collection.ts";

type Listing =
  | { readonly status: "loading" }
  | { readonly status: "failed" }
  | { readonly status: "ready"; readonly items: readonly Item[] };

interface Items {
  readonly listing: Listing;
  // From nothing, showing that it loads.
  readonly load: () => Promise<void>;
  // Behind what is shown, which stays when the server cannot answer.
  readonly refresh: () => Promise<void>;
  // Adds the item, or replaces the one with its id.
  readonly put: (item: Item) => void;
}

function useItems({ calls }: Collection): Items {
  const api = useApi();
  const [listing, setListing] = useState<Listing>({ status: "loading" });
  const load = useCallback(async (): Promise<void> => {
    setListing({ status: "loading" });
    const found = await calls.list(api);
    setListing(found.ok ? { status: "ready", items: found.data } : { status: "failed" });
  }, [api, calls]);
  const refresh = useCallback(async (): Promise<void> => {
    const found = await calls.list(api);
    if (found.ok) {
      setListing({ status: "ready", items: found.data });
    }
  }, [api, calls]);
  useEffect(() => {
    load();
  }, [load]);
  const put = useCallback((item: Item): void => {
    setListing((before) =>
      before.status === "ready"
        ? { status: "ready", items: [...before.items.filter(({ id }) => id !== item.id), item] }
        : before,
    );
  }, []);
  return { listing, load, refresh, put };
}

export { type Items, useItems };
