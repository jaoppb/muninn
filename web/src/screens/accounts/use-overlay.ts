// Which dialog is open and what it reports.
import { useState } from "preact/hooks";
import { type Done, useNotify } from "../use-toasts.ts";
import type { Account } from "./requests.ts";

type Open =
  { readonly kind: "open" } | { readonly kind: "rename" | "archive"; readonly accountId: string };

// What the list asks for.
interface Choices {
  readonly onOpen: () => void;
  readonly onRename: (account: Account) => void;
  readonly onArchive: (account: Account) => void;
}

function useOverlay() {
  const [dialog, setDialog] = useState<Open>();
  // Counts what was done, so the page can tell that something was.
  const [done, setDone] = useState(0);
  const notify = useNotify();
  // An answer may arrive after its dialog was closed, and another opened.
  const finish = (from: Open, message: Done): void => {
    setDialog((shown) => (shown === from ? undefined : shown));
    setDone((count) => count + 1);
    notify(message);
  };
  const close = (): void => setDialog(undefined);
  return { dialog, setDialog, close, done, finish };
}

export { type Choices, type Open, useOverlay };
