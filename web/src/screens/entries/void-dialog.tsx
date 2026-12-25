// The "Void entry" frames. Voiding appends to the history, so it asks first.
import type { VNode } from "preact";
import { useRef, useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney } from "../../i18n/money.ts";
import { failureMessage } from "../messages.ts";
import { refundedOf } from "../refunds/refunded.ts";
import { useForm } from "../use-form.ts";
import { type Item, outdated, readEntry, voidEntry } from "./requests.ts";

interface Props {
  readonly entry: Item;
  // The place or source, as the row names it.
  readonly name: string;
  readonly onClose: () => void;
  readonly onVoided: () => void;
  readonly onOutdated: () => void;
}

const entryRefusals = { voided: "error.entry_voided", changed: "entries.changed" } as const;

const refusals = {
  expense: entryRefusals,
  income: entryRefusals,
  transfer: { voided: "error.transfer_voided", changed: "transfers.changed" },
} as const;

function useVoid({ entry, onVoided, onOutdated }: Props) {
  const api = useApi();
  const { t } = useI18n();
  const [alert, setAlert] = useState<string>();
  // The entry as last read: a refused void is retried from here.
  const seen = useRef(entry);
  const form = useForm(async () => {
    setAlert(undefined);
    const outcome = await voidEntry(api, seen.current);
    if (outcome.ok) {
      onVoided();
      return true;
    }
    const { failure } = outcome;
    if (failure.kind !== "api" || !outdated.has(failure.code)) {
      setAlert(failureMessage(failure, t));
      return false;
    }
    onOutdated();
    const latest = await readEntry(api, seen.current);
    if (latest.ok) {
      seen.current = latest.data;
    }
    const voided = latest.ok && latest.data.voidedAt !== null;
    setAlert(t(voided ? refusals[entry.type].voided : refusals[entry.type].changed));
    return false;
  });
  return { alert, form };
}

function VoidDialog(props: Props): VNode {
  const { entry, name, onClose } = props;
  const { locale, t } = useI18n();
  const { alert, form } = useVoid(props);
  const refunded = refundedOf(entry);
  const question = (): string => {
    if (entry.type === "transfer") {
      return t("transfers.void_body", { amount: formatMoney(entry.value, locale) });
    }
    if (entry.type === "income") {
      return t("entries.void_income", { name });
    }
    const onCard = entry.paidFrom.type === "credit_card";
    return t(onCard ? "entries.void_card_expense" : "entries.void_expense", { name });
  };
  return (
    <Dialog
      title={t(entry.type === "transfer" ? "transfers.void_title" : "entries.void_title")}
      onClose={onClose}
    >
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        {refunded === undefined ? (
          <p class="text-body text-text-secondary">{question()}</p>
        ) : (
          <Alert
            kind="info"
            message={t("refunds.holds", { amount: formatMoney(refunded, locale) })}
          />
        )}
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button
            type="submit"
            variant="danger"
            loading={form.busy}
            disabled={refunded !== undefined}
          >
            {t(form.busy ? "entries.voiding" : "entries.void")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { VoidDialog };
