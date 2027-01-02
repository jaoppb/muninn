// The cards stacked with the chosen one in front, and the archived ones below.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { CardFace, CardThumbnail } from "../../components/molecules/card-face.tsx";
import { Tooltip } from "../../components/molecules/tooltip.tsx";
import { focusRing, card as frame } from "../../components/shared/classes.ts";
import { useFullLimit } from "../../components/shared/use-full-limit.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import type { Bank } from "../accounts/requests.ts";
import { faceOf } from "./drawn.ts";
import type { Card } from "./requests.ts";

interface Props {
  cards: readonly Card[];
  banks: readonly Bank[];
  chosen: string;
  onChoose: (card: Card) => void;
}

// Only the chosen card shows its limit, so only it says the whole amount.
function Choice({ card, banks, chosen, onChoose }: Omit<Props, "cards"> & { card: Card }) {
  const hint = useFullLimit(card.limit);
  const pressed = card.id === chosen;
  return (
    <Tooltip text={pressed ? hint : undefined}>
      <button
        type="button"
        aria-pressed={pressed}
        class={`block w-full cursor-pointer rounded-lg ${focusRing}`}
        onClick={(): void => onChoose(card)}
      >
        <CardFace {...faceOf(card, banks)} />
      </button>
    </Tooltip>
  );
}

// Of a card behind, only the top shows. The chosen one is drawn last and over them without
// moving in the document, so the focus stays on it.
function Stack({ cards, banks, chosen, onChoose }: Props): VNode {
  const { t } = useI18n();
  return (
    <ul aria-label={t("cards.list")} class="flex flex-col">
      {cards.map((card) => (
        <li key={card.id} class={card.id === chosen ? "relative z-10 order-last" : "-mb-37.5"}>
          <Choice card={card} banks={banks} chosen={chosen} onChoose={onChoose} />
        </li>
      ))}
    </ul>
  );
}

function Actions({ onEdit, onArchive }: { onEdit: () => void; onArchive: () => void }): VNode {
  const { t } = useI18n();
  return (
    <div class="grid grid-cols-2 gap-2">
      <Button variant="ghost" onClick={onEdit}>
        {t("cards.edit")}
      </Button>
      <Button variant="ghost" onClick={onArchive}>
        {t("cards.archive")}
      </Button>
    </div>
  );
}

// An archived card takes no change, but its statements are still read and paid.
function Archived({ cards, banks, chosen, onChoose }: Props): VNode {
  const { locale, t } = useI18n();
  return (
    <section class="flex flex-col gap-3">
      <h2 class="text-title text-text-primary">{t("cards.archived_heading")}</h2>
      <ul class={`${frame} flex flex-col gap-1 bg-bg-surface`}>
        {cards.map((card) => (
          <li key={card.id}>
            <button
              type="button"
              aria-pressed={card.id === chosen}
              class={`flex w-full cursor-pointer items-center gap-3 rounded-md text-left aria-pressed:bg-bg-subtle ${focusRing}`}
              onClick={(): void => onChoose(card)}
            >
              <CardThumbnail {...faceOf(card, banks)} />
              <span class="flex min-w-0 flex-col">
                <span class="truncate text-body text-text-primary">{card.name}</span>
                <span class="text-label text-text-secondary">
                  {t("cards.archived_on", {
                    date: formatDayMonth((card.archivedAt ?? "").slice(0, 10), locale),
                  })}
                </span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

export { Actions, Archived, Stack };
