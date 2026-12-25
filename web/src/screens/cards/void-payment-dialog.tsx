// The "Void payment" frames. Voiding appends to the history, so it asks first.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney } from "../../i18n/money.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import { monthName } from "./statement-names.ts";
import { type Payment, type Seen, type Summary, voidPayment } from "./statement-requests.ts";

interface Props {
  readonly seen: Seen;
  readonly payment: Payment;
  // Says where the statement after stands.
  readonly statements: readonly Summary[];
  readonly onClose: () => void;
  readonly onVoided: () => void;
  readonly onStale: () => Promise<void>;
}

function useVoid({ seen, payment, onVoided, onStale }: Props) {
  const api = useApi();
  const { t } = useI18n();
  const [alert, setAlert] = useState<string>();
  const form = useForm(async () => {
    setAlert(undefined);
    const outcome = await voidPayment(api, seen, payment.id);
    if (outcome.ok) {
      onVoided();
      return true;
    }
    setAlert(failureMessage(outcome.failure, t));
    await onStale();
    return false;
  });
  return { alert, form };
}

// How much of the payment a closed statement has passed on to the next one.
function passedOn({ status, amounts }: Seen["statement"], { amount }: Payment): number {
  const over = Math.max(-amounts.outstanding.minorUnits, 0);
  return status === "open" ? 0 : Math.min(amount.minorUnits, over);
}

// Paid once closed, or paid in full ahead of it.
function isPaidUp(summary: Summary | undefined): boolean {
  if (summary === undefined) {
    return false;
  }
  const { paid, outstanding } = summary.amounts;
  return summary.status === "paid" || (paid.minorUnits > 0 && outstanding.minorUnits <= 0);
}

function useQuestion({ seen, payment, statements }: Props): string {
  const { locale, t } = useI18n();
  const { nextMonth } = seen.statement.neighbours;
  const amount = formatMoney(payment.amount, locale);
  const month = monthName(nextMonth, locale);
  if (payment.carried !== null) {
    const carried = formatMoney(payment.carried, locale);
    return t("void_payment.carried_body", { amount, carried, month });
  }
  const minorUnits = passedOn(seen.statement, payment);
  if (minorUnits === 0) {
    return t("void_payment.body", { amount });
  }
  const passed = formatMoney({ ...payment.amount, minorUnits }, locale);
  const paidUp = isPaidUp(statements.find((one) => one.month === nextMonth));
  const key = paidUp ? "void_payment.passed_paid_body" : "void_payment.passed_body";
  return t(key, { amount, passed, month });
}

function Question(props: Props): VNode {
  return <p class="text-body text-text-secondary">{useQuestion(props)}</p>;
}

function VoidPaymentDialog(props: Props): VNode {
  const { t } = useI18n();
  const { alert, form } = useVoid(props);
  return (
    <Dialog title={t("void_payment.title")} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <Question {...props} />
        <DialogActions>
          <Button variant="secondary" onClick={props.onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" variant="danger" loading={form.busy}>
            {t(form.busy ? "entries.voiding" : "entries.void")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { VoidPaymentDialog };
