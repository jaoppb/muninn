// The Figma `Change icon dialog`: the item, the picker with its colors, then Save.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Button } from "../atoms/button.tsx";
import { ItemIcon } from "../atoms/item-icon.tsx";
import { Alert } from "../molecules/alert.tsx";
import { brandFor, iconOf, type Picked } from "../shared/brand-aliases.ts";
import type { ColorKey } from "../shared/color-catalogue.ts";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import type { Refusal } from "../types.ts";
import { Dialog, DialogActions } from "./dialog.tsx";
import { IconPicker } from "./icon-picker.tsx";

interface Props {
  kind: ItemKind;
  item: { name: string; icon: IconKey | null; color: ColorKey | null };
  onClose: () => void;
  onSave: (icon: IconKey | null, color: ColorKey | null) => Promise<Refusal | undefined>;
}

function useSaving({ item, onSave }: Props) {
  // An item without an icon may be named after a brand, which is then suggested.
  const [picked, setPicked] = useState<Picked>(item.icon ?? undefined);
  const [color, setColor] = useState(item.color);
  const [alert, setAlert] = useState<string>();
  const [busy, setBusy] = useState(false);
  const icon = iconOf(picked, item.name);
  const save = async (): Promise<void> => {
    setAlert(undefined);
    setBusy(true);
    const refusal = await onSave(icon, color);
    setBusy(false);
    setAlert(refusal?.alert);
  };
  return { icon, setPicked, color, setColor, alert, busy, save };
}

function ChangeIconDialog(props: Props): VNode {
  const { kind, item, onClose } = props;
  const { t } = useI18n();
  const { icon, setPicked, color, setColor, alert, busy, save } = useSaving(props);
  return (
    <Dialog title={t("item.change_icon")} onClose={onClose} roomy={true}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <div class="flex items-center gap-3">
        <ItemIcon kind={kind} icon={icon} color={color} />
        <span class="min-w-0 break-words text-body">{item.name}</span>
      </div>
      {/* The sheet gives the picker what its header, item and actions leave. */}
      <div class="flex h-[calc(100dvh-16.75rem)] min-h-60 flex-col md:h-100 md:max-h-[50dvh]">
        <IconPicker
          kind={kind}
          value={icon}
          suggested={brandFor(item.name)}
          onPick={setPicked}
          color={color}
          onColor={setColor}
        />
      </div>
      <DialogActions>
        <Button variant="secondary" onClick={onClose}>
          {t("common.cancel")}
        </Button>
        <Button loading={busy} onClick={save}>
          {t(busy ? "common.saving" : "common.save")}
        </Button>
      </DialogActions>
    </Dialog>
  );
}

export { ChangeIconDialog };
