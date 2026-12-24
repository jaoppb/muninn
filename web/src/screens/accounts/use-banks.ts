// The banks the open account dialog picks from.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { type Bank, listBanks } from "./requests.ts";

interface Held {
  readonly banks: readonly Bank[];
  readonly loading: boolean;
  readonly failure: Failure | undefined;
}

function useBanks() {
  const api = useApi();
  const [held, setHeld] = useState<Held>({ banks: [], loading: true, failure: undefined });
  // Behind what is shown, which stays when the server cannot answer.
  const load = useCallback(async (): Promise<readonly Bank[]> => {
    setHeld((before) => ({ ...before, loading: true }));
    const found = await listBanks(api);
    setHeld((before) =>
      found.ok
        ? { banks: found.data, loading: false, failure: undefined }
        : { banks: before.banks, loading: false, failure: found.failure },
    );
    return found.ok ? found.data : [];
  }, [api]);
  useEffect(() => {
    load();
  }, [load]);
  const add = (bank: Bank): void =>
    setHeld((before) => ({
      ...before,
      banks: [...before.banks.filter((other) => other.id !== bank.id), bank],
    }));
  return { ...held, load, add };
}

export { useBanks };
