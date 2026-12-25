// The "Pay statement" and "Pay early" frames.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { DateField } from "../../components/molecules/date-field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { IconSelect } from "../../components/organisms/icon-select.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { type Settings, usePayForm } from "./pay-form.ts";

interface Props extends Settings {
  // The month of the statement, and of the one a rest is carried to.
  readonly month: string;
  readonly next: string;
  readonly onClose: () => void;
}

type PayForm = ReturnType<typeof usePayForm>;

// An early payment says how far back it may be dated.
function PaidOn({ state, props }: { state: PayForm; props: Props }): VNode {
  const { locale, t } = useI18n();
  const { values, errors, change, early, form } = state;
  const day = formatDayMonth(props.seen.statement.period.firstDay, locale);
  return (
    <DateField
      label={t("payment.date")}
      value={values.date}
      onChange={(date): void => change({ date })}
      error={errors.date}
      help={early ? t("payment.early_range", { day }) : undefined}
      disabled={form.busy}
    />
  );
}

function Fields({ state, props }: { state: PayForm; props: Props }): VNode {
  const { t } = useI18n();
  const { values, errors, change, part, form } = state;
  const { currency } = props.seen.statement.amounts.total;
  const money = (minorUnits: number | undefined) =>
    minorUnits === undefined ? undefined : { minorUnits, currency };
  return (
    <>
      <IconSelect
        label={t("entry.account")}
        options={props.accounts.map((account) => ({
          value: account.id,
          label: account.name,
          icon: (
            <ItemIcon
              kind="account"
              icon={shownIcon(account)}
              color={shownColor(account)}
              size="cell"
            />
          ),
        }))}
        value={values.accountId ?? ""}
        onChange={(accountId): void => change({ accountId })}
        error={errors.account}
        disabled={form.busy}
      />
      <MoneyInput
        label={t("payment.amount")}
        currency={currency}
        value={money(values.amount)}
        onChange={(amount): void => change({ amount: amount?.minorUnits })}
        error={errors.amount}
        disabled={form.busy}
      />
      {part ? (
        <MoneyInput
          label={t("payment.carry", { month: props.next })}
          currency={currency}
          value={money(values.carry)}
          onChange={(carry): void => change({ carry: carry?.minorUnits })}
          onText={(carryText): void => change({ carryText })}
          error={errors.carry}
          disabled={form.busy}
        />
      ) : null}
      <PaidOn state={state} props={props} />
    </>
  );
}

function PayDialog(props: Props): VNode {
  const { locale, t } = useI18n();
  const state = usePayForm(props);
  const { alert, form, early } = state;
  const date = formatDayMonth(props.seen.statement.period.closingDate, locale);
  const title = early ? "payment.early_title" : "payment.title";
  return (
    <Dialog title={t(title, { month: props.month })} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <Fields state={state} props={props} />
        <p class="text-body text-text-secondary">
          {early ? t("payment.early_note", { date }) : t("payment.note")}
        </p>
        <DialogActions>
          <Button variant="secondary" onClick={props.onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {t(form.busy ? "payment.paying" : "payment.pay")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { PayDialog };
