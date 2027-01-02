// What a button opens: laid over everything from 768px up, a bottom sheet below. Its parent is
// the button's box, which also dismisses it.
import type { ComponentChildren, VNode } from "preact";
import { useId, useLayoutEffect, useRef } from "preact/hooks";
import { sheet } from "../shared/classes.ts";
import { useNarrow } from "../shared/use-narrow.ts";
import { type Popover, usePopover } from "../shared/use-popover.ts";
import { DialogHeader } from "./dialog.tsx";

interface Props {
  // Names the sheet, and the popup when it is a `dialog`.
  title: string;
  // Gives the focus back to the button.
  onClose: () => void;
  // The box from 768px up: how it looks, where it goes and whether it is a dialog.
  box: Pick<Popover, "align" | "fit" | "match" | "cap"> & { class: string; dialog?: boolean };
  children: ComponentChildren;
}

function useModal(onClose: () => void) {
  const modal = useRef<HTMLDialogElement>(null);
  const close = useRef(onClose);
  close.current = onClose;
  useLayoutEffect(() => {
    const element = modal.current;
    const opener = document.activeElement;
    if (element === null) {
      return;
    }
    // A press on the backdrop reaches the dialog itself.
    const outside = (event: Event): void => {
      if (event.target === element) {
        close.current();
      }
    };
    element.addEventListener("click", outside);
    element.showModal();
    // A long list would otherwise scroll the title of the sheet out of sight.
    element.querySelector<HTMLElement>("[data-initial-focus]")?.focus({ preventScroll: true });
    return (): void => {
      element.removeEventListener("click", outside);
      element.close();
      if (opener instanceof HTMLElement) {
        opener.focus({ preventScroll: true });
      }
    };
  }, []);
  return modal;
}

function Sheet({ title, onClose, children }: Omit<Props, "box">): VNode {
  const modal = useModal(onClose);
  const titleId = useId();
  return (
    <dialog
      ref={modal}
      aria-labelledby={titleId}
      class={`motion-enter ${sheet} border-0 bg-bg-surface p-0 text-text-primary backdrop:bg-overlay`}
      onCancel={(event): void => {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }}
    >
      <div class="flex flex-col gap-3 p-4">
        <DialogHeader id={titleId} title={title} onClose={onClose} />
        {children}
      </div>
    </dialog>
  );
}

function Floating({ title, onClose, box, children }: Props): VNode {
  const floating = useRef<HTMLDivElement>(null);
  usePopover(floating, { ...box, open: true, onHidden: onClose });
  return (
    <div
      ref={floating}
      popover="manual"
      class={box.class}
      {...(box.dialog === true ? { role: "dialog", "aria-label": title } : {})}
    >
      {children}
    </div>
  );
}

function Popup(props: Props): VNode {
  const narrow = useNarrow();
  return narrow ? <Sheet {...props} /> : <Floating {...props} />;
}

export { Popup };
