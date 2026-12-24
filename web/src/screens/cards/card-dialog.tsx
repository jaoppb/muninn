// The "New card" and "Edit card" frames: two columns from 768px up, a sheet below.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { NewBankDialog } from "../accounts/new-bank-dialog.tsx";
import type { Bank } from "../accounts/requests.ts";
import { LookFields, TermFields } from "./card-fields.tsx";
import { type Settings, useCardForm } from "./card-form.ts";

interface Props extends Settings {
  readonly onClose: () => void;
}

function Submit({ busy, editing }: { busy: boolean; editing: boolean }): VNode {
  const { t } = useI18n();
  const idle = editing ? "common.save" : "cards.add";
  const sending = editing ? "common.saving" : "cards.adding";
  return (
    <Button type="submit" block={true} loading={busy}>
      {t(busy ? sending : idle)}
    </Button>
  );
}

// The sheet is taller than the screen and the focus goes to a field, which would leave the reason
// out of sight above it.
function useShown(alert: string | undefined, busy: boolean) {
  const shown = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (alert !== undefined && !busy) {
      shown.current?.scrollIntoView?.({ block: "nearest" });
    }
  }, [alert, busy]);
  return shown;
}

function CardDialog(props: Props): VNode {
  const { t } = useI18n();
  const state = useCardForm(props);
  const { alert, form, banks, changeBank, editing } = state;
  const refusal = useShown(alert, form.busy);
  // The name of the bank being created, over the card's dialog.
  const [creating, setCreating] = useState<string>();
  const created = (bank: Bank): void => {
    banks.add(bank);
    changeBank(bank.id);
    setCreating(undefined);
  };
  return (
    <>
      <Dialog
        title={t(editing ? "cards.edit_title" : "cards.new_title")}
        onClose={props.onClose}
        broad={true}
      >
        {alert === undefined ? null : (
          <div ref={refusal}>
            <Alert kind="error" message={alert} />
          </div>
        )}
        <form
          ref={form.ref}
          noValidate={true}
          class="grid items-start gap-3 md:grid-cols-2 md:gap-8"
          onSubmit={form.onSubmit}
        >
          <LookFields state={state} onCreate={setCreating} />
          <div class="flex min-w-0 flex-col gap-3 md:gap-4">
            <TermFields state={state} />
            <Submit busy={form.busy} editing={editing} />
          </div>
        </form>
      </Dialog>
      {creating === undefined ? null : (
        <NewBankDialog name={creating} onClose={() => setCreating(undefined)} onCreated={created} />
      )}
    </>
  );
}

export { CardDialog };
