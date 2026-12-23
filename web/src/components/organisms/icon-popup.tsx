// Holds the picker: a popover beside its button from 768px up, a sheet from the bottom below. A
// modal dialog either way, so no surrounding dialog clips it.
import type { ComponentChildren, RefObject, VNode } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";

// The popover's size from 768px up, and its distance from the button and the window's edge.
const width = 360;
const height = 480;
const gap = 8;

// Beside the button, moved back inside the window when it would leave it.
function place(popup: HTMLElement, anchor: DOMRect): void {
  const top = Math.max(gap, Math.min(anchor.bottom + gap, window.innerHeight - height - gap));
  const left = Math.max(gap, Math.min(anchor.left, window.innerWidth - width - gap));
  popup.style.setProperty("--anchor-top", `${top}px`);
  popup.style.setProperty("--anchor-left", `${left}px`);
}

interface Props {
  label: string;
  anchor: RefObject<HTMLElement | null>;
  onClose: () => void;
  children: ComponentChildren;
}

function usePopup(anchor: RefObject<HTMLElement | null>, onClose: () => void) {
  const popup = useRef<HTMLDialogElement>(null);
  const close = useRef(onClose);
  close.current = onClose;
  useLayoutEffect(() => {
    const element = popup.current;
    const button = anchor.current;
    if (element === null || button === null) {
      return;
    }
    const follow = (): void => place(element, button.getBoundingClientRect());
    follow();
    // A press on the backdrop reaches the dialog itself; Escape arrives as `cancel`.
    const outside = (event: Event): void => {
      if (event.target === element) {
        close.current();
      }
    };
    element.addEventListener("click", outside);
    element.showModal();
    element.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
    window.addEventListener("resize", follow);
    return (): void => {
      window.removeEventListener("resize", follow);
      element.removeEventListener("click", outside);
      element.close();
      button.focus();
    };
  }, [anchor]);
  return popup;
}

function IconPopup({ label, anchor, onClose, children }: Props): VNode {
  const popup = usePopup(anchor, onClose);
  return (
    <dialog
      ref={popup}
      aria-label={label}
      class="motion-enter fixed inset-x-0 top-auto bottom-0 m-0 h-160 max-h-[85dvh] w-full max-w-none border-border-default border-t bg-bg-surface p-0 text-text-primary backdrop:bg-overlay md:top-(--anchor-top) md:right-auto md:bottom-auto md:left-(--anchor-left) md:h-120 md:max-h-[calc(100dvh-1rem)] md:w-90 md:rounded-lg md:border md:backdrop:bg-transparent"
      onCancel={(event): void => {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }}
    >
      <div class="flex h-full flex-col p-6 md:p-3">{children}</div>
    </dialog>
  );
}

export { IconPopup };
