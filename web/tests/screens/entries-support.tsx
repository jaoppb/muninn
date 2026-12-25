import { configure, fireEvent, screen } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { bakery, employer, market, named, page } from "./entry-support.tsx";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const main = account("a", "Conta corrente");
const old = account("z", "Antiga", { archivedAt: "2026-03-10T12:30:05.007Z" });
const travel = { ...named("v", "viagem"), archivedAt: "2026-03-10T12:30:05.007Z" };

// What an account paid, and how.
const fromAccount = (method: unknown = { type: "pix" }) => ({
  type: "account",
  accountId: "a",
  method,
});

const expense = (id: string, more: Record<string, unknown> = {}) => ({
  type: "expense",
  id,
  value: { minorUnits: 18_240, currency: "BRL" },
  date: "2026-12-22",
  paidFrom: fromAccount(),
  placeId: "p",
  note: null,
  tagIds: ["t"],
  voidedAt: null,
  version: 1,
  ...more,
});

const income = (id: string, more: Record<string, unknown> = {}) => ({
  type: "income",
  id,
  value: { minorUnits: 850_000, currency: "BRL" },
  date: "2026-12-20",
  accountId: "a",
  sourceId: "s",
  note: "December",
  tagIds: [],
  method: null,
  voidedAt: null,
  version: 2,
  ...more,
});

const listed = (items: unknown[], next: string | null = null) => answer({ items, next });

const books = (): Routes => ({
  ...signedIn(),
  "GET /accounts": page([main, old]),
  "GET /cards": page([]),
  "GET /places": page([bakery]),
  "GET /sources": page([employer]),
  "GET /tags": page([market, travel]),
  "GET /entries": listed([expense("1"), income("2")]),
});

const show = (routes: Routes = {}, path = "/entries") => open(path, { ...books(), ...routes });

const queryOf = (request: Request | undefined) => new URL(request?.url ?? "").searchParams;

async function choose(row: string, action: string): Promise<void> {
  const more = await screen.findByRole("button", { name: `Actions for ${row}` });
  // As a browser does on a press.
  more.focus();
  fireEvent.click(more);
  fireEvent.click(screen.getByRole("menuitem", { name: action }));
}

export { books, choose, expense, fromAccount, income, listed, main, old, queryOf, show, travel };
