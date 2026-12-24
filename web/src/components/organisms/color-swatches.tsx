// The Figma `Tint swatch` row of the picker: no color or one of the tints, as one radio group.
import type { VNode } from "preact";
import { useId } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { type ColorKey, colorKeys, tintOf } from "../shared/color-catalogue.ts";

interface SwatchProps {
  color: ColorKey | null;
  group: string;
  checked: boolean;
  onPick: (color: ColorKey | null) => void;
}

// The ring and the check mark the selection, so color never does it alone.
function Mark({ color, checked }: { color: ColorKey | null; checked: boolean }): VNode {
  const tint = tintOf(color);
  const drawn = tint
    ? `${tint.fill} ${tint.ink} ${tint.edge}`
    : "border-text-secondary bg-bg-subtle text-text-secondary";
  const cross = color === null ? <Icon name="close" class="!size-3.5" /> : null;
  return (
    <span
      aria-hidden="true"
      class={`inline-flex size-8 items-center justify-center rounded-full border-2 peer-focus-visible:outline-2 peer-focus-visible:outline-accent-graphic peer-focus-visible:outline-offset-2 ${checked ? "border-accent-graphic" : "border-transparent"}`}
    >
      <span
        class={`inline-flex size-6 items-center justify-center rounded-full border-[1.5px] ${drawn}`}
      >
        {checked ? (
          <span data-check="true" class="inline-flex">
            <Icon name="check" class="!size-3.5" />
          </span>
        ) : (
          cross
        )}
      </span>
    </span>
  );
}

function Swatch({ color, group, checked, onPick }: SwatchProps): VNode {
  const { t } = useI18n();
  const name = t(color === null ? "color.none" : `color.${color}`);
  return (
    <label class="inline-flex cursor-pointer" title={name}>
      <input
        type="radio"
        class="peer sr-only"
        name={group}
        aria-label={name}
        checked={checked}
        onChange={(): void => onPick(color)}
        // The picker may sit inside a form, which Enter would otherwise submit.
        onKeyDown={(event): void => {
          if (event.key === "Enter") {
            event.preventDefault();
          }
        }}
      />
      <Mark color={color} checked={checked} />
    </label>
  );
}

interface Props {
  value: ColorKey | null;
  onPick: (color: ColorKey | null) => void;
}

function ColorSwatches({ value, onPick }: Props): VNode {
  const { t } = useI18n();
  const group = useId();
  return (
    <fieldset class="m-0 flex min-w-0 shrink-0 flex-col gap-1 p-0">
      <legend class="mb-1 p-0 text-label text-text-secondary">{t("color.label")}</legend>
      <div class="flex flex-wrap gap-1">
        {[null, ...colorKeys].map((color) => (
          <Swatch
            key={color ?? "none"}
            color={color}
            group={group}
            checked={color === value}
            onPick={onPick}
          />
        ))}
      </div>
    </fieldset>
  );
}

export { ColorSwatches };
