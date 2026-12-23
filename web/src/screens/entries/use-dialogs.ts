// Which of the amend and void dialogs is open, and what it reports.
import { useState } from "preact/hooks";
import { type Done, useNotify } from "../use-toasts.ts";
import type { Entry } from "./requests.ts";

interface Open {
  readonly kind: "amend" | "void";
  readonly entry: Entry;
  readonly name: string;
}

// `changed` counts what closed a dialog, so the page can tell that something did.
function useDialogs() {
  const [open, setOpen] = useState<Open>();
  const [done, setDone] = useState(0);
  const notify = useNotify();
  const close = (): void => setOpen(undefined);
  // An answer may arrive after its dialog was closed, and another opened.
  const finish = (from: Open, message?: Done): void => {
    setOpen((shown) => (shown === from ? undefined : shown));
    setDone((count) => count + 1);
    if (message !== undefined) {
      notify(message);
    }
  };
  return { open, setOpen, close, finish, done };
}

export { useDialogs };
