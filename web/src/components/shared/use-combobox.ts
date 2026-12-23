import type { InputHTMLAttributes } from "preact";
import { useId, useState } from "preact/hooks";
import type { IconKey } from "./icon-catalogue.ts";

interface Named {
  id: string;
  name: string;
  icon?: IconKey | null | undefined;
}

type Choice = { create: false; item: Named } | { create: true; name: string };

const accents = /\p{Diacritic}/gu;
const spaces = /\s+/gu;

// Ignores case, accents and extra spaces: `pao` finds `Pão`.
function folded(text: string): string {
  return text.normalize("NFD").replace(accents, "").replace(spaces, " ").trim().toLocaleLowerCase();
}

// The matching items, then "create" when no item has exactly the typed name.
function choicesFor(items: readonly Named[], query: string, hidden: readonly string[]): Choice[] {
  const wanted = folded(query);
  const matches: Choice[] = items
    .filter((item) => !hidden.includes(item.id) && folded(item.name).includes(wanted))
    .map((item) => ({ create: false, item }));
  const exists = items.some((item) => folded(item.name) === wanted);
  return wanted === "" || exists ? matches : [...matches, { create: true, name: query.trim() }];
}

interface Settings {
  items: readonly Named[];
  // Already chosen, so not offered again.
  hidden?: readonly string[];
  onPick: (choice: Choice) => void;
  // The text left the field without a pick.
  onLeave?: (query: string) => void;
}

interface Combobox {
  query: string;
  setQuery: (query: string) => void;
  open: boolean;
  choices: Choice[];
  active: number;
  listId: string;
  input: InputHTMLAttributes<HTMLInputElement>;
  pick: (choice: Choice) => void;
}

interface State {
  query: string;
  open: boolean;
  active: number;
}

const closed: State = { query: "", open: false, active: 0 };

interface Keys {
  move: (by: number) => void;
  enter: () => boolean;
  cancel: () => boolean;
}

// Each handler says whether it used the key.
function keyHandlers({ move, enter, cancel }: Keys): ReadonlyMap<string, () => boolean> {
  const step = (by: number) => (): boolean => {
    move(by);
    return true;
  };
  return new Map([
    ["ArrowDown", step(1)],
    ["ArrowUp", step(-1)],
    ["Enter", enter],
    ["Escape", cancel],
  ]);
}

// The ARIA combobox pattern with a list popup: the focus stays in the input.
function useCombobox({ items, hidden = [], onPick, onLeave }: Settings): Combobox {
  const [state, setState] = useState(closed);
  const listId = useId();
  const choices = choicesFor(items, state.query, hidden);
  const active = Math.min(state.active, Math.max(choices.length - 1, 0));
  const open = state.open && choices.length > 0;
  const pick = (choice: Choice): void => {
    setState(closed);
    onPick(choice);
  };
  const move = (by: number): void => {
    const next = open ? (active + by + choices.length) % choices.length : 0;
    setState({ ...state, open: true, active: next });
  };
  const keys = keyHandlers({
    move,
    enter: (): boolean => {
      const choice = open ? choices[active] : undefined;
      if (choice !== undefined) {
        pick(choice);
      }
      return choice !== undefined;
    },
    cancel: (): boolean => {
      setState(closed);
      return open;
    },
  });
  return {
    query: state.query,
    setQuery: (query): void => setState({ query, open: true, active: 0 }),
    open,
    choices,
    active,
    listId,
    pick,
    input: {
      role: "combobox",
      autocomplete: "off",
      "aria-autocomplete": "list",
      "aria-expanded": open,
      "aria-controls": listId,
      "aria-activedescendant": open ? `${listId}-${active}` : undefined,
      onClick: () => setState({ ...state, open: true }),
      onKeyDown: (event): void => {
        if (keys.get(event.key)?.() === true) {
          event.preventDefault();
          event.stopPropagation();
        }
      },
      onBlur: (): void => {
        setState(closed);
        onLeave?.(state.query);
      },
    },
  };
}

export type { Choice, Combobox, Named };
export { folded, useCombobox };
