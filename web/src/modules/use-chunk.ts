import { useEffect, useState } from "preact/hooks";
import type { Chunk } from "./chunk.ts";

type Loading<Value> =
  | { readonly status: "ready"; readonly value: Value }
  | { readonly status: "loading" }
  | { readonly status: "failed"; readonly retry: () => void };

// "Try again" fetches once more. A browser may keep the failure for as long as the page lives, so a
// second one reloads it. A caller that changes chunk must be remounted, with a key.
function useChunk<Value>(chunk: Chunk<Value>, reload: () => void): Loading<Value> {
  const [attempt, setAttempt] = useState(0);
  const [status, setStatus] = useState<"loading" | "arrived" | "failed">("loading");
  useEffect(() => {
    let wanted = true;
    const arrived = (): void => {
      if (wanted) {
        setStatus("arrived");
      }
    };
    const failed = (error: unknown): void => {
      console.error(error);
      if (!wanted) {
        return;
      }
      setStatus("failed");
      if (attempt > 0) {
        reload();
      }
    };
    if (chunk.loaded() === undefined) {
      chunk.load().then(arrived, failed);
    }
    return (): void => {
      wanted = false;
    };
  }, [chunk, reload, attempt]);
  const value = chunk.loaded();
  if (value !== undefined) {
    return { status: "ready", value };
  }
  if (status !== "failed") {
    return { status: "loading" };
  }
  const retry = (): void => {
    setStatus("loading");
    setAttempt((count) => count + 1);
  };
  return { status: "failed", retry };
}

export { type Loading, useChunk };
