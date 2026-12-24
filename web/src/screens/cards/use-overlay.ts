// Which dialog of the Cards page is open and what it reports.
import { useState } from "preact/hooks";
import { type Done, useNotify } from "../use-toasts.ts";

type Open =
  { readonly kind: "add" } | { readonly kind: "edit" | "archive"; readonly cardId: string };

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

export { type Open, useOverlay };
