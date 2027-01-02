// What the entry dialog is opened with, known before the dialog itself has arrived.
import type { ComponentChildren } from "preact";
import type { Kind } from "./draft.ts";
import type { Amending } from "./use-amend.ts";

interface EntryDialogProps {
  readonly onClose: () => void;
  // Balances may have moved.
  readonly onChanged: () => void;
  // Shown inside the dialog, which is the only part of the page that is not inert.
  readonly toasts?: ComponentChildren;
  // The entry to amend; a new one is added without it.
  readonly amend?: Amending;
  // The kind a new entry starts on.
  readonly start?: Kind;
}

export type { EntryDialogProps };
