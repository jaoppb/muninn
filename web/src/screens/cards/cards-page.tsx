// The Cards page: the cards, the statements of the chosen one and the card dialogs.
import type { VNode } from "preact";
import { useLocation } from "preact-iso";
import { Button } from "../../components/atoms/button.tsx";
import { useI18n } from "../../i18n/context.ts";
import { sectionPaths } from "../../session/destination.ts";
import { useFollowed, useKeptFocus } from "../use-page.ts";
import { Actions, Archived, Stack } from "./card-list.tsx";
import { Dialogs } from "./dialogs.tsx";
import { columns } from "./layout.ts";
import type { Card } from "./requests.ts";
import { Empty, Failed, Skeletons } from "./states.tsx";
import { useCards } from "./use-cards.ts";
import { type Open, useOverlay } from "./use-overlay.ts";

interface SetProps {
  cards: readonly Card[];
  banks: Parameters<typeof Stack>[0]["banks"];
  onOpen: (dialog: Open) => void;
}

// The chosen card is in the address: the one asked for, else the newest open one.
function useChosen(cards: readonly Card[]) {
  const { query, route } = useLocation();
  const open = cards.filter((card) => card.archivedAt === null);
  const chosen = cards.find((card) => card.id === query.card) ?? open[0] ?? cards[0];
  const choose = (card: Card): void => route(`${sectionPaths.cards}?card=${card.id}`, true);
  return { open, chosen, choose };
}

function CardSet({ cards, banks, onOpen }: SetProps): VNode {
  const { t } = useI18n();
  const { open, chosen, choose } = useChosen(cards);
  const archived = cards.filter((card) => card.archivedAt !== null);
  const shown = chosen?.archivedAt === null ? open : [...open, chosen as Card];
  const stack = { banks, chosen: chosen?.id ?? "", onChoose: choose };
  return (
    <>
      <div class="flex flex-col md:absolute md:top-8 md:right-8">
        <Button variant="secondary" onClick={(): void => onOpen({ kind: "add" })}>
          {t("cards.add")}
        </Button>
      </div>
      <div class={columns}>
        <div class="flex min-w-0 flex-col gap-3">
          <Stack cards={shown} {...stack} />
          {chosen === undefined || chosen.archivedAt !== null ? null : (
            <Actions
              onEdit={(): void => onOpen({ kind: "edit", cardId: chosen.id })}
              onArchive={(): void => onOpen({ kind: "archive", cardId: chosen.id })}
            />
          )}
        </div>
        {archived.length === 0 ? null : (
          <div class="min-w-0 lg:col-start-1">
            <Archived cards={archived} {...stack} />
          </div>
        )}
      </div>
    </>
  );
}

function CardsPage({ revision }: { revision: number }): VNode {
  const { t } = useI18n();
  const { route } = useLocation();
  const cards = useCards();
  const overlay = useOverlay();
  const heading = useKeptFocus(overlay.done);
  useFollowed(revision, cards.refresh);
  const { listing } = cards;
  const banks = listing.status === "ready" ? listing.banks : [];
  const body = (): VNode => {
    if (listing.status !== "ready") {
      return listing.status === "loading" ? <Skeletons /> : <Failed onRetry={cards.load} />;
    }
    return listing.cards.length === 0 ? (
      <Empty onAdd={(): void => overlay.setDialog({ kind: "add" })} />
    ) : (
      <CardSet cards={listing.cards} banks={banks} onOpen={overlay.setDialog} />
    );
  };
  return (
    <div class="relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8">
      <h1
        ref={heading}
        tabIndex={-1}
        class="sr-only text-text-primary outline-none md:not-sr-only md:flex md:min-h-10 md:items-center md:text-title"
      >
        {t("nav.cards")}
      </h1>
      {body()}
      <Dialogs
        cards={cards}
        overlay={overlay}
        banks={banks}
        onAdded={(card): void => route(`${sectionPaths.cards}?card=${card.id}`, true)}
      />
    </div>
  );
}

export { CardsPage };
