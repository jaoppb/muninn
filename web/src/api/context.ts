// The API the screens call: the one the session keeps the CSRF token of.
import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { Api } from "./client.ts";

const ApiContext = createContext<Api | undefined>(undefined);

function useApi(): Api {
  const value = useContext(ApiContext);
  if (value === undefined) {
    throw new Error("useApi needs an ApiContext");
  }
  return value;
}

export { ApiContext, useApi };
