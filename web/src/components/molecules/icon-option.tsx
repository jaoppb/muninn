// The Figma `Icon option`: one choice of the picker's grid.
import type { VNode } from "preact";
import { Icon } from "../atoms/icon.tsx";
import { Glyph } from "../atoms/item-icon.tsx";
import { focusRing } from "../shared/classes.ts";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";

interface Props {
  kind: ItemKind;
  // `null` is Default, whose name is written beside the drawing.
  value: IconKey | null;
  name: string;
  selected: boolean;
  tabStop: boolean;
  onPick: () => void;
}

// A border and a check mark the selection, so colour never does it alone.
function Tile({ kind, value, selected }: Omit<Props, "name" | "tabStop" | "onPick">): VNode {
  return (
    <span
      class={`relative inline-flex aspect-square w-full max-w-10 items-center justify-center rounded-md border-2 ${selected ? "border-accent-graphic bg-accent-subtle" : "border-transparent group-hover:bg-bg-subtle"}`}
    >
      <Glyph kind={kind} icon={value} />
      {selected ? (
        <span
          data-check="true"
          class="-top-1.5 -right-1.5 absolute inline-flex size-4 items-center justify-center rounded-full bg-accent-graphic text-text-on-accent"
        >
          <Icon name="check" class="!size-3" />
        </span>
      ) : null}
    </span>
  );
}

function IconOption(props: Props): VNode {
  const { value, name, selected, tabStop, onPick } = props;
  const written = value === null;
  return (
    <button
      type="button"
      role="option"
      data-option={value ?? "default"}
      aria-selected={selected}
      aria-label={written ? undefined : name}
      title={written ? undefined : name}
      tabIndex={tabStop ? 0 : -1}
      class={`group flex cursor-pointer items-center gap-2 rounded-md text-body text-text-primary ${focusRing}`}
      onClick={onPick}
    >
      {written ? (
        <>
          <span class="flex w-10">
            <Tile {...props} />
          </span>
          {name}
        </>
      ) : (
        <Tile {...props} />
      )}
    </button>
  );
}

export { IconOption };
