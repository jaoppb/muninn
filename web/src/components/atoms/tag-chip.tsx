import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { focusRing } from "../shared/classes.ts";
import { Icon } from "./icon.tsx";

const chip = "inline-flex h-6 items-center gap-1 rounded-full text-label";
const plain = "bg-bg-subtle text-text-primary";

interface Props {
  name: string;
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
  if (onToggle !== undefined) {
    return (
      <button
        type="button"
        class={`${chip} cursor-pointer px-2 ${selected ? "bg-accent-subtle text-accent-text" : plain} ${focusRing}`}
        aria-pressed={selected}
        onClick={onToggle}
      >
        {name}
      </button>
    );
  }
  return (
    <span class={`${chip} ${plain} ${onRemove === undefined ? "px-2" : "pl-2"}`}>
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
