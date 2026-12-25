// The statements of the chosen card and the one shown, with the names on its lines.
import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { type Account, listAccounts } from "../accounts/requests.ts";
import { type Listed, listNamed } from "../entry/requests.ts";
import { readPurchase } from "../refunds/requests.ts";
import { firstShown } from "./statement-names.ts";
import {
  listStatements,
  readStatement,
  type Statement,
  type Summary,
} from "./statement-requests.ts";

interface Found {
  readonly statements: readonly Summary[];
  readonly statement: Statement;
  readonly places: readonly Listed[];
  readonly accounts: readonly Account[];
  // The place of each refunded purchase, by expense.
  readonly refundedAt: ReadonlyMap<string, string>;
}

interface Asked {
  readonly cardId: string;
  // None asks for the first one to show.
  readonly closing: string | undefined;
}

type Shown = { readonly status: "loading" | "failed" } | ({ readonly status: "ready" } & Found);

// A refund names its purchase, which may be on another statement: that one is read for its place.
async function placesRefunded(
  api: Api,
  { purchases, refunds }: Statement,
): Promise<ReadonlyMap<string, string> | undefined> {
  const found = new Map(purchases.map((purchase) => [purchase.id, purchase.placeId]));
  const elsewhere = new Set(refunds.map((line) => line.expenseId).filter((id) => !found.has(id)));
  const read = await Promise.all([...elsewhere].map((id) => readPurchase(api, id)));
  for (const outcome of read) {
    if (!outcome.ok) {
      return;
    }
    found.set(outcome.data.id, outcome.data.placeId);
  }
  return found;
}

async function find(api: Api, { cardId, closing }: Asked): Promise<Found | undefined> {
  const [statements, places, accounts] = await Promise.all([
    listStatements(api, cardId),
    listNamed(api, "places"),
    listAccounts(api),
  ]);
  if (!(statements.ok && places.ok && accounts.ok)) {
    return;
  }
  const listed = statements.data.find((one) => one.period.closingDate === closing)?.period
    .closingDate;
  const wanted = listed ?? firstShown(statements.data);
  if (wanted === undefined) {
    return;
  }
  const read = await readStatement(api, cardId, wanted);
  const refundedAt = read.ok ? await placesRefunded(api, read.data) : undefined;
  return read.ok && refundedAt !== undefined
    ? {
        statements: statements.data,
        statement: read.data,
        places: places.data,
        accounts: accounts.data,
        refundedAt,
      }
    : undefined;
}

interface Held {
  readonly cardId: string;
  readonly shown: Shown;
}

function useStatements({ cardId, closing }: Asked, revision: number) {
  const api = useApi();
  const [held, setHeld] = useState<Held>();
  // Only the answer to the latest question counts.
  const asked = useRef(0);
  const read = useCallback(async (): Promise<void> => {
    asked.current += 1;
    const mine = asked.current;
    const found = await find(api, { cardId, closing });
    if (mine !== asked.current) {
      return;
    }
    setHeld((before) => {
      if (found !== undefined) {
        return { cardId, shown: { status: "ready", ...found } };
      }
      // A server that cannot answer a refresh leaves what is shown.
      const kept = before?.cardId === cardId && before.shown.status === "ready";
      return kept ? before : { cardId, shown: { status: "failed" } };
    });
  }, [api, cardId, closing]);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: a new revision reads again
  useEffect(() => {
    read();
  }, [read, revision]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: a new revision reads again
  const retry = (): void => {
    setHeld(undefined);
    read();
  };
  const shown: Shown = held?.cardId === cardId ? held.shown : { status: "loading" };
  return { shown, refresh: read, retry };
}

export { type Found, useStatements };
