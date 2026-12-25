// The accounts a new entry of the shown kind lacks.
import { payers } from "./draft.ts";
import type { EntryForm } from "./use-entry-form.ts";

function lacking({ lists, draft, amending }: EntryForm): "account" | "pair" | undefined {
  const { status, accounts } = lists.lists;
  if (amending !== undefined || status !== "ready") {
    return;
  }
  if (accounts.length === 0) {
    return "account";
  }
  return payers(draft.draft.kind, accounts).length === 0 ? "pair" : undefined;
}

export { lacking };
