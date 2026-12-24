import type { VNode } from "preact";
import { Icon } from "../atoms/icon.tsx";
import { popup } from "./classes.ts";
import type { Choice, Combobox, Named } from "./use-combobox.ts";

interface Props {
  combobox: Combobox;
  label: string;
  createLabel: (name: string) => string;
  leading?: (item: Named) => VNode;
}

function keyOf(choice: Choice): string {
  return choice.create ? "create" : choice.item.id;
}

function OptionList({ combobox, label, createLabel, leading }: Props): VNode | null {
  const { choices, active, listId, open } = combobox;
  // The failed search draws its own popup, under the same id.
  if (open && combobox.failed) {
    return null;
  }
  return (
    <div
      id={listId}
      role="listbox"
      aria-label={label}
      tabIndex={-1}
      hidden={!open}
      class={`${popup} top-full right-0 left-0 mt-1 max-h-60 overflow-y-auto border-border-default`}
    >
      {open
        ? choices.map((choice, index) => (
            <button
              type="button"
              key={keyOf(choice)}
              id={`${listId}-${index}`}
              role="option"
              tabIndex={-1}
              aria-selected={index === active}
              class={`flex w-full cursor-pointer items-center gap-2 rounded-sm p-2 text-left text-body ${choice.create ? "text-accent-text" : "text-text-primary"} ${index === active ? "bg-accent-subtle outline-2 -outline-offset-2 outline-accent-graphic" : ""}`}
              // Keeps the focus in the input, so the pick happens before it blurs.
              onMouseDown={(event): void => event.preventDefault()}
              onClick={(): void => combobox.pick(choice)}
            >
              {choice.create ? <Icon name="plus" /> : leading?.(choice.item)}
              {choice.create ? createLabel(choice.name) : choice.item.name}
            </button>
          ))
        : null}
    </div>
  );
}

export { OptionList };
