// What sign-in and sign-up share: one submission at a time, and focus on what needs fixing.
import type { RefObject, TargetedEvent } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";

const invalidInput = "[aria-invalid=true]";

interface Form {
  readonly ref: RefObject<HTMLFormElement | null>;
  readonly busy: boolean;
  readonly onSubmit: (event: TargetedEvent) => Promise<void>;
}

// `send` answers `false` when there is something on the form to fix.
function useForm(send: () => Promise<boolean>): Form {
  const ref = useRef<HTMLFormElement>(null);
  const sending = useRef(false);
  const [busy, setBusy] = useState(false);
  const [refusals, setRefusals] = useState(0);
  useEffect(() => {
    if (refusals > 0) {
      const invalid = ref.current?.querySelector<HTMLInputElement>(invalidInput);
      (invalid ?? ref.current?.querySelector("input"))?.focus();
    }
  }, [refusals]);
  const onSubmit = async (event: TargetedEvent): Promise<void> => {
    event.preventDefault();
    if (sending.current) {
      return;
    }
    sending.current = true;
    setBusy(true);
    const accepted = await send();
    sending.current = false;
    setBusy(false);
    if (!accepted) {
      setRefusals((count) => count + 1);
    }
  };
  return { ref, busy, onSubmit };
}

export { useForm };
