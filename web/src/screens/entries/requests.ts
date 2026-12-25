// The calls of the entries list (ADR 0011). Voiding and amending send the version that was seen.
import { type Api, ifMatch, type Outcome, type Schemas } from "../../api/client.ts";
import type { Filters } from "./filters.ts";
import { queryOf } from "./filters.ts";

type Entry = Schemas["EntryResource"];
type Transfer = Schemas["TransferResource"] & { readonly kind: "transfer" };
// What a row of either tab holds.
type Item = Entry | Transfer;

interface Page {
  readonly items: Item[];
  readonly next: string | null;
}

// What a row offers.
interface Choices {
  readonly onAmend: (entry: Item) => void;
  readonly onVoid: (entry: Item) => void;
}

const pageSize = 50;

const transferOf = (found: Schemas["TransferResource"]): Transfer => ({
  ...found,
  kind: "transfer",
});

async function listTransfers(api: Api, query: object): Promise<Outcome<Page>> {
  const page = await api.send((http) => http.GET("/transfers", { params: { query } }));
  return page.ok
    ? { ok: true, data: { items: page.data.items.map(transferOf), next: page.data.next } }
    : page;
}

function listEntries(api: Api, filters: Filters, cursor?: string): Promise<Outcome<Page>> {
  const after = cursor === undefined ? {} : { cursor };
  const query = { ...queryOf(filters), ...after, limit: pageSize };
  return filters.tab === "transfers"
    ? listTransfers(api, query)
    : api.send((http) => http.GET("/entries", { params: { query } }));
}

// Whether the person has recorded anything at all.
function anyEntry(api: Api, tab: Filters["tab"]): Promise<Outcome<Page>> {
  const query = { limit: 1, state: "all" as const };
  return tab === "transfers"
    ? listTransfers(api, query)
    : api.send((http) => http.GET("/entries", { params: { query } }));
}

async function readEntry(api: Api, { kind, id }: Item): Promise<Outcome<Item>> {
  const params = { path: { id } };
  if (kind === "transfer") {
    const found = await api.send((http) => http.GET("/transfers/{id}", { params }));
    return found.ok ? { ok: true, data: transferOf(found.data) } : found;
  }
  if (kind === "expense") {
    const found = await api.send((http) => http.GET("/expenses/{id}", { params }));
    return found.ok ? { ok: true, data: { ...found.data, kind } } : found;
  }
  const found = await api.send((http) => http.GET("/incomes/{id}", { params }));
  return found.ok ? { ok: true, data: { ...found.data, kind } } : found;
}

const voidPaths = {
  expense: "/expenses/{id}/void",
  income: "/incomes/{id}/void",
} as const;

function voidEntry(api: Api, { kind, id, version }: Item): Promise<Outcome<unknown>> {
  if (kind === "transfer") {
    const params = { path: { id }, header: ifMatch(version) };
    return api.send<unknown>((http) => http.PUT("/transfers/{id}/voided", { params }));
  }
  const request = { params: { path: { id } }, body: { version } };
  return api.send<unknown>((http) => http.POST(voidPaths[kind], request));
}

// The entry on screen is not the one the server holds.
const outdated: ReadonlySet<string> = new Set([
  "version_conflict",
  "precondition_failed",
  "entry_voided",
  "transfer_voided",
]);

// The account an entry is on, or a transfer leaves; an expense charged on a card has none.
function accountIdOf(entry: Item): string | undefined {
  if (entry.kind === "transfer") {
    return entry.sourceAccountId;
  }
  if (entry.kind === "income") {
    return entry.accountId;
  }
  return entry.paidFrom.type === "account" ? entry.paidFrom.accountId : undefined;
}

export {
  accountIdOf,
  anyEntry,
  type Choices,
  type Entry,
  type Item,
  listEntries,
  outdated,
  readEntry,
  type Transfer,
  voidEntry,
};
