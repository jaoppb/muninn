// Amending and voiding a purchase from its row, through the dialogs of the entries list.
import { useApi } from "../../api/context.ts";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { readEntry } from "../entries/requests.ts";
import { useDialogs } from "../entries/use-dialogs.ts";
import { failureMessage } from "../messages.ts";
import { useNotify } from "../use-toasts.ts";

function usePurchaseActions() {
  const api = useApi();
  const { t } = useI18n();
  const notify = useNotify();
  const dialogs = useDialogs();
  // The row holds an installment: the dialog needs the whole entry, as it is now.
  const ask = async (kind: "amend" | "void", id: string, name: string): Promise<void> => {
    const found = await readEntry(api, { kind: "expense", id } as Parameters<typeof readEntry>[1]);
    if (found.ok) {
      dialogs.setOpen({ kind, entry: found.data, name });
    } else {
      notify({ failure: failureMessage(found.failure, t) });
    }
  };
  const actionsOf = ({ id }: { id: string }, name: string): readonly Action[] => [
    { label: t("entries.amend"), onSelect: () => ask("amend", id, name) },
    { label: t("entries.void"), onSelect: () => ask("void", id, name) },
  ];
  return { dialogs, actionsOf };
}

export { usePurchaseActions };
