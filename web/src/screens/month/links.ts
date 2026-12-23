// The addresses of the entries behind a number: `/entries` takes the filters of the entries API.
import { addDays, addMonths, monthOf, today } from "../../i18n/date.ts";
import { sectionPaths } from "../../session/destination.ts";

interface Filter {
  readonly kind?: "expense" | "income";
  readonly tagId?: string;
  readonly accountIds?: readonly string[];
}

const wellFormed = /^[1-9]\d{3}-(?:0[1-9]|1[0-2])$/u;

// The month an address asks for; anything else is the current one.
function monthAsked(asked: string | undefined): string {
  return asked !== undefined && wellFormed.test(asked) ? asked : monthOf(today());
}

function monthHref(month: string): string {
  return month === monthOf(today()) ? sectionPaths.month : `${sectionPaths.month}?month=${month}`;
}

function entriesHref(month: string, { kind, tagId, accountIds = [] }: Filter): string {
  const from = `${month}-01`;
  const query = new URLSearchParams({ from, to: addDays(addMonths(from, 1), -1) });
  if (kind !== undefined) {
    query.set("kind", kind);
  }
  if (tagId !== undefined) {
    query.set("tagId", tagId);
  }
  for (const id of accountIds) {
    query.append("accountId", id);
  }
  return `${sectionPaths.entries}?${query}`;
}

export { entriesHref, monthAsked, monthHref };
