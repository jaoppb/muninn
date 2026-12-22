import type { MessageKey } from "./catalogs/all.ts";
import { en } from "./catalogs/en.ts";

function isMessageKey(key: string): key is MessageKey {
  return Object.hasOwn(en, key);
}

// The API may answer a code this build does not know (ADR 0011): it gets the generic message.
function errorMessageKey(code: string): MessageKey {
  const key = `error.${code}`;
  return isMessageKey(key) ? key : "error.unknown";
}

export { errorMessageKey };
