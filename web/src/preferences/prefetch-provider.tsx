import type { ComponentChildren, VNode } from "preact";
import { useMemo } from "preact/hooks";
import { defaultPrefetch } from "./prefetch.ts";
import { type PrefetchChoice, PrefetchContext } from "./prefetch-context.ts";
import type { PreferencesStore } from "./store.ts";
import { useStored } from "./use-stored.ts";

interface Props {
  store: PreferencesStore;
  children: ComponentChildren;
}

function PrefetchProvider({ store, children }: Props): VNode {
  const prefetch = useStored(store).prefetch ?? defaultPrefetch;
  const value = useMemo<PrefetchChoice>(
    () => ({
      prefetch,
      setPrefetch(next): void {
        store.save({ ...store.load(), prefetch: next });
      },
    }),
    [prefetch, store],
  );
  return <PrefetchContext.Provider value={value}>{children}</PrefetchContext.Provider>;
}

export { PrefetchProvider };
