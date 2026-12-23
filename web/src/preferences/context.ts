import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { PreferencesStore } from "./store.ts";

const PreferencesContext = createContext<PreferencesStore | undefined>(undefined);

function usePreferences(): PreferencesStore {
  const store = useContext(PreferencesContext);
  if (store === undefined) {
    throw new Error("usePreferences needs a PreferencesContext");
  }
  return store;
}

export { PreferencesContext, usePreferences };
