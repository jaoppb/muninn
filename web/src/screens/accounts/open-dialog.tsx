// The "Open account" frames: a modal from 768px up, a sheet below.
import type { VNode } from "preact";
import { useMemo, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { DateField } from "../../components/molecules/date-field.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { Select } from "../../components/molecules/select.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { IconField } from "../../components/organisms/icon-field.tsx";
import { useI18n } from "../../i18n/context.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { failureMessage } from "../messages.ts";
import { BankField } from "./bank-field.tsx";
import { currencies } from "./currencies.ts";
import { NewBankDialog } from "./new-bank-dialog.tsx";
import { useOpenForm } from "./open-form.ts";
import type { Account, Bank } from "./requests.ts";

const longestName = 100;

type OpenForm = ReturnType<typeof useOpenForm>;

function IconAndName({ state }: { state: OpenForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, bank, form } = state;
  return (
    <div class="flex items-start gap-3">
      <IconField
        kind="account"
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
      </div>
    </div>
  );
}

function Labels({ state, onCreate }: { state: OpenForm; onCreate: (name: string) => void }): VNode {
  const { values, errors, change, banks, form } = state;
  return (
    <>
      <IconAndName state={state} />
      <BankField
        banks={banks}
        chosen={values.bankId}
        onChange={(bankId): void => change("bankId", bankId)}
        onCreate={onCreate}
        error={errors.bank}
        disabled={form.busy}
      />
    </>
  );
}

function Opening({ state }: { state: OpenForm }): VNode {
  const { t } = useI18n();
  const { values, errors, change, changeCurrency, form } = state;
  const { currency, minorUnits, date } = values;
  const options = useMemo(
    () => currencies(currency).map((code) => ({ value: code, label: code })),
    [currency],
  );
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
  const { form, alert, banks, change } = state;
  // The name of the bank being created, over the account's dialog.
  const [creating, setCreating] = useState<string>();
  const created = (bank: Bank): void => {
    banks.add(bank);
    change("bankId", bank.id);
    setCreating(undefined);
  };
  return (
    <>
      <Dialog title={t("account.open")} onClose={onClose}>
        {alert === undefined ? null : <Alert kind="error" message={failureMessage(alert, t)} />}
        <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
          <Labels state={state} onCreate={setCreating} />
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
      {creating === undefined ? null : (
        <NewBankDialog name={creating} onClose={() => setCreating(undefined)} onCreated={created} />
      )}
    </>
  );
}

export { OpenDialog };
