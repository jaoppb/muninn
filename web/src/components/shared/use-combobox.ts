import type { InputHTMLAttributes } from "preact";
import { useId, useState } from "preact/hooks";
import type { ColorKey } from "./color-catalogue.ts";
import type { IconKey } from "./icon-catalogue.ts";

interface Named {
  id: string;
  name: string;
  // As the API answers it.
  look?: { icon: IconKey | null; color: ColorKey | null } | undefined;
}

type Choice = { create: false; item: Named } | { create: true; name: string };

const accents = /\p{Diacritic}/gu;
const spaces = /\s+/gu;

// Ignores case, accents and extra spaces: `pao` finds `Pão`.
function folded(text: string): string {
  return text.normalize("NFD").replace(accents, "").replace(spaces, " ").trim().toLocaleLowerCase();
}

// Where the items come from when the caller searches them for the typed text.
interface Search {
  readonly onQuery: (query: string) => void;
  // The items are the answer for the typed text.
  readonly settled: boolean;
  // Why they could not be searched, and the way to ask again.
  readonly failure?: string | undefined;
  readonly retry: () => void;
  // The item called exactly `name`, asked for when the answer has not arrived.
  readonly find: (name: string) => Promise<Named | undefined>;
}

interface Offer {
  items: readonly Named[];
  hidden: readonly string[];
  search?: Search | undefined;
}

// The matching items, then "create" when no item has exactly the typed name.
function choicesFor(query: string, { items, hidden, search }: Offer): Choice[] {
  if (search?.failure !== undefined) {
    return [];
  }
  const wanted = folded(query);
  // What the server answered is shown as it is: it did the matching.
  const answered = search?.settled === true;
  const matches: Choice[] = items
    .filter((item) => !hidden.includes(item.id))
    .filter((item) => answered || folded(item.name).includes(wanted))
    .map((item) => ({ create: false, item }));
  const exists = items.some((item) => folded(item.name) === wanted);
  const unknown = search !== undefined && !answered;
  return wanted === "" || exists || unknown
    ? matches
    : [...matches, { create: true, name: query.trim() }];
}

interface Settings {
  items: readonly Named[];
  // Already chosen, so not offered again.
  hidden?: readonly string[];
  search?: Search | undefined;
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
  // The search failed: the popup says so and offers to ask again.
  failed: boolean;
  listId: string;
  input: InputHTMLAttributes<HTMLInputElement>;
  pick: (choice: Choice) => void;
  close: () => void;
  // Opens the list or closes it, keeping the text.
  toggle: () => void;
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

interface Popup {
  keys: ReadonlyMap<string, () => boolean>;
  open: boolean;
  listId: string;
  // The highlighted option.
  current: number | string;
}

interface Events {
  click: () => void;
  blur: () => void;
}

function inputProps(
  { keys, open, listId, current }: Popup,
  { click, blur }: Events,
): InputHTMLAttributes<HTMLInputElement> {
  return {
    role: "combobox",
    autocomplete: "off",
    "aria-autocomplete": "list",
    "aria-expanded": open,
    "aria-controls": listId,
    "aria-activedescendant": open ? `${listId}-${current}` : undefined,
    onClick: click,
    onKeyDown: (event): void => {
      if (keys.get(event.key)?.() === true) {
        event.preventDefault();
        event.stopPropagation();
      }
    },
    onBlur: blur,
  };
}

// The ARIA combobox pattern with a list popup: the focus stays in the input.
function useCombobox(settings: Settings): Combobox {
  const { items, hidden = [], search, onPick, onLeave } = settings;
  const [state, setState] = useState(closed);
  const listId = useId();
  const choices = choicesFor(state.query, { items, hidden, search });
  const failed = search?.failure !== undefined;
  const active = Math.min(state.active, Math.max(choices.length - 1, 0));
  const open = state.open && (choices.length > 0 || failed);
  // The text is the caller's to search for.
  const close = (): void => {
    setState(closed);
    search?.onQuery("");
  };
  const pick = (choice: Choice): void => {
    close();
    onPick(choice);
  };
  const move = (by: number): void => {
    const next = open ? (active + by + choices.length) % choices.length : 0;
    setState({ ...state, open: true, active: next });
  };
  const keys = keyHandlers({
    move,
    enter: (): boolean => {
      if (open && failed) {
        search?.retry();
        return true;
      }
      const choice = open ? choices[active] : undefined;
      if (choice !== undefined) {
        pick(choice);
      }
      return choice !== undefined;
    },
    cancel: (): boolean => {
      close();
      return open;
    },
  });
  return {
    query: state.query,
    setQuery: (query): void => {
      setState({ query, open: true, active: 0 });
      search?.onQuery(query);
    },
    open,
    choices,
    active,
    failed,
    listId,
    pick,
    close,
    toggle: (): void => setState({ ...state, open: !open }),
    input: inputProps(
      { keys, open, listId, current: failed ? "retry" : active },
      {
        click: () => setState({ ...state, open: true }),
        blur: (): void => {
          close();
          onLeave?.(state.query);
        },
      },
    ),
  };
}

export type { Choice, Combobox, Named, Search };
export { folded, useCombobox };
