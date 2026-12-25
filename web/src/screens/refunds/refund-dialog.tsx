// The "Refund purchase" and "Amend refund" frames.
import type { RefObject, VNode } from "preact";
import { useEffect } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { LoadingRegion, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { RefundFields } from "./refund-fields.tsx";
import { useRefundForm } from "./refund-form.ts";
import { type Refunded, type Target, useRefunded } from "./use-refunded.ts";

const rows = ["1", "2", "3", "4"];

interface Props extends Target {
  // The place of the purchase, as the row names it.
  readonly name: string;
  readonly onClose: () => void;
  readonly onSaved: () => void;
}

function Summary({ found, name }: { found: Refunded; name: string }): VNode {
  const { locale, t } = useI18n();
  const { value, date, paidFrom } = found.purchase;
  const count = paidFrom.type === "credit_card" ? paidFrom.installments.count : 1;
  const bought = {
    name,
    amount: formatMoney(value, locale),
    date: formatDayMonth(date, locale),
  };
  return (
    <p class="text-body text-text-secondary">
      {count > 1
        ? t("refunds.summary_installments", { ...bought, count })
        : t("refunds.summary", bought)}
    </p>
  );
}

// The dialog is open before its fields are: the focus goes to the amount once they arrive.
function useArrived(form: RefObject<HTMLFormElement | null>): void {
  useEffect(() => {
    form.current?.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
  }, [form]);
}

function Form({ found, name, onClose, onSaved }: Props & { found: Refunded }): VNode {
  const { t } = useI18n();
  const { alert, form, ...state } = useRefundForm({ found, onSaved });
  useArrived(form.ref);
  const idle = found.refund === undefined ? "refunds.action" : "common.save";
  const sending = found.refund === undefined ? "refunds.saving" : "common.saving";
  return (
    <>
      <Summary found={found} name={name} />
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-3" onSubmit={form.onSubmit}>
        <RefundFields state={{ ...state, alert, form }} found={found} />
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {t(form.busy ? sending : idle)}
          </Button>
        </DialogActions>
      </form>
    </>
  );
}

function Failed({ onClose, onRetry }: { onClose: () => void; onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <>
      <Alert kind="error" message={t("refunds.load_failed")} />
      <DialogActions>
        <Button variant="secondary" onClick={onClose}>
          {t("common.cancel")}
        </Button>
        <Button onClick={onRetry}>{t("common.retry")}</Button>
      </DialogActions>
    </>
  );
}

function Body(props: Props): VNode {
  const { loaded, load } = useRefunded(props);
  if (loaded.status === "ready") {
    return <Form {...props} found={loaded} />;
  }
  if (loaded.status === "failed") {
    return <Failed onClose={props.onClose} onRetry={load} />;
  }
  return (
    <LoadingRegion>
      {rows.map((row) => (
        <SkeletonRow key={row} />
      ))}
    </LoadingRegion>
  );
}

function RefundDialog(props: Props): VNode {
  const { t } = useI18n();
  const title = props.refundId === undefined ? "refunds.new_title" : "refunds.amend_title";
  return (
    <Dialog title={t(title)} onClose={props.onClose}>
      <Body {...props} />
    </Dialog>
  );
}

export { RefundDialog };
