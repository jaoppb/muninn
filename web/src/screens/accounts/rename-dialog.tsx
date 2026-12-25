// The "Rename account" frames: its name, and its icon and color beside it.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { IconField } from "../../components/organisms/icon-field.tsx";
import { iconOf, type Picked } from "../../components/shared/brand-aliases.ts";
import { useI18n } from "../../i18n/context.ts";
import { useForm } from "../use-form.ts";
import { type Account, changeColor, changeIcon, renameAccount } from "./requests.ts";
import { type Callbacks, useChange } from "./use-change.ts";

const longestName = 100;

interface Props extends Callbacks {
  readonly account: Account;
  // A step was saved and another is still to be.
  readonly onRenamed: (account: Account) => void;
  readonly onClose: () => void;
}

// The name, then the icon and the color when they differ, each at the version the one before
// answered.
function useSave({ account, onRenamed }: Props) {
  const api = useApi();
  return async (name: string, icon: Account["look"]["icon"], color: Account["look"]["color"]) => {
    let saved = await renameAccount(api, account, name);
    if (saved.ok && icon !== saved.data.look.icon) {
      onRenamed(saved.data);
      saved = await changeIcon(api, saved.data, icon);
    }
    if (saved.ok && color !== saved.data.look.color) {
      onRenamed(saved.data);
      saved = await changeColor(api, saved.data, color);
    }
    return saved;
  };
}

function useRename(props: Props) {
  const { account, onRenamed: _, ...callbacks } = props;
  const { t } = useI18n();
  const [name, setName] = useState(account.name);
  // An account without an icon may be at a brand's bank, which is then suggested.
  const [picked, setPicked] = useState<Picked>(account.look.icon ?? undefined);
  const [color, setColor] = useState(account.look.color);
  const [error, setError] = useState<string>();
  const change = useChange(callbacks);
  const save = useSave(props);
  const icon = iconOf(picked, account.bank.name);
  const form = useForm(async () => {
    const empty = name.trim() === "";
    setError(empty ? t("account.name_required") : undefined);
    return !empty && (await change.run(() => save(name, icon, color)));
  });
  const looks = { picked, setPicked, color, setColor };
  return { name, setName, ...looks, error, alert: change.alert, form };
}

function IconAndName({
  state,
  account,
}: {
  state: ReturnType<typeof useRename>;
  account: Account;
}) {
  const { t } = useI18n();
  const { name, setName, picked, setPicked, color, setColor, error, form } = state;
  return (
    <div class="flex items-start gap-3">
      <IconField
        kind="account"
        name={account.bank.name}
        value={picked}
        fallback={account.bank.look.icon}
        onChange={setPicked}
        color={color}
        fallbackColor={account.bank.look.color}
        onColor={setColor}
      />
      <div class="min-w-0 flex-1">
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
      </div>
    </div>
  );
}

function RenameDialog(props: Props): VNode {
  const { t } = useI18n();
  const state = useRename(props);
  const { alert, form } = state;
  return (
    <Dialog title={t("account.rename_title")} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <IconAndName state={state} account={props.account} />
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

export { RenameDialog };
