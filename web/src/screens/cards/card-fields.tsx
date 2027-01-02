// The fields of the card dialogs: the card's look on the left, its terms on the right.
import type { VNode } from "preact";
import { useMemo } from "preact/hooks";
import { CardFace } from "../../components/molecules/card-face.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { Tooltip } from "../../components/molecules/tooltip.tsx";
import { CardOptions } from "../../components/organisms/card-options.tsx";
import { IconField } from "../../components/organisms/icon-field.tsx";
import { Select } from "../../components/organisms/select.tsx";
import { useFullLimit } from "../../components/shared/use-full-limit.ts";
import type { FilledCard } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { BankField } from "../accounts/bank-field.tsx";
import { currencyOptions } from "../accounts/currencies.ts";
import { RuleField } from "../refunds/rule-field.tsx";
import type { CardForm } from "./card-form.ts";
import { dayOf } from "./card-values.ts";

const longestName = 100;
const digits = 4;

function faceOf({ values, bank, icon }: CardForm): FilledCard {
  const product = bank?.products.find((found) => found.key === values.product);
  const { currency, limit } = values;
  return {
    known: bank?.known,
    bank: bank?.name,
    product,
    icon: icon ?? bank?.look.icon,
    color: values.color ?? (icon === null ? bank?.look.color : null),
    name: values.name,
    lastFour: values.lastFour.length === digits ? values.lastFour : undefined,
    limit: limit === undefined ? undefined : { minorUnits: limit, currency },
    closingDay: dayOf(values.closingDay),
    dueDay: dayOf(values.dueDay),
  };
}

function LookFields({ state, onCreate }: { state: CardForm; onCreate: (name: string) => void }) {
  const { t } = useI18n();
  const { values, errors, change, changeBank, banks, bank, form } = state;
  const face = faceOf(state);
  const hint = useFullLimit(face.limit);
  return (
    <div class="flex min-w-0 flex-col gap-3 md:gap-4">
      <figure aria-label={t("cards.preview", { name: values.name })}>
        <Tooltip text={hint}>
          <CardFace {...face} />
        </Tooltip>
      </figure>
      <BankField
        banks={banks}
        chosen={values.bankId}
        onChange={changeBank}
        onCreate={onCreate}
        error={errors.bank}
        disabled={form.busy}
      />
      {bank === undefined || bank.products.length === 0 ? null : (
        <CardOptions
          drawn={face}
          products={bank.products}
          value={values.product}
          onChange={(product): void => change("product", product)}
          error={errors.product}
          disabled={form.busy}
        />
      )}
    </div>
  );
}

function IconAndName({ state }: { state: CardForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, bank, form } = state;
  return (
    <div class="flex items-start gap-3">
      <IconField
        kind="card"
        name={bank?.name ?? ""}
        value={values.picked}
        fallback={bank?.look.icon}
        onChange={(picked): void => change("picked", picked)}
        color={values.color}
        fallbackColor={bank?.look.color}
        onColor={(color): void => change("color", color)}
      />
      <div class="min-w-0 flex-1">
        <Field
          label={t("cards.name")}
          value={values.name}
          onChange={(name): void => change("name", name)}
          error={errors.name}
          input={{
            name: "name",
            autocomplete: "off",
            placeholder: t("cards.name_placeholder"),
            maxLength: longestName,
            disabled: form.busy,
          }}
        />
      </div>
    </div>
  );
}

function Limit({ state }: { state: CardForm }): VNode {
  const { locale, t } = useI18n();
  const { values, errors, change, changeCurrency, editing, form } = state;
  const { currency, limit } = values;
  const options = useMemo(() => currencyOptions(currency, locale), [currency, locale]);
  return (
    <div class="grid grid-cols-2 items-start gap-3">
      <Select
        label={t("account.currency")}
        options={options}
        value={currency}
        onChange={changeCurrency}
        error={errors.currency}
        // A card keeps the currency of its statements.
        disabled={form.busy || editing}
      />
      <MoneyInput
        key={minorDigits(currency)}
        label={t("cards.limit")}
        currency={currency}
        value={limit === undefined ? undefined : { minorUnits: limit, currency }}
        onChange={(amount): void => change("limit", amount?.minorUnits)}
        error={errors.limit}
        disabled={form.busy}
      />
    </div>
  );
}

function Day({ state, field }: { state: CardForm; field: "closingDay" | "dueDay" }): VNode {
  const { t } = useI18n();
  const closing = field === "closingDay";
  return (
    <Field
      label={t(closing ? "cards.closing_day" : "cards.due_day")}
      value={state.values[field]}
      onChange={(text): void => state.change(field, text)}
      error={closing ? state.errors.closing : state.errors.due}
      input={{
        name: field,
        autocomplete: "off",
        inputMode: "numeric",
        maxLength: 2,
        disabled: state.form.busy,
      }}
    />
  );
}

function TermFields({ state }: { state: CardForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, editing, form } = state;
  return (
    <>
      <IconAndName state={state} />
      <Limit state={state} />
      <div class="grid grid-cols-2 items-start gap-3">
        <Day state={state} field="closingDay" />
        <Day state={state} field="dueDay" />
      </div>
      {editing ? <p class="text-label text-text-secondary">{t("cards.days_note")}</p> : null}
      <Field
        label={t("cards.last_four")}
        value={values.lastFour}
        onChange={(text): void => change("lastFour", text)}
        error={errors.digits}
        input={{
          name: "lastFour",
          autocomplete: "off",
          inputMode: "numeric",
          maxLength: digits,
          disabled: form.busy,
        }}
      />
      <p class="text-label text-text-secondary">{t("cards.privacy")}</p>
      <RuleField
        label={t("refunds.card_rule")}
        value={values.rule}
        onChange={(rule): void => change("rule", rule)}
        disabled={form.busy}
      />
    </>
  );
}

export { LookFields, TermFields };
