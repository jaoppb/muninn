import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { Checkbox } from "../atoms/checkbox.tsx";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { control, popup } from "../shared/classes.ts";
import { listPlacement } from "../shared/place.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import type { Option } from "../types.ts";
import { Popup } from "./popup.tsx";

interface Props {
  label: string;
  options: readonly Option[];
  selected: readonly string[];
  // What the closed control reads with nothing chosen, and with several.
  summary: { none: string; several: (count: number) => string };
  onChange: (selected: readonly string[]) => void;
}

function Choices({ label, options, selected, onChange }: Omit<Props, "summary">): VNode {
  const group = useRef<HTMLFieldSetElement>(null);
  useEffect(() => {
    group.current?.querySelector("input")?.focus();
  }, []);
  return (
    <fieldset
      ref={group}
      class="m-0 flex flex-col border-0 p-0 [&_label]:rounded-sm [&_label]:hover:bg-bg-subtle max-md:[&_label]:min-h-11 md:[&_label]:px-1"
    >
      <legend class="sr-only">{label}</legend>
      {options.map((option) => (
        <div key={option.value}>
          <Checkbox
            label={option.label}
            icon={option.icon}
            checked={selected.includes(option.value)}
            onChange={(on): void =>
              onChange(
                on ? [...selected, option.value] : selected.filter((id) => id !== option.value),
              )
            }
          />
        </div>
      ))}
    </fieldset>
  );
}

const box = {
  class: `${popup} w-(--popup-width) border-border-control`,
  ...listPlacement,
} as const;

// Reads like a select, and opens a list of checkboxes: any of those checked.
function MultiChoice({ summary, ...props }: Props): VNode {
  const { label, options, selected } = props;
  const menu = useDisclosure();
  const only = selected.length === 1 ? options.find(({ value }) => value === selected[0]) : null;
  const read = selected.length === 0 ? summary.none : only?.label;
  const shown = read ?? summary.several(selected.length);
  return (
    <FieldShell label={label}>
      {({ id }): VNode => (
        <div ref={menu.root} class="relative">
          <button
            id={id}
            type="button"
            aria-label={`${label}: ${shown}`}
            aria-expanded={menu.open}
            class={`${control} cursor-pointer justify-between text-left`}
            onClick={menu.toggle}
          >
            <span class="truncate">{shown}</span>
            <Icon name="chevron-down" />
          </button>
          {menu.open ? (
            <Popup title={label} onClose={menu.close} box={box}>
              <Choices {...props} />
            </Popup>
          ) : null}
        </div>
      )}
    </FieldShell>
  );
}

export { MultiChoice };
