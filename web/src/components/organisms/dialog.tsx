import type { ComponentChildren, VNode } from "preact";
import { useEffect, useId, useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { IconButton } from "../atoms/icon-button.tsx";

function DialogHeader(props: { id: string; title: string; onClose: () => void }): VNode {
  const { t } = useI18n();
  return (
    <div class="flex items-center justify-between gap-3">
      <h2 id={props.id} class="text-title text-text-primary">
        {props.title}
      </h2>
      <IconButton icon="close" label={t("common.close")} onClick={props.onClose} />
    </div>
  );
}

function DialogActions({ children }: { children: ComponentChildren }): VNode {
  // On a sheet the actions share the width, within reach of the thumb.
  return <div class="flex flex-wrap gap-2 *:flex-1 md:justify-end md:*:flex-none">{children}</div>;
}

interface Props {
  title: string;
  // Escape and the close button ask; the caller removes the dialog.
  onClose: () => void;
  children: ComponentChildren;
  // 24px inside the sheet as well, where the frame draws it: the item dialogs.
  roomy?: boolean;
  // 816px from 768px up: the card dialogs, with two columns.
  broad?: boolean;
}

// A sheet on the bottom edge: as tall as its content, never closer than 48px to the top.
const sheet =
  "mx-0 mt-auto mb-0 h-fit max-h-[calc(100dvh-3rem)] w-full max-w-none overflow-y-auto overscroll-contain rounded-t-lg";
const wide = "md:m-auto md:max-h-[90dvh] md:rounded-lg md:border md:p-6";

// A modal from 768px up and a bottom sheet below. It is open while it is rendered.
function Dialog({ title, onClose, children, roomy = false, broad = false }: Props): VNode {
  const dialog = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  useEffect(() => {
    const element = dialog.current;
    const opener = document.activeElement;
    element?.showModal();
    element?.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
    return (): void => {
      element?.close();
      if (opener instanceof HTMLElement) {
        opener.focus();
      }
    };
  }, []);
  return (
    <dialog
      ref={dialog}
      aria-labelledby={titleId}
      class={`motion-enter ${sheet} border-border-default bg-bg-surface ${roomy ? "p-6" : "p-4"} text-text-primary backdrop:bg-overlay ${wide} ${broad ? "md:w-204" : "md:w-120"}`}
      onCancel={(event): void => {
        event.preventDefault();
        onClose();
      }}
    >
      <div class={`flex flex-col ${roomy ? "gap-4" : "gap-3 md:gap-4"}`}>
        <DialogHeader id={titleId} title={title} onClose={onClose} />
        {children}
      </div>
    </dialog>
  );
}

export { Dialog, DialogActions, DialogHeader };
