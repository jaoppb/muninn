// The name of an item, with its icon and color when it is being created: the Figma create and
// rename dialogs.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { useForm } from "../../screens/use-form.ts";
import { Button } from "../atoms/button.tsx";
import { Alert } from "../molecules/alert.tsx";
import { Field } from "../molecules/field.tsx";
import { iconOf, type Picked } from "../shared/brand-aliases.ts";
import type { ColorKey } from "../shared/color-catalogue.ts";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import type { Refusal } from "../types.ts";
import { Dialog, DialogActions } from "./dialog.tsx";
import { IconField } from "./icon-field.tsx";

const longestName = 50;

interface Props {
  title: string;
  initialName?: string;
  // Given for a new item, which also gets an icon and a color.
  kind?: ItemKind;
  submit: { label: string; busy: string };
  onClose: () => void;
  onSubmit: (
    name: string,
    icon: IconKey | null,
    color: ColorKey | null,
  ) => Promise<Refusal | undefined>;
}

function useNameForm({ initialName = "", onSubmit }: Props) {
  const { t } = useI18n();
  const [name, setName] = useState(initialName);
  const [picked, setPicked] = useState<Picked>();
  // Nothing until picked, so restoring an archived item keeps its color.
  const [color, setColor] = useState<ColorKey | null>();
  const [refusal, setRefusal] = useState<Refusal>({});
  const form = useForm(async () => {
    setRefusal({});
    const found =
      name.trim() === ""
        ? { field: t("item.name_required") }
        : await onSubmit(name, iconOf(picked, name), color ?? null);
    setRefusal(found ?? {});
    return found === undefined;
  });
  // The refusal was about the name as it was.
  const rename = (next: string): void => {
    setName(next);
    setRefusal({});
  };
  const looks = { picked, setPicked, color, setColor };
  return { name, setName: rename, ...looks, refusal, setRefusal, form };
}

// Brings back the archived item that holds the name, in place of making a new one.
function Restore({ state }: { state: ReturnType<typeof useNameForm> }): VNode | null {
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  const { refusal, setRefusal, picked, color } = state;
  const { restore } = refusal;
  if (restore === undefined) {
    return null;
  }
  const send = async (): Promise<void> => {
    setBusy(true);
    const found = await restore(picked, color);
    setBusy(false);
    if (found !== undefined) {
      setRefusal({ ...refusal, ...found });
    }
  };
  return (
    <div class="pl-13">
      <Button variant="secondary" loading={busy} onClick={send}>
        {t("item.restore")}
      </Button>
    </div>
  );
}

function NameRow({
  state,
  kind,
}: {
  state: ReturnType<typeof useNameForm>;
  kind?: ItemKind;
}): VNode {
  const { t } = useI18n();
  const { name, setName, picked, setPicked, color, setColor, refusal, form } = state;
  return (
    <div class="flex items-start gap-3">
      {kind === undefined ? null : (
        <IconField
          kind={kind}
          name={name}
          value={picked}
          onChange={setPicked}
          color={color ?? null}
          onColor={setColor}
        />
      )}
      <div class="min-w-0 flex-1">
        <Field
          label={t("item.name")}
          value={name}
          onChange={setName}
          error={refusal.field}
          input={{
            name: "name",
            autocomplete: "off",
            maxLength: longestName,
            disabled: form.busy,
            "data-initial-focus": "true",
          }}
        />
      </div>
    </div>
  );
}

function ItemNameDialog(props: Props): VNode {
  const { title, kind, submit, onClose } = props;
  const { t } = useI18n();
  const state = useNameForm(props);
  const { refusal, form } = state;
  return (
    <Dialog title={title} onClose={onClose} roomy={true}>
      {refusal.alert === undefined ? null : <Alert kind="error" message={refusal.alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <NameRow state={state} {...(kind === undefined ? {} : { kind })} />
        <Restore state={state} />
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {form.busy ? submit.busy : submit.label}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { ItemNameDialog };
