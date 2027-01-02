import { useLayoutEffect, useState } from "preact/hooks";
import type { Preferences, PreferencesStore } from "./store.ts";

// What the store holds, followed as it changes.
function useStored(store: PreferencesStore): Preferences {
  const [stored, setStored] = useState(() => store.load());
  useLayoutEffect(() => {
    const read = (): void => setStored(store.load());
    const stop = store.subscribe(read);
    // A child may have saved before this subscribed.
    read();
    return stop;
  }, [store]);
  return stored;
}

export { useStored };
