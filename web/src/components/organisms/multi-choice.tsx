import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { Checkbox } from "../atoms/checkbox.tsx";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { control, popup } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import type { Option } from "../types.ts";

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
      class={`${popup} top-full right-0 left-0 m-0 mt-1 flex max-h-60 flex-col overflow-y-auto border-border-control px-2`}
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
          {menu.open ? <Choices {...props} /> : null}
        </div>
      )}
    </FieldShell>
  );
}

export { MultiChoice };
