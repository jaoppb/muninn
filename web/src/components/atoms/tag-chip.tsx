import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { focusRing } from "../shared/classes.ts";
import { type ColorKey, tintOf } from "../shared/color-catalogue.ts";
import type { IconKey } from "../shared/icon-catalogue.ts";
import { Icon } from "./icon.tsx";
import { Glyph } from "./item-icon.tsx";

const chip = "inline-flex h-6 items-center gap-1 rounded-full text-label";
const plain = "bg-bg-subtle text-text-primary";

interface Props {
  name: string;
  icon?: IconKey | null | undefined;
  // Tints the chip, unless it is a selected toggle.
  color?: ColorKey | null | undefined;
  // Makes the chip removable.
  onRemove?: () => void;
  // Keeps the remove button in place but inert.
  disabled?: boolean;
  // Makes the chip a toggle, such as a filter.
  onToggle?: () => void;
  selected?: boolean;
}

function TagChip(props: Props): VNode {
  const { name, onRemove, onToggle, selected = false, disabled = false } = props;
  const { t } = useI18n();
  const glyph = <Glyph kind="tag" icon={props.icon} class="size-3.5" />;
  const tint = tintOf(props.color);
  const fill = tint ? `${tint.fill} ${tint.ink}` : plain;
  if (onToggle !== undefined) {
    return (
      <button
        type="button"
        class={`${chip} cursor-pointer px-2 ${selected ? "bg-accent-subtle text-accent-text" : fill} ${focusRing}`}
        aria-pressed={selected}
        onClick={onToggle}
      >
        {glyph}
        {name}
      </button>
    );
  }
  return (
    <span class={`${chip} ${fill} ${onRemove === undefined ? "px-2" : "pl-2"}`}>
      {glyph}
      {name}
      {onRemove === undefined ? null : (
        <button
          type="button"
          class={`inline-flex size-6 cursor-pointer items-center justify-center rounded-full disabled:cursor-default ${focusRing}`}
          aria-label={t("picker.tags_remove", { name })}
          onClick={onRemove}
          disabled={disabled}
        >
          <Icon name="close" class="!size-3.5" />
        </button>
      )}
    </span>
  );
}

export { TagChip };
