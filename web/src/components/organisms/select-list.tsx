// What a select opens: a popover from 768px up, a sheet below, with a search field when long.
import type { ComponentChildren, VNode } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { Icon } from "../atoms/icon.tsx";
import { ListSearch, NoResults } from "../molecules/list-search.tsx";
import { floating, optionState } from "../shared/classes.ts";
import { listPlacement } from "../shared/place.ts";
import { useInSight } from "../shared/use-in-sight.ts";
import type { SelectState } from "../shared/use-select.ts";
import type { Option } from "../types.ts";
import { Popup } from "./popup.tsx";

interface Props {
  label: string;
  value: string;
  // The heading over the options.
  group?: string | undefined;
  select: SelectState;
  narrow: boolean;
}

// A searched list is taller, for the field on top of it.
const searchedCap = 320;

// The chosen option keeps a fill, and the highlight shows once the keyboard is in use.
function state(highlighted: boolean, chosen: boolean): string {
  if (highlighted) {
    return optionState(true);
  }
  return chosen ? "bg-bg-subtle hover:bg-bg-subtle" : optionState(false);
}

function Content({ option }: { option: Option }): VNode {
  return option.code === undefined ? (
    <>
      {option.icon}
      {option.label}
    </>
  ) : (
    <>
      <span class="font-semibold">{option.code}</span>{" "}
      <span class="ml-1 text-text-secondary">{option.label}</span>
    </>
  );
}

function Options({ value, group, select }: Props): VNode {
  const { shown, active, keyed, listId, pick } = select;
  return (
    <>
      {group === undefined ? null : (
        <p aria-hidden="true" class="p-2 text-label text-text-secondary">
          {group}
        </p>
      )}
      {shown.map((option, index) => (
        <button
          type="button"
          key={option.value}
          id={`${listId}-${index}`}
          role="option"
          tabIndex={-1}
          aria-selected={option.value === value}
          class={`flex min-h-11 w-full shrink-0 scroll-mt-16 cursor-pointer items-center gap-2 rounded-sm p-2 text-left text-body text-text-primary ${state(keyed && index === active, option.value === value)}`}
          onClick={(): void => pick(option.value)}
        >
          <Content option={option} />
          {option.value === value ? (
            <span data-check="true" class="ml-auto inline-flex">
              <Icon name="check" />
            </span>
          ) : null}
        </button>
      ))}
    </>
  );
}

const activeId = ({ listId, shown, active }: SelectState): string | undefined =>
  shown.length === 0 ? undefined : `${listId}-${active}`;

// In a sheet the button is out of reach: the list takes the focus and the keys.
function Listbox(props: Props): VNode {
  const { label, select, narrow } = props;
  const list = useRef<HTMLDivElement>(null);
  // A dialog scrolls, and would leave the lower options out of sight.
  useInSight(list, select.active, true);
  const sheetKeys = {
    tabIndex: 0,
    "aria-activedescendant": activeId(select),
    "data-initial-focus": true,
    onKeyDown: (event: KeyboardEvent): void => select.onKeyDown(event, "list"),
  };
  return (
    <div
      ref={list}
      id={select.listId}
      role="listbox"
      aria-label={label}
      {...(narrow ? sheetKeys : { tabIndex: -1 })}
      class={`flex flex-col rounded-sm focus-visible:outline-2 focus-visible:outline-accent-graphic ${narrow ? "" : "p-2"}`}
    >
      <Options {...props} />
    </div>
  );
}

function Search({ select, narrow }: Props): VNode {
  return (
    <div class={`sticky top-0 z-10 bg-bg-surface ${narrow ? "pb-2" : "px-2 pt-2"}`}>
      <ListSearch
        value={select.query}
        onSearch={select.search}
        focused={!narrow}
        input={{
          role: "combobox",
          "aria-expanded": true,
          "aria-controls": select.listId,
          "aria-autocomplete": "list",
          "aria-activedescendant": activeId(select),
          onKeyDown: (event): void => select.onKeyDown(event, "search"),
        }}
      />
    </div>
  );
}

function keepFocus(event: Event): void {
  if (!(event.target instanceof HTMLInputElement)) {
    event.preventDefault();
  }
}

// A press in the list keeps the focus where it is: a surrounding dialog would take it otherwise.
// It is no control of its own, so the listener is not one of its attributes.
function KeepsFocus({ children }: { children: ComponentChildren }): VNode {
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = box.current;
    element?.addEventListener("mousedown", keepFocus);
    return (): void => element?.removeEventListener("mousedown", keepFocus);
  }, []);
  return <div ref={box}>{children}</div>;
}

function SelectList(props: Props): VNode {
  const { label, select } = props;
  const box = {
    ...listPlacement,
    class: `${floating} w-(--popup-width) rounded-md border border-border-default bg-bg-surface`,
    ...(select.long ? { cap: searchedCap } : {}),
  };
  return (
    <Popup title={label} onClose={select.close} box={box}>
      <KeepsFocus>
        {select.long ? <Search {...props} /> : null}
        <Listbox {...props} />
        {select.long ? <NoResults shown={select.shown.length === 0} /> : null}
      </KeepsFocus>
    </Popup>
  );
}

export { SelectList };
