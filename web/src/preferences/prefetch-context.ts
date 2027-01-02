import { createContext } from "preact";
import { useContext } from "preact/hooks";
import { defaultPrefetch, type Prefetch } from "./prefetch.ts";

interface PrefetchChoice {
  readonly prefetch: Prefetch;
  readonly setPrefetch: (prefetch: Prefetch) => void;
}

const PrefetchContext = createContext<PrefetchChoice>({
  prefetch: defaultPrefetch,
  setPrefetch: (): void => undefined,
});

const usePrefetchChoice = (): PrefetchChoice => useContext(PrefetchContext);

export { type PrefetchChoice, PrefetchContext, usePrefetchChoice };
