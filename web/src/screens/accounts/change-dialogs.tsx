// The "Rename account" and "Archive account" frames.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { useForm } from "../use-form.ts";
import { type Account, archiveAccount, renameAccount } from "./requests.ts";
import { type Callbacks, useChange } from "./use-change.ts";

const longestName = 100;

interface Props extends Callbacks {
  readonly account: Account;
  readonly onClose: () => void;
}

function useRename({ account, ...callbacks }: Props) {
  const api = useApi();
  const { t } = useI18n();
  const [name, setName] = useState(account.name);
  const [error, setError] = useState<string>();
  const change = useChange(callbacks);
  const form = useForm(async () => {
    const empty = name.trim() === "";
    setError(empty ? t("account.name_required") : undefined);
    return !empty && (await change.run(() => renameAccount(api, account, name)));
  });
  return { name, setName, error, alert: change.alert, form };
}

function RenameDialog(props: Props): VNode {
  const { t } = useI18n();
  const { name, setName, error, alert, form } = useRename(props);
  return (
    <Dialog title={t("account.rename_title")} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <Field
          label={t("account.name")}
          value={name}
          onChange={setName}
          error={error}
          input={{
            name: "name",
            autocomplete: "off",
            placeholder: t("account.name_placeholder"),
            maxLength: longestName,
            disabled: form.busy,
          }}
        />
        <DialogActions>
          <Button variant="secondary" onClick={props.onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {t(form.busy ? "common.saving" : "common.save")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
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

export { ArchiveDialog, RenameDialog };
