// The amend or void dialog that is open, if any.
import type { VNode } from "preact";
import { EntryDialog } from "../entry/entry-dialog.tsx";
import type { Done } from "../use-toasts.ts";
import type { useDialogs } from "./use-dialogs.ts";
import { VoidDialog } from "./void-dialog.tsx";

interface Props {
  dialogs: ReturnType<typeof useDialogs>;
  onChanged: () => void;
  onVoidedElsewhere: () => void;
}

function Dialogs({ dialogs, onChanged, onVoidedElsewhere }: Props): VNode | null {
  const { open, close, finish } = dialogs;
  if (open === undefined) {
    return null;
  }
  const changed = (message: Done): void => {
    onChanged();
    finish(open, message);
  };
  if (open.kind === "void") {
    return (
      <VoidDialog
        entry={open.entry}
        name={open.name}
        onClose={close}
        onOutdated={onChanged}
        onVoided={(): void =>
          changed(
            open.entry.type === "transfer" ? "transfers.voided_toast" : "entries.voided_toast",
          )
        }
      />
    );
  }
  return (
    <EntryDialog
      onClose={close}
      onChanged={(): void => undefined}
      amend={{
        entry: open.entry,
        onAmended: () =>
          changed(
            open.entry.type === "transfer" ? "transfers.amended_toast" : "entries.amended_toast",
          ),
        onOutdated: onChanged,
        onVoided: () => {
          onVoidedElsewhere();
          finish(open);
        },
      }}
    />
  );
}

export { Dialogs };
