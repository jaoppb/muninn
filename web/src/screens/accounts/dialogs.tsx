// The dialog that is open, if any.
import type { VNode } from "preact";
import { ArchiveDialog } from "./change-dialogs.tsx";
import { OpenDialog } from "./open-dialog.tsx";
import { RenameDialog } from "./rename-dialog.tsx";
import type { Account } from "./requests.ts";
import type { useAccounts } from "./use-accounts.ts";
import type { Open, useOverlay } from "./use-overlay.ts";

interface Props {
  accounts: ReturnType<typeof useAccounts>;
  overlay: ReturnType<typeof useOverlay>;
}

function Opening({ accounts, overlay, dialog }: Props & { dialog: Open }): VNode {
  return (
    <OpenDialog
      onClose={overlay.close}
      onOpened={(account): void => {
        accounts.add(account);
        overlay.finish(dialog, "account.opened_toast");
      }}
      onAlreadyOpen={(): void => {
        accounts.refresh();
        overlay.finish(dialog, "account.opened_toast");
      }}
    />
  );
}

function Changing(props: Props & { dialog: Open; account: Account }): VNode {
  const { accounts, overlay, dialog, account } = props;
  const archive = dialog.kind === "archive";
  const Shown = archive ? ArchiveDialog : RenameDialog;
  return (
    <Shown
      account={account}
      onRenamed={accounts.replace}
      onClose={overlay.close}
      onOutdated={accounts.refresh}
      onChanged={(changed): void => {
        accounts.replace(changed);
        overlay.finish(dialog, archive ? "account.archived_toast" : "account.renamed_toast");
      }}
    />
  );
}

function Dialogs({ accounts, overlay }: Props): VNode | null {
  const { dialog } = overlay;
  const { listing } = accounts;
  if (dialog === undefined) {
    return null;
  }
  if (dialog.kind === "open") {
    return <Opening accounts={accounts} overlay={overlay} dialog={dialog} />;
  }
  const account =
    listing.status === "ready"
      ? listing.accounts.find((found) => found.id === dialog.accountId)
      : undefined;
  return account === undefined ? null : (
    <Changing accounts={accounts} overlay={overlay} dialog={dialog} account={account} />
  );
}

export { Dialogs };
