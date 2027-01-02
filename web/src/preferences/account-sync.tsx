import { useLayoutEffect } from "preact/hooks";
import type { Api } from "../api/client.ts";
import { useSession } from "../session/context.ts";
import { useAccount } from "./account-context.ts";

// Tells the account who is signed in and what the server says about their preferences.
function AccountSync({ api }: { api: Api }): null {
  const account = useAccount();
  const { session } = useSession();
  useLayoutEffect(() => api.onPreferencesRevision(account.seen), [api, account]);
  useLayoutEffect(() => {
    if (session.status === "signedIn") {
      account.adopt(session.user.id, session.preferences);
    } else {
      account.end();
    }
  }, [account, session]);
  return null;
}

export { AccountSync };
