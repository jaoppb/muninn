// The ARIA select-only combobox: the focus stays on the button, the arrows move in the list.
import { useId, useState } from "preact/hooks";

interface Settings {
  values: readonly string[];
  value: string;
  onPick: (value: string) => void;
}

interface Listbox {
  open: boolean;
  active: number;
  listId: string;
  toggle: () => void;
  close: () => void;
  pick: (value: string) => void;
  onKeyDown: (event: KeyboardEvent) => void;
}

type Step = (active: number, count: number) => number;

const steps: ReadonlyMap<string, Step> = new Map<string, Step>([
  ["ArrowDown", (active, count) => Math.min(active + 1, count - 1)],
  ["ArrowUp", (active) => Math.max(active - 1, 0)],
  ["Home", () => 0],
  ["End", (_, count) => count - 1],
]);

const choosing: ReadonlySet<string> = new Set(["Enter", " "]);

function useListbox({ values, value, onPick }: Settings): Listbox {
  // The highlighted option, or `undefined` while the list is closed.
  const [shown, setShown] = useState<number>();
  const listId = useId();
  const open = shown !== undefined;
  const active = Math.min(shown ?? 0, Math.max(values.length - 1, 0));
  const chosen = Math.max(values.indexOf(value), 0);
  const close = (): void => setShown(undefined);
  const pick = (next: string): void => {
    close();
    onPick(next);
  };
  const used = (key: string): boolean => {
    const step = steps.get(key);
    if (step !== undefined) {
      setShown(open ? step(active, values.length) : chosen);
      return true;
    }
    if (!open) {
      return false;
    }
    if (choosing.has(key)) {
      const found = values[active];
      if (found !== undefined) {
        pick(found);
      }
      return true;
    }
    if (key === "Escape") {
      close();
      return true;
    }
    return false;
  };
  return {
    open,
    active,
    listId,
    close,
    pick,
    toggle: (): void => setShown(open ? undefined : chosen),
    onKeyDown: (event): void => {
      // A used key goes no further: Escape leaves the dialog open, Enter does not send the form.
      if (used(event.key)) {
        event.preventDefault();
        event.stopPropagation();
      }
    },
  };
}

export { type Listbox, useListbox };
