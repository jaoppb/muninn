import type { RefObject } from "preact";
import { useCallback, useEffect, useRef, useState } from "preact/hooks";

interface Disclosure {
  open: boolean;
  // Wraps the trigger and the popup.
  root: RefObject<HTMLDivElement | null>;
  toggle: () => void;
  // Closes and gives the focus back to what had it when the popup opened.
  close: () => void;
}

// A popup that closes on Escape, on a press outside and when the focus leaves it.
function useDisclosure(): Disclosure {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  const close = useCallback((): void => {
    setOpen(false);
    // A button scrolled out of sight stays there.
    opener.current?.focus({ preventScroll: true });
  }, []);
  useEffect(() => {
    const element = root.current;
    if (!open || element === null) {
      return;
    }
    const outside = (event: Event): void => {
      if (event.target instanceof Node && !element.contains(event.target)) {
        setOpen(false);
      }
    };
    const pressed = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        // Also keeps a surrounding dialog open.
        event.preventDefault();
        event.stopPropagation();
        close();
      }
    };
    const left = (event: FocusEvent): void => {
      if (event.relatedTarget instanceof Node && !element.contains(event.relatedTarget)) {
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", outside);
    element.addEventListener("keydown", pressed);
    element.addEventListener("focusout", left);
    return (): void => {
      document.removeEventListener("pointerdown", outside);
      element.removeEventListener("keydown", pressed);
      element.removeEventListener("focusout", left);
    };
  }, [open, close]);
  const toggle = (): void => {
    if (!open && document.activeElement instanceof HTMLElement) {
      opener.current = document.activeElement;
    }
    setOpen(!open);
  };
  return { open, root, toggle, close };
}

export type { Disclosure };
export { useDisclosure };
