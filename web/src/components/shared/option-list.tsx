import type { VNode } from "preact";
import { useRef } from "preact/hooks";
import { Icon } from "../atoms/icon.tsx";
import { optionState, popup } from "./classes.ts";
import { listPlacement } from "./place.ts";
import type { Choice, Combobox, Named } from "./use-combobox.ts";
import { useInSight } from "./use-in-sight.ts";
import { usePopover } from "./use-popover.ts";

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
  const list = useRef<HTMLDivElement>(null);
  usePopover(list, {
    ...listPlacement,
    open: open && !combobox.failed,
    onHidden: combobox.close,
  });
  useInSight(list, active, open);
  // The failed search draws its own popup, under the same id.
  if (open && combobox.failed) {
    return null;
  }
  return (
    <div
      ref={list}
      popover="manual"
      id={listId}
      role="listbox"
      aria-label={label}
      tabIndex={-1}
      hidden={!open}
      class={`${popup} w-(--popup-width) border-border-default`}
      // Keeps the focus in the input while the list is scrolled.
      onMouseDown={(event): void => event.preventDefault()}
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
              class={`flex w-full cursor-pointer items-center gap-2 rounded-sm p-2 text-left text-body ${choice.create ? "text-accent-text" : "text-text-primary"} ${optionState(index === active)}`}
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
