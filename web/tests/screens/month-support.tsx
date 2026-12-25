import { configure } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { looked } from "./look.ts";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const money = (minorUnits: number, currency = "BRL") => ({ minorUnits, currency });

const totals = (income: number, expenses: number, currency = "BRL") => ({
  income: money(income, currency),
  expenses: money(expenses, currency),
});

const tag = (
  id: string,
  name: string,
  sums: ReturnType<typeof totals>,
  more: Record<string, unknown> = {},
) => ({
  tag: looked({ id, name, archivedAt: null, ...more }),
  totals: sums,
});

interface Held {
  readonly totals?: ReturnType<typeof totals>;
  readonly balances?: { start: unknown; end: unknown };
  readonly archivedAt?: string;
}

const held = (id: string, name: string, more: Held = {}) => ({
  account: looked({ id, name, archivedAt: more.archivedAt ?? null }),
  totals: more.totals ?? totals(850_000, 490_290),
  balances: more.balances ?? { start: money(421_075), end: money(757_825) },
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
    byTag: { tags: [], overlap: false, untagged: money(0, currency) },
  },
});

const reais = {
  ...blocks(),
  currency: "BRL",
  totals: { ...totals(850_000, 513_290), net: money(336_710) },
  byTag: {
    tags: [
      tag("t-casa", "casa", totals(0, 182_000)),
      tag("t-mercado", "mercado", totals(0, 234_030)),
      tag("t-salario", "salário", totals(850_000, 0), { archivedAt: "2026-03-10T12:30:05.007Z" }),
    ],
    overlap: true,
    untagged: totals(0, 33_200),
  },
  accounts: [held("a-main", "Conta corrente")],
};

const dollars = {
  ...blocks("USD"),
  currency: "USD",
  totals: { ...totals(120_000, 31_000, "USD"), net: money(89_000, "USD") },
  byTag: {
    tags: [tag("t-viagem", "viagem", totals(0, 31_000, "USD"))],
    overlap: false,
    untagged: totals(0, 0, "USD"),
  },
  accounts: [
    held("a-usd", "Wise", {
      totals: totals(120_000, 31_000, "USD"),
      balances: { start: null, end: null },
    }),
    held("a-cash", "Cash", {
      totals: totals(0, 0, "USD"),
      archivedAt: "2026-03-10T12:30:05.007Z",
    }),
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
