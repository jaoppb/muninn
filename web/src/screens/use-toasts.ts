// The messages of the signed-in screens: one at a time, whoever reports it.
import { createContext } from "preact";
import { useContext, useRef, useState } from "preact/hooks";
import type { MessageKey } from "../i18n/catalogs/all.ts";

type Done = Extract<MessageKey, `${string}_toast` | `${string}_saved`>;

// A success by its key, or the written reason of a failure.
type Said = Done | { readonly failure: string };

interface Toasted {
  readonly message: Said;
  // Tells apart two toasts of the same message, so the second gets its full time.
  readonly count: number;
}

const NotifyContext = createContext<((message: Said) => void) | undefined>(undefined);

function useNotify(): (message: Said) => void {
  const notify = useContext(NotifyContext);
  if (notify === undefined) {
    throw new Error("useNotify needs a NotifyContext");
  }
  return notify;
}

function useToasts() {
  const [toast, setToast] = useState<Toasted>();
  const count = useRef(0);
  const [notify] = useState(() => (message: Said): void => {
    count.current += 1;
    setToast({ message, count: count.current });
  });
  const dismiss = (): void => setToast(undefined);
  return { toast, notify, dismiss };
}

export { type Done, NotifyContext, useNotify, useToasts };
