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
import { type Payment, type Seen, voidPayment } from "./statement-requests.ts";

interface Props {
  readonly seen: Seen;
  readonly payment: Payment;
  // The month a rest was carried to.
  readonly next: string;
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

function Question({ payment, next }: Props): VNode {
  const { locale, t } = useI18n();
  const { carried } = payment;
  const amount = formatMoney(payment.amount, locale);
  const text =
    carried === undefined || carried === null
      ? t("void_payment.body", { amount })
      : t("void_payment.carried_body", {
          amount,
          carried: formatMoney(carried, locale),
          month: next,
        });
  return <p class="text-body text-text-secondary">{text}</p>;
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
