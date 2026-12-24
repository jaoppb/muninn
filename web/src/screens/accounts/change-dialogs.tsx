// The "Archive account" frames.
import type { VNode } from "preact";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { useForm } from "../use-form.ts";
import { type Account, archiveAccount } from "./requests.ts";
import { type Callbacks, useChange } from "./use-change.ts";

interface Props extends Callbacks {
  readonly account: Account;
  readonly onClose: () => void;
}

function ArchiveDialog(props: Props): VNode {
  const { account, onClose } = props;
  const api = useApi();
  const { t } = useI18n();
  const change = useChange(props);
  const form = useForm(() => change.run(() => archiveAccount(api, account)));
  return (
    <Dialog title={t("account.archive_title")} onClose={onClose}>
      {change.alert === undefined ? null : <Alert kind="error" message={change.alert} />}
      <form ref={form.ref} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <p class="text-body text-text-secondary">
          {t("account.archive_body", { name: account.name })}
        </p>
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" variant="danger" loading={form.busy}>
            {t(form.busy ? "account.archiving" : "account.archive")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { ArchiveDialog };
