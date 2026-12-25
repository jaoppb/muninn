// Which of the dialogs of an entry or of a refund is open, and what it reports.
import { useState } from "preact/hooks";
import type { Refund } from "../refunds/requests.ts";
import { type Done, useNotify } from "../use-toasts.ts";
import type { Item } from "./requests.ts";

type Open =
  | { readonly kind: "amend" | "void"; readonly entry: Item; readonly name: string }
  // A new refund of a purchase, or an amended one.
  | {
      readonly kind: "refund";
      readonly expenseId: string;
      readonly name: string;
      readonly refundId?: string | undefined;
    }
  | { readonly kind: "void_refund"; readonly refund: Refund };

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

export { type Open, useDialogs };
