// In how many installments a purchase on a card is, and what that does.
import type { VNode } from "preact";
import { StepperField } from "../../components/molecules/stepper-field.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import type { Card } from "../cards/requests.ts";
import { monthName } from "../cards/statement-names.ts";
import { installmentRange, mistyped } from "./installments.ts";
import { statementDates } from "./statement-days.ts";
import type { EntryForm } from "./use-entry-form.ts";
import { billed, fixed } from "./waiting.ts";

// What the limit has left once the purchase, or its new amount, is on the card.
function leftOf({ amending }: EntryForm, card: Card, value: number): Money {
  const paid = amending?.type === "expense" ? amending.paidFrom : undefined;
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
  const on = statementDates(date ?? "", card.cycle, installments);
  const named = ({ month = "" } = {}): string => monthName(month, locale);
  if (installments === 1) {
    const [first] = on;
    const due = formatDayMonth(first?.due ?? "", locale);
    return <p>{t("entry.goes_into", { month: named(first), date: due })}</p>;
  }
  const share = Math.floor(value / installments);
  const first = money(share + (value % installments));
  return (
    <>
      <p class="text-text-primary">
        {t("entry.first_of", { first, count: installments - 1, share: money(share) })}
      </p>
      <p>{t("entry.one_each", { from: named(on[0]), to: named(on.at(-1)) })}</p>
      <p>
        {t("entry.uses_limit", {
          amount: money(value),
          left: formatMoney(leftOf(state, card, value), locale),
        })}
      </p>
    </>
  );
}

// A wrong number is explained once the field is left or saved, and no longer once it is right.
function Count({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems } = state;
  const { installments, installmentsText } = draft.draft;
  return (
    <StepperField
      label={t("entry.installments")}
      last={installments}
      typed={installmentsText}
      range={installmentRange}
      unit="×"
      names={{ less: t("entry.fewer_installments"), more: t("entry.more_installments") }}
      onChange={(last, typed): void => {
        draft.change(() => ({ installments: last, installmentsText: typed }));
        if (!mistyped(typed)) {
          problems.mark("installments", undefined);
        }
      }}
      onLeave={(): void => {
        if (mistyped(draft.latest.current.installmentsText)) {
          problems.mark("installments", t("entry.installments_range"));
        }
      }}
      error={problems.errors.installments}
      disabled={fixed(state)}
    />
  );
}

function Installments({ state }: { state: EntryForm }): VNode {
  const { draft, card } = state;
  const { installments, installmentsText, date, minorUnits = 0 } = draft.draft;
  // Nothing changes once a statement of it has closed: there is nothing to preview.
  const open = card !== undefined && date !== undefined && !billed(state);
  const previewed = open && !mistyped(installmentsText) && minorUnits >= installments;
  return (
    <>
      <Count state={state} />
      {previewed ? (
        <div aria-live="polite" class="flex flex-col gap-1 text-body text-text-secondary">
          <Split state={state} card={card} value={minorUnits} />
        </div>
      ) : null}
    </>
  );
}

export { Installments };
