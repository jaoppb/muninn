// Fetches the other pages and the entry dialog once the browser is idle, if this device allows it.
import { useEffect } from "preact/hooks";
import { mayPrefetch, type Network } from "../preferences/prefetch.ts";
import { usePrefetchChoice } from "../preferences/prefetch-context.ts";
import { type Modules, useModules } from "./modules.ts";

// Where `requestIdleCallback` is missing, a moment after the page is up.
const idleDelay = 2000;

function whenIdle(task: () => void): () => void {
  if (typeof globalThis.requestIdleCallback === "function") {
    const handle = globalThis.requestIdleCallback(task);
    return (): void => globalThis.cancelIdleCallback(handle);
  }
  const handle = globalThis.setTimeout(task, idleDelay);
  return (): void => globalThis.clearTimeout(handle);
}

// A failure here is no failure of the page: its first use asks again.
function fetchAhead({ chunks }: Modules): void {
  const { signIn: _, signUp: __, ...signedIn } = chunks;
  for (const chunk of Object.values(signedIn)) {
    chunk.load().catch((error: unknown) => console.error(error));
  }
}

const networkOf = (): Network | undefined =>
  (globalThis.navigator as Navigator & { connection?: Network }).connection;

function usePrefetch(): void {
  const { prefetch } = usePrefetchChoice();
  const modules = useModules();
  useEffect(() => {
    if (!mayPrefetch(prefetch, networkOf())) {
      return;
    }
    return whenIdle(() => fetchAhead(modules));
  }, [prefetch, modules]);
}

export { usePrefetch };
