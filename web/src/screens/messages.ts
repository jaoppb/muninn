// What a refused request says on a form.
import type { Failure } from "../api/client.ts";
import type { I18n } from "../i18n/context.ts";
import { errorMessageKey } from "../i18n/error-message.ts";

const serverFault = 500;

function failureMessage(failure: Failure, t: I18n["t"]): string {
  if (failure.kind !== "api" || failure.status >= serverFault) {
    return t("access.server_error");
  }
  if (failure.retryAfter !== undefined) {
    return t("access.throttled", { count: failure.retryAfter });
  }
  return t(errorMessageKey(failure.code));
}

export { failureMessage };
