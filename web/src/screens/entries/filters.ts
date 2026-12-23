// The filters of the entries list, kept in the address with the names of the entries API.
import { addDays, addMonths, monthOf, today } from "../../i18n/date.ts";
import { sectionPaths } from "../../session/destination.ts";

type Kind = "expense" | "income";

interface Filters {
  // Without either, the list shows the current month, or everything when `allTime`.
  readonly from: string | undefined;
  readonly to: string | undefined;
  readonly allTime: boolean;
  readonly kind: Kind | undefined;
  readonly accountIds: readonly string[];
  readonly tagIds: readonly string[];
  readonly q: string;
  readonly voided: boolean;
}

const datePattern = /^\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])$/u;
const longestSearch = 100;

// What "Clear filters" leaves: everything.
const cleared: Filters = {
  from: undefined,
  to: undefined,
  allTime: true,
  kind: undefined,
  accountIds: [],
  tagIds: [],
  q: "",
  voided: false,
};

function dateAsked(asked: string | null): string | undefined {
  if (asked === null || !datePattern.test(asked)) {
    return;
  }
  // A day the month does not have is not a date.
  return addDays(asked, 0) === asked ? asked : undefined;
}

function readFilters(search: URLSearchParams): Filters {
  const from = dateAsked(search.get("from"));
  const asked = dateAsked(search.get("to"));
  // The server refuses a range that ends before it starts.
  const to = from !== undefined && asked !== undefined && asked < from ? undefined : asked;
  const kind = search.get("kind");
  return {
    from,
    to,
    allTime: search.get("period") === "all" && from === undefined && to === undefined,
    kind: kind === "expense" || kind === "income" ? kind : undefined,
    accountIds: search.getAll("accountId").filter((id) => id !== ""),
    tagIds: search.getAll("tagId").filter((id) => id !== ""),
    q: (search.get("q") ?? "").slice(0, longestSearch),
    voided: search.get("state") === "all",
  };
}

function searchOf(filters: Filters): URLSearchParams {
  const { from, to, allTime, kind, accountIds, tagIds, q, voided } = filters;
  const single = {
    from,
    to,
    period: allTime ? "all" : undefined,
    kind,
    q: q === "" ? undefined : q,
    state: voided ? "all" : undefined,
  };
  const search = new URLSearchParams();
  for (const [name, value] of Object.entries(single)) {
    if (value !== undefined) {
      search.set(name, value);
    }
  }
  for (const id of tagIds) {
    search.append("tagId", id);
  }
  for (const id of accountIds) {
    search.append("accountId", id);
  }
  return search;
}

function hrefOf(filters: Filters): string {
  const search = searchOf(filters).toString();
  return search === "" ? sectionPaths.entries : `${sectionPaths.entries}?${search}`;
}

function monthRange(month: string): { from: string; to: string } {
  const from = `${month}-01`;
  return { from, to: addDays(addMonths(from, 1), -1) };
}

const currentMonth = (): string => monthOf(today());

// `all`, a `YYYY-MM` month, or `range` for any other pair of dates.
function periodOf({ from, to, allTime }: Filters): string {
  if (allTime) {
    return "all";
  }
  if (from === undefined && to === undefined) {
    return currentMonth();
  }
  const month = from === undefined ? undefined : monthOf(from);
  if (month === undefined) {
    return "range";
  }
  const whole = monthRange(month);
  return whole.from === from && whole.to === to ? month : "range";
}

function withPeriod(filters: Filters, period: string): Filters {
  const none = { from: undefined, to: undefined, allTime: false };
  if (period === "range") {
    return filters;
  }
  if (period === "all") {
    return { ...filters, ...none, allTime: true };
  }
  return period === currentMonth()
    ? { ...filters, ...none }
    : { ...filters, ...none, ...monthRange(period) };
}

// The query of `GET /entries`: absent parts are left out, the server refuses empty ones.
function queryOf(filters: Filters) {
  const { from, to, allTime, kind, accountIds, tagIds, q, voided } = filters;
  const unset = from === undefined && to === undefined;
  const dates = unset && !allTime ? monthRange(currentMonth()) : { from, to };
  const search = q.trim();
  return {
    ...(dates.from === undefined ? {} : { from: dates.from }),
    ...(dates.to === undefined ? {} : { to: dates.to }),
    ...(kind === undefined ? {} : { kind }),
    ...(accountIds.length === 0 ? {} : { accountId: [...accountIds] }),
    ...(tagIds.length === 0 ? {} : { tagId: [...tagIds] }),
    ...(search === "" ? {} : { q: search }),
    ...(voided ? { state: "all" as const } : {}),
  };
}

export {
  cleared,
  currentMonth,
  type Filters,
  hrefOf,
  longestSearch,
  periodOf,
  queryOf,
  readFilters,
  searchOf,
  withPeriod,
};
