// The cards on screen, with the banks that draw them.
import { useCallback, useEffect, useState } from "preact/hooks";
import type { Api } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import type { Bank } from "../accounts/requests.ts";
import { type Card, listCards, listEveryBank } from "./requests.ts";

interface Held {
  readonly cards: readonly Card[];
  readonly banks: readonly Bank[];
}

type Listing = { readonly status: "loading" | "failed" } | ({ readonly status: "ready" } & Held);

async function find(api: Api): Promise<Held | undefined> {
  const [cards, banks] = await Promise.all([listCards(api), listEveryBank(api)]);
  return cards.ok && banks.ok ? { cards: cards.data, banks: banks.data } : undefined;
}

function useCards() {
  const api = useApi();
  const [listing, setListing] = useState<Listing>({ status: "loading" });
  // Behind what is shown, which stays when the server cannot answer.
  const refresh = useCallback(async (): Promise<void> => {
    const found = await find(api);
    setListing((before) => {
      if (found !== undefined) {
        return { status: "ready", ...found };
      }
      return before.status === "ready" ? before : { status: "failed" };
    });
  }, [api]);
  const load = useCallback(async (): Promise<void> => {
    setListing({ status: "loading" });
    await refresh();
  }, [refresh]);
  useEffect(() => {
    load();
  }, [load]);
  // A new one is the newest.
  const put = (card: Card): void =>
    setListing((before) => {
      if (before.status !== "ready") {
        return before;
      }
      const known = before.cards.some((other) => other.id === card.id);
      const cards = known
        ? before.cards.map((other) => (other.id === card.id ? card : other))
        : [card, ...before.cards];
      return { ...before, cards };
    });
  return { listing, load, refresh, put };
}

export { useCards };
