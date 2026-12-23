import type { EntryForm } from "./use-entry-form.ts";

// An entry being amended is not edited before its lists have arrived.
function waiting({ form, amending, lists }: EntryForm): boolean {
  return form.busy || (amending !== undefined && lists.lists.status !== "ready");
}

export { waiting };
