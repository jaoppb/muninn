import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Checkbox } from "../atoms/checkbox.tsx";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { ListSearch, NoResults } from "../molecules/list-search.tsx";
import { control, floating } from "../shared/classes.ts";
import { isLong, matching } from "../shared/option-search.ts";
import { listPlacement } from "../shared/place.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import { useNarrow } from "../shared/use-narrow.ts";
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

type ChoicesProps = Omit<Props, "summary"> & {
  // The search field has the focus instead of the first option.
  searched: boolean;
};

function Choices({ label, options, selected, onChange, searched }: ChoicesProps): VNode {
  const group = useRef<HTMLFieldSetElement>(null);
  const skipped = useRef(searched);
  useEffect(() => {
    if (!skipped.current) {
      group.current?.querySelector("input")?.focus();
    }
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
  ...listPlacement,
  class: `${floating} w-(--popup-width) rounded-md border border-border-control bg-bg-surface`,
} as const;

// A long list is searched, and takes more height for the field on top.
const searchedBox = { ...box, cap: 320 } as const;

// What the popup holds. The search starts empty each time it opens.
function Panel(props: Omit<Props, "summary">): VNode {
  const narrow = useNarrow();
  const [query, setQuery] = useState("");
  const long = isLong(props.options);
  const found = long ? matching(props.options, query) : props.options;
  return (
    <>
      {long ? (
        <div class={`sticky top-0 z-10 bg-bg-surface ${narrow ? "pb-2" : "px-2 pt-2"}`}>
          <ListSearch
            value={query}
            onSearch={setQuery}
            focused={!narrow}
            // Enter would send the form around the list.
            input={{
              onKeyDown: (event): void => {
                if (event.key === "Enter") {
                  event.preventDefault();
                }
              },
            }}
          />
        </div>
      ) : null}
      <div class={narrow ? "" : "p-1"}>
        <Choices {...props} options={found} searched={long && !narrow} />
      </div>
      {long ? <NoResults shown={found.length === 0} /> : null}
    </>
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
          {menu.open ? (
            <Popup title={label} onClose={menu.close} box={isLong(options) ? searchedBox : box}>
              <Panel {...props} />
            </Popup>
          ) : null}
        </div>
      )}
    </FieldShell>
  );
}

export { MultiChoice };
