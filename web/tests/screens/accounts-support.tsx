import { configure, fireEvent, screen, within } from "@testing-library/preact";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const listKey = "GET /accounts";
const openKey = "POST /accounts";
const banksKey = "GET /banks";
const createBankKey = "POST /banks";

const bank = (id: string, name: string) => ({ id, name, icon: null, archived: false });

function account(id: string, name: string, more: Record<string, unknown> = {}) {
  return {
    id,
    name,
    bank: bank("n1", "Nubank"),
    opening: { balance: { minorUnits: 100, currency: "BRL" }, date: "2026-12-22" },
    balance: { minorUnits: 421_075, currency: "BRL" },
    archived: false,
    version: 1,
    ...more,
  };
}

const main = account("a", "Conta corrente");

const page = (items: unknown[], next: string | null = null) => answer({ items, next });

function visit(routes: Routes) {
  return open("/accounts", { ...signedIn(), ...routes });
}

function type(label: string, value: string): void {
  fireEvent.input(screen.getByLabelText(label), { target: { value } });
}

function press(name: string, scope: HTMLElement = document.body): void {
  fireEvent.click(within(scope).getByRole("button", { name }));
}

const dialog = (): HTMLElement => screen.getByRole("dialog");

export {
  account,
  bank,
  banksKey,
  createBankKey,
  dialog,
  listKey,
  main,
  openKey,
  page,
  press,
  type,
  visit,
};
