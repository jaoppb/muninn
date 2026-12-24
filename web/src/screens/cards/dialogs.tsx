// The dialog of the Cards page that is open, if any.
import type { VNode } from "preact";
import type { Bank } from "../accounts/requests.ts";
import { ArchiveCardDialog } from "./archive-dialog.tsx";
import { CardDialog } from "./card-dialog.tsx";
import type { Card } from "./requests.ts";
import type { useCards } from "./use-cards.ts";
import type { Open, useOverlay } from "./use-overlay.ts";

interface Props {
  cards: ReturnType<typeof useCards>;
  overlay: ReturnType<typeof useOverlay>;
  banks: readonly Bank[];
  onAdded: (card: Card) => void;
}

function Adding({ cards, overlay, onAdded, dialog }: Props & { dialog: Open }): VNode {
  const added = (): void => {
    overlay.finish(dialog, "cards.added_toast");
  };
  return (
    <CardDialog
      onClose={overlay.close}
      onSaved={(card): void => {
        cards.put(card);
        onAdded(card);
        added();
      }}
      onStale={(): void => {
        cards.refresh();
        added();
      }}
    />
  );
}

function Changing(props: Props & { dialog: Open; card: Card }): VNode {
  const { cards, overlay, banks, dialog, card } = props;
  const common = { card, onClose: overlay.close, onStale: cards.refresh };
  if (dialog.kind === "archive") {
    return (
      <ArchiveCardDialog
        card={card}
        onClose={overlay.close}
        onOutdated={cards.refresh}
        onChanged={(changed): void => {
          cards.put(changed);
          overlay.finish(dialog, "cards.archived_toast");
        }}
      />
    );
  }
  return (
    <CardDialog
      {...common}
      banks={banks}
      onProgress={cards.put}
      onSaved={(changed): void => {
        cards.put(changed);
        // The statements still open move with the days.
        cards.refresh();
        overlay.finish(dialog, "cards.edited_saved");
      }}
    />
  );
}

function Dialogs(props: Props): VNode | null {
  const { cards, overlay } = props;
  const { dialog } = overlay;
  if (dialog === undefined) {
    return null;
  }
  if (dialog.kind === "add") {
    return <Adding {...props} dialog={dialog} />;
  }
  const { listing } = cards;
  const card =
    listing.status === "ready"
      ? listing.cards.find((found) => found.id === dialog.cardId)
      : undefined;
  return card === undefined ? null : <Changing {...props} dialog={dialog} card={card} />;
}

export { Dialogs };
