// The "Void refund" frames. Voiding appends to the history, so it asks first.
import type { VNode } from "preact";
import { useRef, useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney } from "../../i18n/money.ts";
import { useForm } from "../use-form.ts";
import { moved, refundFailure } from "./failure.ts";
import { type Refund, readRefund, voidRefund } from "./requests.ts";

interface Props {
  // As read when the dialog was asked for.
  readonly refund: Refund;
  readonly onClose: () => void;
  readonly onVoided: () => void;
  readonly onStale: () => void;
}

function useVoid({ refund, onVoided, onStale }: Props) {
  const api = useApi();
  const { t } = useI18n();
  const [alert, setAlert] = useState<string>();
  // A refused void is retried from what was read last.
  const seen = useRef(refund);
  const form = useForm(async () => {
    setAlert(undefined);
    const outcome = await voidRefund(api, seen.current);
    if (outcome.ok) {
      onVoided();
      return true;
    }
    if (moved(outcome.failure)) {
      const latest = await readRefund(api, refund.id);
      seen.current = latest.ok ? latest.data : seen.current;
      setAlert(t("refunds.changed"));
    } else {
      setAlert(refundFailure(outcome.failure, t));
    }
    onStale();
    return false;
  });
  return { alert, form };
}

function VoidRefundDialog(props: Props): VNode {
  const { locale, t } = useI18n();
  const { alert, form } = useVoid(props);
  const amount = formatMoney(props.refund.value, locale);
  return (
    <Dialog title={t("refunds.void_title")} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <p class="text-body text-text-secondary">{t("refunds.void_body", { amount })}</p>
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

export { VoidRefundDialog };
