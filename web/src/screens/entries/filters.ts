// The filters of the entries list, kept in the address with the names of the entries API.
import { addDays, addMonths, monthOf, today } from "../../i18n/date.ts";
import { sectionPaths } from "../../session/destination.ts";
import { recordedMethods } from "../entry/method.ts";

type Kind = "expense" | "income";
type Tab = "entries" | "transfers";
// `none` stands for the entries that record no method.
type MethodAsked = (typeof recordedMethods)[number] | "none";

const askable: readonly MethodAsked[] = [...recordedMethods, "none"];

interface Filters {
  // Which list: the transfers have no kind and no method.
  readonly tab: Tab;
  // Without either, the list shows the current month, or everything when `allTime`.
  readonly from: string | undefined;
  readonly to: string | undefined;
  readonly allTime: boolean;
  readonly kind: Kind | undefined;
  readonly accountIds: readonly string[];
  readonly tagIds: readonly string[];
  readonly search: string;
  readonly methods: readonly MethodAsked[];
  readonly voided: boolean;
}

const datePattern = /^\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])$/u;
const longestSearch = 100;

// What "Clear filters" leaves: everything.
const cleared: Filters = {
  tab: "entries",
  from: undefined,
  to: undefined,
  allTime: true,
  kind: undefined,
  accountIds: [],
  tagIds: [],
  search: "",
  methods: [],
  voided: false,
};

function dateAsked(asked: string | null): string | undefined {
  if (asked === null || !datePattern.test(asked)) {
    return;
  }
  // A day the month does not have is not a date.
  return addDays(asked, 0) === asked ? asked : undefined;
}

function readFilters(address: URLSearchParams): Filters {
  const from = dateAsked(address.get("from"));
  const asked = dateAsked(address.get("to"));
  // The server refuses a range that ends before it starts.
  const to = from !== undefined && asked !== undefined && asked < from ? undefined : asked;
  const tab = address.get("tab") === "transfers" ? "transfers" : "entries";
  const entries = tab === "entries";
  const kind = entries ? address.get("kind") : null;
  const methods = entries ? address.getAll("method") : [];
  return {
    tab,
    methods: askable.filter((method) => methods.includes(method)),
    from,
    to,
    allTime: address.get("period") === "all" && from === undefined && to === undefined,
    kind: kind === "expense" || kind === "income" ? kind : undefined,
    accountIds: address.getAll("accountId").filter((id) => id !== ""),
    tagIds: address.getAll("tagId").filter((id) => id !== ""),
    search: (address.get("search") ?? "").slice(0, longestSearch),
    voided: address.get("state") === "all",
  };
}

function searchOf(filters: Filters): URLSearchParams {
  const { tab, from, to, allTime, kind, accountIds, tagIds, methods, search, voided } = filters;
  const single = {
    tab: tab === "transfers" ? tab : undefined,
    from,
    to,
    period: allTime ? "all" : undefined,
    kind,
    search: search === "" ? undefined : search,
    state: voided ? "all" : undefined,
  };
  const address = new URLSearchParams();
  for (const [name, value] of Object.entries(single)) {
    if (value !== undefined) {
      address.set(name, value);
    }
  }
  for (const id of tagIds) {
    address.append("tagId", id);
  }
  for (const id of accountIds) {
    address.append("accountId", id);
  }
  for (const method of methods) {
    address.append("method", method);
  }
  return address;
}

// The other tab keeps the filters both have.
function switchTab(filters: Filters, tab: Tab): Filters {
  return { ...filters, tab, kind: undefined, methods: [] };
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
  const { from, to, allTime, kind, accountIds, tagIds, methods, search, voided } = filters;
  const unset = from === undefined && to === undefined;
  const dates = unset && !allTime ? monthRange(currentMonth()) : { from, to };
  const text = search.trim();
  return {
    ...(dates.from === undefined ? {} : { from: dates.from }),
    ...(dates.to === undefined ? {} : { to: dates.to }),
    ...(kind === undefined ? {} : { kind }),
    ...(accountIds.length === 0 ? {} : { accountId: [...accountIds] }),
    ...(tagIds.length === 0 ? {} : { tagId: [...tagIds] }),
    ...(methods.length === 0 ? {} : { method: [...methods] }),
    ...(text === "" ? {} : { search: text }),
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
  switchTab,
  withPeriod,
};
