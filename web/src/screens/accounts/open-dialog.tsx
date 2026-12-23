// The "Open account" frames: a modal from 768px up, a sheet below.
import type { VNode } from "preact";
import { useMemo } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { DateField } from "../../components/molecules/date-field.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { Select } from "../../components/molecules/select.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { failureMessage } from "../messages.ts";
import { currencies } from "./currencies.ts";
import { useOpenForm } from "./open-form.ts";
import type { Account } from "./requests.ts";

const longestName = 100;
// A bank's name is shorter than an account's.
const longestBankName = 50;

type OpenForm = ReturnType<typeof useOpenForm>;

function Labels({ state }: { state: OpenForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, form } = state;
  return (
    <>
      <Field
        label={t("account.name")}
        value={values.name}
        onChange={(name): void => change("name", name)}
        error={errors.name}
        input={{
          name: "name",
          autocomplete: "off",
          placeholder: t("account.name_placeholder"),
          maxLength: longestName,
          disabled: form.busy,
        }}
      />
      <Field
        label={t("account.institution")}
        value={values.institution}
        onChange={(institution): void => change("institution", institution)}
        error={errors.institution}
        input={{
          name: "institution",
          autocomplete: "off",
          placeholder: t("account.institution_placeholder"),
          maxLength: longestBankName,
          disabled: form.busy,
        }}
      />
    </>
  );
}

function Opening({ state }: { state: OpenForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, changeCurrency, form } = state;
  const { currency, minorUnits, date } = values;
  const options = useMemo(() => currencies().map((code) => ({ value: code, label: code })), []);
  return (
    <>
      <Select
        label={t("account.currency")}
        options={options}
        value={currency}
        onChange={changeCurrency}
        error={errors.currency}
        disabled={form.busy}
      />
      <MoneyInput
        key={minorDigits(currency)}
        label={t("account.opening_balance")}
        currency={currency}
        value={minorUnits === undefined ? undefined : { minorUnits, currency }}
        onChange={(amount): void => change("minorUnits", amount?.minorUnits)}
        error={errors.amount}
        disabled={form.busy}
      />
      <DateField
        label={t("account.opening_date")}
        value={date}
        onChange={(chosen): void => change("date", chosen)}
        error={errors.date}
        disabled={form.busy}
      />
    </>
  );
}

interface Props {
  readonly onClose: () => void;
  readonly onOpened: (account: Account) => void;
  readonly onAlreadyOpen: () => void;
}

function OpenDialog({ onClose, onOpened, onAlreadyOpen }: Props): VNode {
  const { t } = useI18n();
  const state = useOpenForm({ onOpened, onAlreadyOpen });
  const { form, alert } = state;
  return (
    <Dialog title={t("account.open")} onClose={onClose}>
      {alert === undefined ? null : <Alert kind="error" message={failureMessage(alert, t)} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <Labels state={state} />
        <Opening state={state} />
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {t(form.busy ? "account.opening" : "account.open")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { OpenDialog };
