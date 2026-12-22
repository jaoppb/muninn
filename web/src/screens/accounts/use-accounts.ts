// The accounts on screen: read on arrival, then kept up to date by what the person does.
import { useCallback, useEffect, useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { type Account, listAccounts } from "./requests.ts";

type Listing =
  | { readonly status: "loading" }
  | { readonly status: "failed" }
  | { readonly status: "ready"; readonly accounts: readonly Account[] };

interface Accounts {
  readonly listing: Listing;
  // From nothing, showing that it loads.
  readonly load: () => Promise<void>;
  // Behind what is shown, which stays when the server cannot answer.
  readonly refresh: () => Promise<void>;
  readonly add: (account: Account) => void;
  readonly replace: (account: Account) => void;
}

function useAccounts(): Accounts {
  const api = useApi();
  const [listing, setListing] = useState<Listing>({ status: "loading" });
  const load = useCallback(async (): Promise<void> => {
    setListing({ status: "loading" });
    const found = await listAccounts(api);
    setListing(found.ok ? { status: "ready", accounts: found.data } : { status: "failed" });
  }, [api]);
  const refresh = useCallback(async (): Promise<void> => {
    const found = await listAccounts(api);
    if (found.ok) {
      setListing({ status: "ready", accounts: found.data });
    }
  }, [api]);
  useEffect(() => {
    load();
  }, [load]);
  const change = useCallback((next: (accounts: readonly Account[]) => readonly Account[]): void => {
    setListing((before) =>
      before.status === "ready" ? { status: "ready", accounts: next(before.accounts) } : before,
    );
  }, []);
  const add = useCallback(
    (account: Account): void =>
      change((accounts) => [account, ...accounts.filter((other) => other.id !== account.id)]),
    [change],
  );
  const replace = useCallback(
    (account: Account): void =>
      change((accounts) => accounts.map((other) => (other.id === account.id ? account : other))),
    [change],
  );
  return { listing, load, refresh, add, replace };
}

export { useAccounts };
