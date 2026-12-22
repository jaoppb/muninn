import type { MessageKey } from "./catalogs/all.ts";
import { en } from "./catalogs/en.ts";

function isMessageKey(key: string): key is Extract<MessageKey, `error.${string}`> {
  return Object.hasOwn(en, key);
}

// The API may answer a code this build does not know (ADR 0011): it gets the generic message.
type ErrorKey = Extract<MessageKey, `error.${string}`>;

function errorMessageKey(code: string): ErrorKey {
  const key = `error.${code}`;
  return isMessageKey(key) ? key : "error.unknown";
}

export { errorMessageKey };
