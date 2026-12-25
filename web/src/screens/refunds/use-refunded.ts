// What a refund dialog needs read before it can ask anything.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import type { Card } from "../cards/requests.ts";
import type { Rule } from "./requests.ts";
import { type Purchase, type Refund, readPurchase, readRefund } from "./requests.ts";

// Which purchase, and which of its refunds when one is amended.
interface Target {
  readonly expenseId: string;
  readonly refundId?: string | undefined;
}

interface Refunded {
  readonly purchase: Purchase;
  readonly refund: Refund | undefined;
  // The card's rule, which a new refund starts from.
  readonly rule: Rule;
}

type Loaded = { readonly status: "loading" | "failed" } | ({ readonly status: "ready" } & Refunded);

async function readCard(api: Api, id: string): Promise<Card | undefined> {
  const found = await api.send((http) => http.GET("/cards/{id}", { params: { path: { id } } }));
  return found.ok ? found.data : undefined;
}

async function find(api: Api, { expenseId, refundId }: Target): Promise<Loaded> {
  const failed = { status: "failed" } as const;
  const [purchase, refund] = await Promise.all([
    readPurchase(api, expenseId),
    refundId === undefined ? undefined : readRefund(api, refundId),
  ]);
  if (!purchase.ok || refund?.ok === false || purchase.data.paidFrom.type !== "credit_card") {
    return failed;
  }
  const card = await readCard(api, purchase.data.paidFrom.cardId);
  if (card === undefined) {
    return failed;
  }
  const rule = card.installmentRefund;
  return { status: "ready", purchase: purchase.data, refund: refund?.data, rule };
}

function useRefunded({ expenseId, refundId }: Target) {
  const api = useApi();
  const [loaded, setLoaded] = useState<Loaded>({ status: "loading" });
  const load = useCallback(async (): Promise<void> => {
    setLoaded({ status: "loading" });
    setLoaded(await find(api, { expenseId, refundId }));
  }, [api, expenseId, refundId]);
  useEffect(() => {
    load();
  }, [load]);
  return { loaded, load };
}

export { type Refunded, type Target, useRefunded };
