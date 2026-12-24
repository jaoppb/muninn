// A rename or an archive: one at a time, and what to do when the server refuses it.
import { useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useI18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import type { Account } from "./requests.ts";

// The account on screen is out of date: read the list again, then the person can repeat.
const outdated: ReadonlySet<string> = new Set([
  "version_conflict",
  "precondition_failed",
  "account_archived",
  "card_archived",
  "not_found",
]);

interface Callbacks<One = Account> {
  readonly onChanged: (changed: One) => void;
  readonly onOutdated: () => Promise<void>;
}

// What the person reads when the item on screen is out of date.
type Elsewhere = "account.changed_elsewhere" | "cards.changed_elsewhere";

function useChange<One = Account>(
  { onChanged, onOutdated }: Callbacks<One>,
  elsewhere: Elsewhere = "account.changed_elsewhere",
) {
  const { t } = useI18n();
  const [alert, setAlert] = useState<string>();
  const message = (failure: Failure): string => {
    const code = failure.kind === "api" ? failure.code : "";
    const stale = code === "version_conflict" || code === "precondition_failed";
    return stale ? t(elsewhere) : failureMessage(failure, t);
  };
  // `false` when there is something to fix.
  const run = async (send: () => Promise<Outcome<One>>): Promise<boolean> => {
    setAlert(undefined);
    const outcome = await send();
    if (outcome.ok) {
      onChanged(outcome.data);
      return true;
    }
    const { failure } = outcome;
    if (failure.kind === "api" && outdated.has(failure.code)) {
      await onOutdated();
    }
    setAlert(message(failure));
    return false;
  };
  return { alert, run };
}

export { type Callbacks, useChange };
