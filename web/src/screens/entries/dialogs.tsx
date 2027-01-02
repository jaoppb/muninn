// The dialog of an entry or of a refund that is open, if any.
import type { VNode } from "preact";
import { DeferredEntryDialog } from "../deferred-entry-dialog.tsx";
import { RefundDialog } from "../refunds/refund-dialog.tsx";
import { VoidRefundDialog } from "../refunds/void-refund-dialog.tsx";
import type { Done } from "../use-toasts.ts";
import type { Open, useDialogs } from "./use-dialogs.ts";
import { VoidDialog } from "./void-dialog.tsx";

interface Props {
  dialogs: ReturnType<typeof useDialogs>;
  onChanged: () => void;
  onVoidedElsewhere: () => void;
}

type OfEntry = Extract<Open, { kind: "amend" | "void" }>;
type OfRefund = Exclude<Open, OfEntry>;

// Something was done: the page reads again, the dialog goes and says so.
const done =
  ({ dialogs, onChanged }: Props, open: Open, message: Done) =>
  (): void => {
    onChanged();
    dialogs.finish(open, message);
  };

function RefundDialogs(props: Props & { open: OfRefund }): VNode {
  const { open, dialogs, onChanged } = props;
  if (open.kind === "void_refund") {
    return (
      <VoidRefundDialog
        refund={open.refund}
        onClose={dialogs.close}
        onStale={onChanged}
        onVoided={done(props, open, "refunds.voided_toast")}
      />
    );
  }
  const saved = open.refundId === undefined ? "refunds.recorded_toast" : "refunds.amended_saved";
  return (
    <RefundDialog
      expenseId={open.expenseId}
      refundId={open.refundId}
      name={open.name}
      onClose={dialogs.close}
      onSaved={done(props, open, saved)}
    />
  );
}

function Amend(props: Props & { open: OfEntry }): VNode {
  const { open, dialogs, onChanged, onVoidedElsewhere } = props;
  const { entry, name } = open;
  const amended = entry.type === "transfer" ? "transfers.amended_toast" : "entries.amended_toast";
  return (
    <DeferredEntryDialog
      onClose={dialogs.close}
      onChanged={(): void => undefined}
      amend={{
        entry,
        onAmended: done(props, open, amended),
        onOutdated: onChanged,
        onVoided: () => {
          onVoidedElsewhere();
          dialogs.finish(open);
        },
        onRefund: () => dialogs.setOpen({ kind: "refund", expenseId: entry.id, name }),
      }}
    />
  );
}

function Dialogs(props: Props): VNode | null {
  const { dialogs, onChanged } = props;
  const { open } = dialogs;
  if (open === undefined) {
    return null;
  }
  if (open.kind === "refund" || open.kind === "void_refund") {
    return <RefundDialogs {...props} open={open} />;
  }
  if (open.kind === "amend") {
    return <Amend {...props} open={open} />;
  }
  const { entry, name } = open;
  const voided = entry.type === "transfer" ? "transfers.voided_toast" : "entries.voided_toast";
  return (
    <VoidDialog
      entry={entry}
      name={name}
      onClose={dialogs.close}
      onOutdated={onChanged}
      onVoided={done(props, open, voided)}
    />
  );
}

export { Dialogs };
