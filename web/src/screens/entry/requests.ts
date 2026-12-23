// The calls of the Add entry dialog (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { Named } from "../../components/shared/use-combobox.ts";

type Catalog = "places" | "sources" | "tags";
type NewExpense = Schemas["RegisterExpenseBody"];
type NewIncome = Schemas["RegisterIncomeBody"];

interface Page {
  items: Named[];
  next: string | null;
}

const pageSize = 100;

// Every one that can still be chosen: archived ones are not offered.
async function listNamed(api: Api, catalog: Catalog, cursor?: string): Promise<Outcome<Named[]>> {
  const after = cursor === undefined ? {} : { cursor };
  const params = { query: { archived: false, limit: pageSize, ...after } };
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

function createNamed(api: Api, catalog: Catalog, body: Named): Promise<Outcome<Named>> {
  return api.send((http) => http.POST(`/${catalog}`, { body }));
}

function registerExpense(api: Api, body: NewExpense): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/expenses", { body }));
}

function registerIncome(api: Api, body: NewIncome): Promise<Outcome<unknown>> {
  return api.send((http) => http.POST("/incomes", { body }));
}

export { type Catalog, createNamed, listNamed, registerExpense, registerIncome };
