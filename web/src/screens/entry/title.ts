// The title of the entry dialog, known before the dialog itself has arrived.
import type { Amending } from "./use-amend.ts";

function titleOf(amend: Amending | undefined) {
  if (amend === undefined) {
    return "entry.title";
  }
  return amend.entry.type === "transfer" ? "transfers.amend_title" : "entries.amend_title";
}

export { titleOf };
