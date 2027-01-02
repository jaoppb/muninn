import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { Account } from "./account.ts";

const AccountContext = createContext<Account | undefined>(undefined);

function useAccount(): Account {
  const account = useContext(AccountContext);
  if (account === undefined) {
    throw new Error("useAccount needs an AccountContext");
  }
  return account;
}

export { AccountContext, useAccount };
