// In how many installments a purchase on a card is, and what that does.
import type { VNode } from "preact";
import { Select } from "../../components/molecules/select.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import type { Card } from "../cards/requests.ts";
import { monthName, statementMonth } from "../cards/statement-names.ts";
import { statementDates } from "./statement-days.ts";
import type { EntryForm } from "./use-entry-form.ts";
import { billed, fixed } from "./waiting.ts";

const most = 24;
const counts = Array.from({ length: most }, (_, index) => index + 1);

// What the limit has left once the purchase, or its new amount, is on the card.
function leftOf({ amending }: EntryForm, card: Card, value: number): Money {
  const paid = amending?.kind === "expense" ? amending.paidFrom : undefined;
  const counted =
    paid?.type === "credit_card" && paid.cardId === card.id ? (amending?.value.minorUnits ?? 0) : 0;
  const { minorUnits, currency } = card.availableLimit;
  return { minorUnits: minorUnits + counted - value, currency };
}

// The first installment takes what does not divide, as on the server.
function Split({ state, card, value }: { state: EntryForm; card: Card; value: number }) {
  const { locale, t } = useI18n();
  const { date, installments } = state.draft.draft;
  const { currency } = card.limit;
  const money = (minorUnits: number): string => formatMoney({ minorUnits, currency }, locale);
  const on = statementDates(date ?? "", card, installments);
  const month = ({ closing = "" } = {}): string => monthName(statementMonth(closing, card), locale);
  if (installments === 1) {
    const [first] = on;
    const due = formatDayMonth(first?.due ?? "", locale);
    return <p>{t("entry.goes_into", { month: month(first), date: due })}</p>;
  }
  const share = Math.floor(value / installments);
  const first = money(share + (value % installments));
  return (
    <>
      <p class="text-text-primary">
        {t("entry.first_of", { first, count: installments - 1, share: money(share) })}
      </p>
      <p>{t("entry.one_each", { from: month(on[0]), to: month(on.at(-1)) })}</p>
      <p>
        {t("entry.uses_limit", {
          amount: money(value),
          left: formatMoney(leftOf(state, card, value), locale),
        })}
      </p>
    </>
  );
}

function Installments({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, card } = state;
  const { installments, date, minorUnits = 0 } = draft.draft;
  const options = counts.map((count) => ({
    value: String(count),
    label: count === 1 ? t("entry.one_payment") : t("entry.installment_count", { count }),
  }));
  // Nothing changes once a statement of it has closed: there is nothing to preview.
  const open = card !== undefined && date !== undefined && !billed(state);
  const previewed = open && minorUnits >= installments;
  return (
    <>
      <Select
        label={t("entry.installments")}
        options={options}
        value={String(installments)}
        onChange={(value): void => draft.change(() => ({ installments: Number(value) }))}
        disabled={fixed(state)}
      />
      {previewed ? (
        <div aria-live="polite" class="flex flex-col gap-1 text-body text-text-secondary">
          <Split state={state} card={card} value={minorUnits} />
        </div>
      ) : null}
    </>
  );
}

export { Installments };
