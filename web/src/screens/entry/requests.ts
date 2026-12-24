// The calls of the Add entry dialog (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { Named } from "../../components/shared/use-combobox.ts";

type Catalog = "places" | "sources" | "tags";
type NewExpense = Schemas["RegisterExpenseBody"];
type NewIncome = Schemas["RegisterIncomeBody"];
type ExpenseChange = Schemas["AmendExpenseBody"];
type IncomeChange = Schemas["AmendIncomeBody"];
type NewTransfer = Schemas["RegisterTransferBody"];
type TransferChange = Schemas["AmendTransferBody"];

interface Listed extends Named {
  archived: boolean;
}

interface Page {
  items: Listed[];
  next: string | null;
}

const pageSize = 100;

// The form's values as an expense names what paid it: always an account here (#42 adds cards).
function paidByAccount<Posting extends { accountId: string }>({ accountId, ...rest }: Posting) {
  return { ...rest, paidFrom: { type: "account" as const, accountId } };
}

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

function createNamed(
  api: Api,
  catalog: Catalog,
  body: Pick<Named, "id" | "name">,
): Promise<Outcome<Named>> {
  return api.send((http) => http.POST(`/${catalog}`, { body }));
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

function amendTransfer(api: Api, id: string, body: TransferChange): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/transfers/{id}/amend", { params: { path: { id } }, body }));
}

function registerTransfer(api: Api, body: NewTransfer): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/transfers", { body }));
}

export {
  amendExpense,
  amendIncome,
  amendTransfer,
  type Catalog,
  createNamed,
  type Listed,
  listNamed,
  paidByAccount,
  registerExpense,
  registerIncome,
  registerTransfer,
};
