// The Figma `Tooltip`: a line beside what is hovered or has the keyboard focus. It only repeats
// what a screen reader already hears, so it is hidden from one.
import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { usePopover } from "../shared/use-popover.ts";

// Escape closes it, and only it: a dialog around stays open.
function useEscape(open: boolean, close: () => void): void {
  useEffect(() => {
    if (!open) {
      return;
    }
    const pressed = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        close();
      }
    };
    document.addEventListener("keydown", pressed, true);
    return (): void => document.removeEventListener("keydown", pressed, true);
  }, [open, close]);
}

function useTooltip(text: string | undefined) {
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [dismissed, setDismissed] = useState(false);
  const [dismiss] = useState(() => (): void => setDismissed(true));
  const open = text !== undefined && (hovered || focused) && !dismissed;
  useEscape(open, dismiss);
  const show = (set: (on: boolean) => void): void => {
    set(true);
    setDismissed(false);
  };
  return {
    open,
    dismiss,
    // A touch hovers nothing.
    onPointerEnter: (event: PointerEvent): void => {
      if (event.pointerType !== "touch") {
        show(setHovered);
      }
    },
    onPointerLeave: (): void => setHovered(false),
    onFocusIn: (event: FocusEvent): void => {
      if (event.target instanceof Element && event.target.matches(":focus-visible")) {
        show(setFocused);
      }
    },
    onFocusOut: (): void => setFocused(false),
  };
}

function Tooltip({ text, children }: { text: string | undefined; children: ComponentChildren }) {
  const { open, dismiss, ...handlers } = useTooltip(text);
  const popup = useRef<HTMLDivElement>(null);
  usePopover(popup, { open, align: "start", fit: "move", onHidden: dismiss });
  return (
    <div {...handlers}>
      {children}
      {text === undefined ? null : (
        // The strips above and below carry the pointer over the gap, so the tooltip stays.
        <div
          ref={popup}
          popover="manual"
          aria-hidden="true"
          class="fixed inset-auto top-(--popup-top) left-(--popup-left) m-0 overflow-visible border-0 bg-transparent p-0 before:absolute before:inset-x-0 before:-top-1 before:h-1 after:absolute after:inset-x-0 after:-bottom-1 after:h-1"
        >
          <p class="rounded-sm bg-bg-inverse px-2 py-1 text-label text-text-inverse">{text}</p>
        </div>
      )}
    </div>
  );
}

export { Tooltip };
