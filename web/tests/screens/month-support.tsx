import { configure } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const money = (minorUnits: number, currency = "BRL") => ({ minorUnits, currency });

const totals = (income: number, expenses: number, currency = "BRL") => ({
  income: money(income, currency),
  expenses: money(expenses, currency),
});

const tag = (id: string, name: string, more: Record<string, unknown>) => ({
  id,
  name,
  archivedAt: null,
  ...more,
});

const held = (id: string, name: string, more = {}) => ({
  id,
  name,
  archivedAt: null,
  ...totals(850_000, 490_290),
  start: money(421_075),
  end: money(757_825),
  ...more,
});

// The blocks of a currency with nothing in them.
const blocks = (currency = "BRL") => ({
  statementsDue: [],
  transfers: [],
  byCard: [],
  byMethod: [],
  leftAccounts: {
    total: money(0, currency),
    byCard: [],
    byMethod: [],
    tags: [],
    tagsOverlap: false,
    untagged: money(0, currency),
  },
});

const reais = {
  ...blocks(),
  currency: "BRL",
  ...totals(850_000, 513_290),
  net: money(336_710),
  tags: [
    tag("t-casa", "casa", totals(0, 182_000)),
    tag("t-mercado", "mercado", totals(0, 234_030)),
    tag("t-salario", "salário", { ...totals(850_000, 0), archivedAt: "2026-03-10T12:30:05.007Z" }),
  ],
  tagsOverlap: true,
  untagged: totals(0, 33_200),
  accounts: [held("a-main", "Conta corrente")],
};

const dollars = {
  ...blocks("USD"),
  currency: "USD",
  ...totals(120_000, 31_000, "USD"),
  net: money(89_000, "USD"),
  tags: [tag("t-viagem", "viagem", totals(0, 31_000, "USD"))],
  tagsOverlap: false,
  untagged: totals(0, 0, "USD"),
  accounts: [
    held("a-usd", "Wise", { ...totals(120_000, 31_000, "USD"), start: null, end: null }),
    held("a-cash", "Cash", { ...totals(0, 0, "USD"), archivedAt: "2026-03-10T12:30:05.007Z" }),
  ],
};

const december = "2026-12";
const monthKey = (month: string) => `GET /months/${month}`;

const report = (month: string, ...currencies: unknown[]) => answer({ month, currencies });

const accountsPage = (...items: unknown[]) => answer({ items, next: null });

const main = account("a-main", "Conta corrente");

function visit(routes: Routes, path = `/?month=${december}`) {
  return open(path, { ...signedIn(), ...routes });
}

export { accountsPage, december, dollars, main, money, monthKey, reais, report, totals, visit };
