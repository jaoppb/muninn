// The sign-in and sign-up screens, fetched on first use: the raven until they arrive.
import type { VNode } from "preact";
import type { Chunk } from "../modules/chunk.ts";
import { LoadFailed, Loading } from "./boot.tsx";
import { Deferred } from "./deferred.tsx";
import { useModules } from "./modules.ts";

function DeferredAccess({ signUp }: { signUp: boolean }): VNode {
  const { chunks } = useModules();
  const chunk: Chunk<() => VNode> = signUp ? chunks.signUp : chunks.signIn;
  return (
    <Deferred
      key={signUp ? "sign-up" : "sign-in"}
      chunk={chunk}
      pending={<Loading />}
      failed={(retry): VNode => <LoadFailed onRetry={retry} />}
    >
      {(Screen): VNode => <Screen />}
    </Deferred>
  );
}

export { DeferredAccess };
