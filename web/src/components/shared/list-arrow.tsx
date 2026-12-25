// The arrow of a search field: opens and closes its list without taking the focus or the text.
import type { VNode } from "preact";
import { Icon } from "../atoms/icon.tsx";
import type { Combobox } from "./use-combobox.ts";

interface Props {
  combobox: Combobox;
  disabled: boolean;
}

// For the pointer alone: the keyboard opens with the arrow keys, and the input already says
// whether the list is open.
function ListArrow({ combobox, disabled }: Props): VNode {
  return (
    <button
      type="button"
      aria-hidden="true"
      tabIndex={-1}
      disabled={disabled}
      class="-mr-3 flex shrink-0 cursor-pointer items-center self-stretch px-3 disabled:cursor-default"
      onMouseDown={(event): void => event.preventDefault()}
      onClick={(event): void => {
        event.currentTarget.parentElement?.querySelector("input")?.focus();
        combobox.toggle();
      }}
    >
      <Icon name="chevron-down" />
    </button>
  );
}

export { ListArrow };
