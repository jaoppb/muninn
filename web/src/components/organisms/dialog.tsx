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
  return <div class="flex flex-wrap justify-end gap-2">{children}</div>;
}

interface Props {
  title: string;
  // Escape and the close button ask; the caller removes the dialog.
  onClose: () => void;
  children: ComponentChildren;
}

// A modal from 768px up and a full-screen sheet below. It is open while it is rendered.
function Dialog({ title, onClose, children }: Props): VNode {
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
      class="motion-enter m-0 h-dvh max-h-none w-full max-w-none overflow-y-auto border-border-default bg-bg-surface p-6 text-text-primary backdrop:bg-overlay md:m-auto md:h-fit md:max-h-[90dvh] md:w-120 md:rounded-lg md:border"
      onCancel={(event): void => {
        event.preventDefault();
        onClose();
      }}
    >
      <div class="flex flex-col gap-4">
        <DialogHeader id={titleId} title={title} onClose={onClose} />
        {children}
      </div>
    </dialog>
  );
}

export { Dialog, DialogActions, DialogHeader };
