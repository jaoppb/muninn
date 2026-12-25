// What the rows of a statement offer, through the dialogs of the entries list.
import { useApi } from "../../api/context.ts";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { readEntry } from "../entries/requests.ts";
import { useDialogs } from "../entries/use-dialogs.ts";
import { failureMessage } from "../messages.ts";
import { readRefund } from "../refunds/requests.ts";
import { useNotify } from "../use-toasts.ts";
import type { Purchase, RefundLine } from "./statement-requests.ts";

// Amending a refund reads in its own dialog; voiding one asks about what is read first.
function useRefundActions(dialogs: ReturnType<typeof useDialogs>) {
  const api = useApi();
  const { t } = useI18n();
  const notify = useNotify();
  const voiding = async (id: string): Promise<void> => {
    const found = await readRefund(api, id);
    if (found.ok) {
      dialogs.setOpen({ kind: "void_refund", refund: found.data });
    } else {
      notify({ failure: failureMessage(found.failure, t) });
    }
  };
  return ({ id, expenseId }: RefundLine, name: string): readonly Action[] => [
    {
      label: t("entries.amend"),
      onSelect: () => dialogs.setOpen({ kind: "refund", expenseId, name, refundId: id }),
    },
    { label: t("entries.void"), onSelect: () => voiding(id) },
  ];
}

function usePurchaseActions() {
  const api = useApi();
  const { t } = useI18n();
  const notify = useNotify();
  const dialogs = useDialogs();
  // The row holds an installment: the dialog needs the whole entry, as it is now.
  const ask = async (kind: "amend" | "void", id: string, name: string): Promise<void> => {
    const found = await readEntry(api, { type: "expense", id });
    if (found.ok) {
      dialogs.setOpen({ kind, entry: found.data, name });
    } else {
      notify({ failure: failureMessage(found.failure, t) });
    }
  };
  const actionsOf = ({ id, refunds }: Purchase, name: string): readonly Action[] => {
    const refund = {
      label: t("refunds.action"),
      onSelect: () => dialogs.setOpen({ kind: "refund", expenseId: id, name }),
    };
    return [
      { label: t("entries.amend"), onSelect: () => ask("amend", id, name) },
      ...(refunds.refundable.minorUnits > 0 ? [refund] : []),
      { label: t("entries.void"), onSelect: () => ask("void", id, name) },
    ];
  };
  return { dialogs, actionsOf, refundActionsOf: useRefundActions(dialogs) };
}

export { usePurchaseActions };
