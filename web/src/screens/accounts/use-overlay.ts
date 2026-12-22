// Which dialog is open and which toast is shown.
import { useRef, useState } from "preact/hooks";
import type { Account } from "./requests.ts";

type Open =
  { readonly kind: "open" } | { readonly kind: "rename" | "archive"; readonly accountId: string };

// What the list asks for.
interface Choices {
  readonly onOpen: () => void;
  readonly onRename: (account: Account) => void;
  readonly onArchive: (account: Account) => void;
}

type Done = "account.opened_toast" | "account.renamed_toast" | "account.archived_toast";

interface Toasted {
  readonly message: Done;
  // Tells apart two toasts of the same message, so the second gets its full time.
  readonly count: number;
}

function useOverlay() {
  const [dialog, setDialog] = useState<Open>();
  const [toast, setToast] = useState<Toasted>();
  const count = useRef(0);
  // An answer may arrive after its dialog was closed, and another opened.
  const finish = (from: Open, message: Done): void => {
    setDialog((shown) => (shown === from ? undefined : shown));
    count.current += 1;
    setToast({ message, count: count.current });
  };
  const close = (): void => setDialog(undefined);
  const dismiss = (): void => setToast(undefined);
  return { dialog, setDialog, close, toast, dismiss, finish };
}

export { type Choices, type Open, useOverlay };
