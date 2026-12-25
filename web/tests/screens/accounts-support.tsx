import { configure, fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { expect } from "vitest";
import { looked } from "./look.ts";
import { answer, open, type Routes, signedIn } from "./support.tsx";

// Role queries are slow in jsdom: on a loaded machine the default second is too short.
configure({ asyncUtilTimeout: 4000 });

const listKey = "GET /accounts";
const openKey = "POST /accounts";
const banksKey = "GET /banks";
const createBankKey = "POST /banks";

const bank = (id: string, name: string, icon: string | null = null) =>
  looked({ id, name, icon, archivedAt: null });

function account(id: string, name: string, more: Record<string, unknown> = {}) {
  return looked({
    id,
    name,
    bank: bank("n1", "Nubank"),
    opening: { balance: { minorUnits: 100, currency: "BRL" }, date: "2026-12-22" },
    balance: { minorUnits: 421_075, currency: "BRL" },
    archivedAt: null,
    version: 1,
    ...more,
  });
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

const dialog = (name?: string): HTMLElement =>
  screen.getByRole("dialog", name === undefined ? {} : { name });

const iconLabel = /^Icon:/u;
const iconButton = (): HTMLElement => screen.getByRole("button", { name: iconLabel });

// What the icon button of the open dialog draws.
const shownIcon = (): string | null | undefined =>
  iconButton().querySelector("[data-icon]")?.getAttribute("data-icon");

function pickIcon(name: string): void {
  fireEvent.click(iconButton());
  const picker = screen.getByRole("dialog", { name: "Icon" });
  fireEvent.click(within(picker).getByRole("option", { name }));
}

const bankField = (): HTMLInputElement =>
  screen.getByRole<HTMLInputElement>("combobox", { name: "Bank" });

// Opens the bank list and picks one of it.
async function pickBank(name: string): Promise<void> {
  await waitFor(() => expect(bankField().disabled).toBe(false));
  fireEvent.click(bankField());
  fireEvent.click(screen.getByRole("option", { name }));
}

export {
  account,
  bank,
  bankField,
  banksKey,
  createBankKey,
  dialog,
  iconButton,
  listKey,
  main,
  openKey,
  page,
  pickBank,
  pickIcon,
  press,
  shownIcon,
  type,
  visit,
};
