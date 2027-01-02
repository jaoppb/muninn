// The state and the keys of a select. The focus is on the button, on the search field of a long list
// or on the list in a sheet, and the arrows move the highlight from any of them.
import type { RefObject } from "preact";
import { useId, useRef, useState } from "preact/hooks";
import type { Option } from "../types.ts";
import { isLong, matching } from "./option-search.ts";
import { type Disclosure, useDisclosure } from "./use-dismiss.ts";
import { type TypeAhead, useTypeAhead } from "./use-type-ahead.ts";

interface Settings {
  options: readonly Option[];
  value: string;
  onPick: (value: string) => void;
}

// Where the key was pressed.
type Where = "button" | "list" | "search";

interface Reach {
  query: string;
  // The highlighted option; `undefined` is the chosen one.
  cursor: number | undefined;
  // The highlight shows once the keyboard is in use.
  keyed: boolean;
}

interface SelectState extends Reach {
  open: boolean;
  root: Disclosure["root"];
  button: RefObject<HTMLButtonElement | null>;
  listId: string;
  long: boolean;
  // The options that match the search.
  shown: readonly Option[];
  active: number;
  toggle: (keyed: boolean) => void;
  // Gives the focus back to the button.
  close: () => void;
  pick: (value: string) => void;
  search: (query: string) => void;
  onKeyDown: (event: KeyboardEvent, where: Where) => void;
}

type Step = (active: number, count: number) => number;

const steps: ReadonlyMap<string, Step> = new Map<string, Step>([
  ["ArrowDown", (active, count) => Math.max(Math.min(active + 1, count - 1), 0)],
  ["ArrowUp", (active) => Math.max(active - 1, 0)],
  ["Home", () => 0],
  ["End", (_, count) => Math.max(count - 1, 0)],
]);

const closed: Reach = { query: "", cursor: undefined, keyed: false };

interface Keys {
  select: Omit<SelectState, "onKeyDown">;
  reach: (reach: Reach) => void;
  ahead: TypeAhead;
}

// A character: it searches a long list and jumps in a short one.
function typed({ select, reach, ahead }: Keys, event: KeyboardEvent): boolean {
  const { key, ctrlKey, metaKey, altKey } = event;
  const { open, long, query, shown, active } = select;
  if (key.length !== 1 || ctrlKey || metaKey || altKey || !(open || key !== " ")) {
    return false;
  }
  if (!open) {
    select.toggle(true);
  }
  if (long) {
    reach({ query: open ? query + key : key, cursor: 0, keyed: true });
    return true;
  }
  // A list the character opens is read from its top.
  const found = ahead.seek(key, shown, open ? active : -1);
  reach({ query: "", cursor: found ?? (open ? active : undefined), keyed: true });
  return true;
}

// Whether the key did something here; one that did goes no further.
function used(keys: Keys, event: KeyboardEvent, where: Where): boolean {
  const { select, reach, ahead } = keys;
  const { key } = event;
  const { open, query, shown, active } = select;
  // In a search field, Home and End move in the text.
  const step = where === "search" && (key === "Home" || key === "End") ? undefined : steps.get(key);
  if (step !== undefined) {
    if (!open) {
      select.toggle(true);
      return true;
    }
    reach({ query, cursor: step(active, shown.length), keyed: true });
    return true;
  }
  if (open && key === "Escape") {
    select.close();
    return true;
  }
  if (open && (key === "Enter" || (key === " " && where !== "search" && !ahead.typing()))) {
    const found = shown[active];
    if (found !== undefined) {
      select.pick(found.value);
    }
    return true;
  }
  return where !== "search" && typed(keys, event);
}

function useSelect({ options, value, onPick }: Settings): SelectState {
  const menu = useDisclosure();
  const button = useRef<HTMLButtonElement>(null);
  const listId = useId();
  const ahead = useTypeAhead();
  const [at, reach] = useState<Reach>(closed);
  const long = isLong(options);
  const shown = long ? matching(options, at.query) : options;
  const chosen = shown.findIndex((option) => option.value === value);
  const active = Math.min(at.cursor ?? Math.max(chosen, 0), Math.max(shown.length - 1, 0));
  const close = (): void => {
    menu.close();
    button.current?.focus({ preventScroll: true });
  };
  const select = {
    ...at,
    open: menu.open,
    root: menu.root,
    button,
    listId,
    long,
    shown,
    active,
    close,
    toggle: (keyed: boolean): void => {
      reach({ ...closed, keyed });
      menu.toggle();
    },
    pick: (next: string): void => {
      close();
      onPick(next);
    },
    search: (query: string): void =>
      reach({ query, cursor: query === "" ? undefined : 0, keyed: true }),
  };
  return {
    ...select,
    onKeyDown: (event, where): void => {
      if (event.isComposing) {
        return;
      }
      // Tab goes on from the button, without picking.
      if (event.key === "Tab") {
        if (menu.open) {
          close();
        }
        return;
      }
      if (used({ select, reach, ahead }, event, where)) {
        event.preventDefault();
        event.stopPropagation();
      }
    },
  };
}

export { type SelectState, useSelect };
