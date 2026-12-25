// The fields of the refund dialog, in the order of the frames.
import type { VNode } from "preact";
import { DateField } from "../../components/molecules/date-field.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney } from "../../i18n/money.ts";
import { leftOf, type RefundForm } from "./refund-form.ts";
import { RuleField } from "./rule-field.tsx";
import type { Refunded } from "./use-refunded.ts";

const longestNote = 500;

interface Props {
  state: RefundForm;
  found: Refunded;
}

function Amount({ state, found }: Props): VNode {
  const { locale, t } = useI18n();
  const { values, errors, change, form } = state;
  const { currency } = found.purchase.value;
  const { minorUnits } = values;
  return (
    <div class="flex flex-col gap-2">
      <MoneyInput
        label={t("entry.amount")}
        currency={currency}
        value={minorUnits === undefined ? undefined : { minorUnits, currency }}
        onChange={(amount): void => change({ minorUnits: amount?.minorUnits })}
        error={errors.amount}
        disabled={form.busy}
        initialFocus={true}
      />
      <p class="text-label text-text-secondary">
        {t("refunds.left", { amount: formatMoney(leftOf(found), locale) })}
      </p>
    </div>
  );
}

// Only a purchase in installments has something for the rule to do.
function Rules({ state, found }: Props): VNode | null {
  const { t } = useI18n();
  const paid = found.purchase.paidFrom;
  if (paid.type !== "credit_card" || paid.installments.count === 1) {
    return null;
  }
  return (
    <>
      <RuleField
        label={t("refunds.rule")}
        value={state.values.rule}
        onChange={(rule): void => state.change({ rule })}
        disabled={state.form.busy}
      />
      <p class="text-label text-text-secondary">{t("refunds.closed_note")}</p>
    </>
  );
}

function RefundFields({ state, found }: Props): VNode {
  const { t } = useI18n();
  const { values, errors, change, form } = state;
  return (
    <>
      <Amount state={state} found={found} />
      <DateField
        label={t("entry.date")}
        value={values.date}
        onChange={(date): void => change({ date })}
        error={errors.date}
        disabled={form.busy}
      />
      <Rules state={state} found={found} />
      <Field
        label={t("entry.note")}
        value={values.note}
        onChange={(note): void => change({ note })}
        error={errors.note}
        input={{
          name: "note",
          autocomplete: "off",
          placeholder: t("entry.note_placeholder"),
          maxLength: longestNote,
          disabled: form.busy,
        }}
      />
    </>
  );
}

export { RefundFields };
