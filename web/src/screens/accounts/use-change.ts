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
  "not_found",
]);

interface Callbacks {
  readonly onChanged: (account: Account) => void;
  readonly onOutdated: () => Promise<void>;
}

function useChange({ onChanged, onOutdated }: Callbacks) {
  const { t } = useI18n();
  const [alert, setAlert] = useState<string>();
  const message = (failure: Failure): string => {
    const code = failure.kind === "api" ? failure.code : "";
    const stale = code === "version_conflict" || code === "precondition_failed";
    return stale ? t("account.changed_elsewhere") : failureMessage(failure, t);
  };
  // `false` when there is something to fix.
  const run = async (send: () => Promise<Outcome<Account>>): Promise<boolean> => {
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
