import { configure, fireEvent, screen, within } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { looked } from "./look.ts";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const nubank = {
  id: "n1",
  name: "Nubank",
  look: { icon: "brand-nubank", color: null },
  archivedAt: null,
  version: 1,
  known: "nubank",
  products: [
    { key: "gold", name: "Gold" },
    { key: "ultravioleta", name: "Ultravioleta" },
  ],
};

const reais = (minorUnits: number) => ({ minorUnits, currency: "BRL" });

function card(id: string, name: string, more: Record<string, unknown> = {}) {
  const {
    product = { key: "ultravioleta", name: "Ultravioleta" },
    lastFour = "4821",
    closingDay = 23,
    dueDay = 30,
    ...rest
  } = more;
  const bank = looked({ id: "n1", name: "Nubank", icon: "brand-nubank", archivedAt: null });
  return looked({
    id,
    name,
    issuer: { bank, product, lastFour },
    limit: reais(500_000),
    availableLimit: reais(430_010),
    installmentRefund: "credit",
    cycle: { closingDay, dueDay },
    archivedAt: null,
    version: 1,
    ...rest,
  });
}

const ana = card("c1", "Nubank da Ana");
const spare = card("c2", "Reserva", { product: null, lastFour: null });
const old = card("c3", "Antigo", { archivedAt: "2026-12-22T12:00:00.000Z" });

const page = (items: unknown[]) => answer({ items, next: null });

const books = (): Routes => ({
  ...signedIn(),
  "GET /banks": page([nubank]),
  "GET /accounts": page([account("a", "Conta corrente")]),
  "GET /cards": page([ana, spare, old]),
  "GET /cards/c1/statements": page([]),
  "GET /cards/c2/statements": page([]),
  "GET /cards/c3/statements": page([]),
});

const visit = (routes: Routes = {}, path = "/cards") => open(path, { ...books(), ...routes });

const dialog = (name?: string): HTMLElement =>
  screen.getByRole("dialog", name === undefined ? {} : { name });

function type(label: string, value: string): void {
  fireEvent.input(within(dialog()).getByLabelText(label), { target: { value } });
}

function press(name: string, scope: HTMLElement = dialog()): void {
  fireEvent.click(within(scope).getByRole("button", { name }));
}

export { ana, card, dialog, nubank, old, page, press, reais, spare, type, visit };
