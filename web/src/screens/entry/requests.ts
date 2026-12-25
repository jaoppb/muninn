// The calls of the Add entry dialog (ADR 0017).
import { type Api, ifMatch, type Outcome, type Schemas } from "../../api/client.ts";
import type { Named } from "../../components/shared/use-combobox.ts";

type Catalog = "places" | "sources" | "tags";
type NewExpense = Schemas["RegisterExpenseBody"];
type NewIncome = Schemas["RegisterIncomeBody"];
type ExpenseChange = Schemas["AmendExpenseBody"];
type IncomeChange = Schemas["AmendIncomeBody"];
type NewTransfer = Schemas["RegisterTransferBody"];
type TransferChange = Schemas["AmendTransferBody"];

interface Listed extends Named {
  archivedAt: string | null;
}

interface Page {
  items: Listed[];
  next: string | null;
}

const pageSize = 100;

// Every one, archived ones included: the caller decides what to offer.
async function listNamed(api: Api, catalog: Catalog, cursor?: string): Promise<Outcome<Listed[]>> {
  const after = cursor === undefined ? {} : { cursor };
  const params = { query: { limit: pageSize, ...after } };
  const page = await api.send<Page>((http) => http.GET(`/${catalog}`, { params }));
  if (!page.ok) {
    return page;
  }
  const { items, next } = page.data;
  if (next === null) {
    return { ok: true, data: items };
  }
  const rest = await listNamed(api, catalog, next);
  return rest.ok ? { ok: true, data: [...items, ...rest.data] } : rest;
}

function amendExpense(api: Api, id: string, body: ExpenseChange): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/expenses/{id}/amend", { params: { path: { id } }, body }));
}

function amendIncome(api: Api, id: string, body: IncomeChange): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/incomes/{id}/amend", { params: { path: { id } }, body }));
}

function registerExpense(api: Api, body: NewExpense): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/expenses", { body }));
}

function registerIncome(api: Api, body: NewIncome): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/incomes", { body }));
}

// The record to amend and the version of it that was seen.
interface Seen {
  readonly id: string;
  readonly version: number;
}

function amendTransfer(api: Api, seen: Seen, body: TransferChange): Promise<Outcome<unknown>> {
  const params = { path: { id: seen.id }, header: ifMatch(seen.version) };
  return api.send((http) => http.PUT("/transfers/{id}", { params, body }));
}

function registerTransfer(api: Api, body: NewTransfer): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/transfers", { body }));
}

export {
  amendExpense,
  amendIncome,
  amendTransfer,
  type Catalog,
  type Listed,
  listNamed,
  registerExpense,
  registerIncome,
  registerTransfer,
};
