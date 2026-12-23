// The calls of the entries list (ADR 0011). Voiding and amending send the version that was seen.
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { Filters } from "./filters.ts";
import { queryOf } from "./filters.ts";

type Entry = Schemas["EntryResource"];
type Kind = Entry["kind"];
type Page = Schemas["EntryList"];

// What a row offers.
interface Choices {
  readonly onAmend: (entry: Entry) => void;
  readonly onVoid: (entry: Entry) => void;
}

const pageSize = 50;

function listEntries(api: Api, filters: Filters, cursor?: string): Promise<Outcome<Page>> {
  const after = cursor === undefined ? {} : { cursor };
  const query = { ...queryOf(filters), ...after, limit: pageSize };
  return api.send((http) => http.GET("/entries", { params: { query } }));
}

// Whether the person has recorded anything at all.
function anyEntry(api: Api): Promise<Outcome<Page>> {
  const query = { limit: 1, state: "all" as const };
  return api.send((http) => http.GET("/entries", { params: { query } }));
}

async function readEntry(api: Api, { kind, id }: Entry): Promise<Outcome<Entry>> {
  const params = { path: { id } };
  if (kind === "expense") {
    const found = await api.send((http) => http.GET("/expenses/{id}", { params }));
    return found.ok ? { ok: true, data: { ...found.data, kind } } : found;
  }
  const found = await api.send((http) => http.GET("/incomes/{id}", { params }));
  return found.ok ? { ok: true, data: { ...found.data, kind } } : found;
}

function voidEntry(api: Api, { kind, id, version }: Entry): Promise<Outcome<unknown>> {
  const request = { params: { path: { id } }, body: { version } };
  return api.send<unknown>((http) =>
    kind === "expense"
      ? http.POST("/expenses/{id}/void", request)
      : http.POST("/incomes/{id}/void", request),
  );
}

// The entry on screen is not the one the server holds.
const outdated: ReadonlySet<string> = new Set([
  "version_conflict",
  "precondition_failed",
  "entry_voided",
]);

// The account an entry is on; an expense charged on a card has none.
function accountIdOf(entry: Entry): string | undefined {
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
  type Kind,
  listEntries,
  outdated,
  readEntry,
  voidEntry,
};
