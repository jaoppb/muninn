// What a refused refund says: the frames word the server's own faults as a save that failed.
import type { Failure } from "../../api/client.ts";
import type { I18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";

const serverFault = 500;

function refundFailure(failure: Failure, t: I18n["t"]): string {
  const faulted = failure.kind !== "api" || failure.status >= serverFault;
  return faulted ? t("refunds.save_failed") : failureMessage(failure, t);
}

// The refund moved on since it was read.
const moved = (failure: Failure): boolean =>
  failure.kind === "api" &&
  (failure.code === "precondition_failed" || failure.code === "version_conflict");

export { moved, refundFailure };
