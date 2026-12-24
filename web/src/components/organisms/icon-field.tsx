// The Figma `Icon field`: the button beside a name field, showing the icon in its color and opening
// the picker.
import type { VNode } from "preact";
import { useRef, useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { ItemIcon } from "../atoms/item-icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { brandFor, iconOf, type Picked } from "../shared/brand-aliases.ts";
import { focusRing } from "../shared/classes.ts";
import type { ColorKey } from "../shared/color-catalogue.ts";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import { IconPicker } from "./icon-picker.tsx";
import { IconPopup } from "./icon-popup.tsx";

interface Props {
  kind: ItemKind;
  // The item's name, or its institution or issuer: it may suggest a brand.
  name: string;
  value: Picked;
  // Shown while the item has no icon of its own, such as its bank's.
  fallback?: IconKey | null | undefined;
  onChange: (value: IconKey | null) => void;
  color: ColorKey | null;
  // The color of the fallback icon, such as the bank's.
  fallbackColor?: ColorKey | null | undefined;
  onColor: (color: ColorKey | null) => void;
}

function IconField(props: Props): VNode {
  const { kind, name, value, fallback, onChange, color, onColor } = props;
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const icon = iconOf(value, name);
  // A borrowed icon keeps its own color until this item has one.
  const tinted = color ?? (icon === null ? props.fallbackColor : null);
  const label = t("icon.field");
  const pick = (picked: IconKey | null): void => {
    onChange(picked);
    setOpen(false);
  };
  return (
    <div class="w-10 shrink-0">
      <FieldShell label={label}>
        {({ id }): VNode => (
          <button
            ref={button}
            id={id}
            type="button"
            aria-label={`${label}: ${icon === null ? t("icon.default") : t(`icon.${icon}`)}`}
            aria-haspopup="dialog"
            aria-expanded={open}
            class={`inline-flex size-10 cursor-pointer items-center justify-center rounded-md border border-border-control bg-bg-surface aria-expanded:outline-2 aria-expanded:-outline-offset-1 aria-expanded:outline-accent-graphic ${focusRing}`}
            onClick={(): void => setOpen(true)}
          >
            <span class="flex scale-80">
              <ItemIcon kind={kind} icon={icon ?? fallback} color={tinted} />
            </span>
          </button>
        )}
      </FieldShell>
      {open ? (
        <IconPopup label={label} anchor={button} onClose={(): void => setOpen(false)}>
          <IconPicker
            kind={kind}
            value={icon}
            suggested={brandFor(name)}
            onPick={pick}
            color={color}
            onColor={onColor}
          />
        </IconPopup>
      ) : null}
    </div>
  );
}

export { IconField };
