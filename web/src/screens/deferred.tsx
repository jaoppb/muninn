// What shows while a part of the app is on its way, and when it cannot be fetched.
import type { ComponentChildren, VNode } from "preact";
import type { Chunk } from "../modules/chunk.ts";
import { useChunk } from "../modules/use-chunk.ts";
import { useModules } from "./modules.ts";

interface Props<Value> {
  chunk: Chunk<Value>;
  pending: VNode;
  failed: (retry: () => void) => VNode;
  children: (value: Value) => ComponentChildren;
}

// Give it a key that changes with the chunk.
function Deferred<Value>({ chunk, pending, failed, children }: Props<Value>): VNode {
  const { reload } = useModules();
  const loading = useChunk(chunk, reload);
  if (loading.status === "ready") {
    return <>{children(loading.value)}</>;
  }
  return loading.status === "loading" ? pending : failed(loading.retry);
}

export { Deferred };
