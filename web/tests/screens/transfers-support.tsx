import { fireEvent, screen, within } from "@testing-library/preact";
import { account } from "./accounts-support.tsx";
import { books, listed } from "./entries-support.tsx";
import { answer, open, type Routes, status } from "./support.tsx";

const main = account("a", "Conta corrente");
const savings = account("b", "Poupança");
const dollars = account("u", "Dólares", { balance: { minorUnits: 100, currency: "USD" } });

const transfer = (id: string, more: Record<string, unknown> = {}) => ({
  id,
  sourceAccountId: "a",
  destinationAccountId: "b",
  value: { minorUnits: 50_000, currency: "BRL" },
  date: "2026-12-22",
  note: null,
  tagIds: [],
  voidedAt: null,
  version: 1,
  ...more,
});

const paired = (): Routes => ({
  ...books(),
  "GET /accounts": listed([main, savings]),
  "GET /transfers": listed([transfer("1")]),
  "POST /transfers": answer({}, status.created),
});

const show = (routes: Routes = {}, path = "/entries?tab=transfers") =>
  open(path, { ...paired(), ...routes });

const inDialog = () => within(screen.getByRole("dialog"));

// An icon select: a button that opens a list of options.
function pick(label: string, option: string): void {
  fireEvent.click(inDialog().getByRole("combobox", { name: label }));
  fireEvent.click(inDialog().getByRole("option", { name: option }));
}

function offered(label: string): string[] {
  const control = inDialog().getByRole("combobox", { name: label });
  fireEvent.click(control);
  const names = inDialog()
    .getAllByRole("option")
    .map((option) => option.textContent ?? "");
  fireEvent.click(control);
  return names;
}

export { dollars, inDialog, main, offered, paired, pick, savings, show, transfer };
