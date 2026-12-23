import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import {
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
} from "./accounts-support.tsx";
import { answer, type Routes, refusal, status } from "./support.tsx";

const serverError = 500;
const invalid = 422;
const fullYear = /\/\d{4}$/u;
const uuidSeven = /^[\da-f]{8}-[\da-f]{4}-7/u;

beforeEach(() => {
  localStorage.clear();
});

async function form(routes: Routes = {}) {
  const found = visit({
    [listKey]: page([main]),
    [banksKey]: page([bank("i1", "Itaú")]),
    ...routes,
  });
  fireEvent.click(await screen.findByRole("button", { name: "Open account" }));
  return found;
}

function fill(): void {
  type("Name", "Poupança");
  type("Institution", "Itaú");
}

const submit = (): void => press("Open account", dialog());

describe("opening an account", () => {
  it("starts in BRL at zero today, with every currency to choose", async () => {
    await form();

    const currency = screen.getByLabelText<HTMLSelectElement>("Currency");
    expect(currency.value).toBe("BRL");
    expect(currency.options[1]?.value).toBe("BRL");
    expect([...currency.options].map((option) => option.value)).toContain("JPY");
    expect(screen.getByLabelText<HTMLInputElement>("Opening balance").value).toBe("0.00");
    expect(screen.getByLabelText<HTMLInputElement>("Opening date").value).toMatch(fullYear);
    expect(await violations(dialog())).toEqual([]);
  });

  it("sends the account, shows it first and says so", async () => {
    const saved = account("n", "Poupança");
    const { sent } = await form({ [openKey]: answer(saved, status.created) });

    fill();
    type("Opening balance", "-1,500.25");
    type("Opening date", "12/01/2026");
    submit();

    await screen.findByText("Account opened");
    expect(screen.queryByRole("dialog")).toBeNull();
    const body = await sent(openKey)[0]?.json();
    expect(body).toMatchObject({
      name: "Poupança",
      bankId: "i1",
      opening: { balance: { minorUnits: -150_025, currency: "BRL" }, date: "2026-12-01" },
    });
    expect(body.id).toMatch(uuidSeven);
    const [first] = screen.getAllByRole("heading", { level: 3 });
    expect(first?.textContent).toBe("Poupança");
  });
});

describe("the bank of a new account", () => {
  const saved = answer(account("n", "Poupança"), status.created);

  it("is the saved one of that name, however it is typed", async () => {
    const { sent } = await form({ [openKey]: saved });

    type("Name", "Poupança");
    type("Institution", "  itau ");
    submit();

    await screen.findByText("Account opened");
    expect(await sent(openKey)[0]?.json()).toMatchObject({ bankId: "i1" });
    expect(sent(createBankKey)).toEqual([]);
  });

  it("is created when the person has none of that name", async () => {
    const made = answer(bank("c1", "Cooperativa"), status.created);
    const { sent } = await form({ [createBankKey]: made, [openKey]: saved });

    type("Name", "Poupança");
    type("Institution", "  Cooperativa ");
    submit();

    await screen.findByText("Account opened");
    const created = await sent(createBankKey)[0]?.json();
    expect(created).toMatchObject({ name: "Cooperativa" });
    expect(created.id).toMatch(uuidSeven);
    expect(await sent(openKey)[0]?.json()).toMatchObject({ bankId: "c1" });
  });

  it("is named on its field when the server refuses it", async () => {
    await form({ [openKey]: refusal(invalid, "archived_bank") });

    fill();
    submit();

    expect(await screen.findByText("This bank is archived.")).toBeTruthy();
    expect(screen.getByLabelText("Institution").getAttribute("aria-invalid")).toBe("true");
  });
});

describe("an account that cannot be opened yet", () => {
  it("points at what is missing without asking the server", async () => {
    const { sent } = await form();

    type("Opening balance", "12,,5");
    type("Opening date", "31/31/2026");
    submit();

    await screen.findByText("Enter a name.");
    expect(screen.getByText("Enter an institution.")).toBeTruthy();
    expect(screen.getByText("Enter a valid amount.")).toBeTruthy();
    expect(screen.getByText("Enter a valid date.")).toBeTruthy();
    await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText("Name")));
    expect(sent(openKey)).toEqual([]);
  });

  it("drops the amount when the new currency counts decimals differently", async () => {
    await form();
    type("Opening balance", "10");

    fireEvent.change(screen.getByLabelText("Currency"), { target: { value: "JPY" } });

    expect(screen.getByLabelText<HTMLInputElement>("Opening balance").value).toBe("0");
  });

  it("puts a currency the server does not know on its field", async () => {
    await form({ [openKey]: refusal(invalid, "unknown_currency") });

    fill();
    submit();

    expect(await screen.findByText("This currency code is not known.")).toBeTruthy();
    expect(screen.getByLabelText("Currency").getAttribute("aria-invalid")).toBe("true");
  });

  it("keeps the dialog on a server failure and repeats with the same id", async () => {
    const { sent } = await form({
      [openKey]: [
        refusal(serverError, "internal_error"),
        refusal(status.conflict, "already_exists"),
      ],
    });

    fill();
    submit();
    await screen.findByText("Something went wrong. Try again.");
    submit();

    await screen.findByText("Account opened");
    expect(screen.queryByRole("dialog")).toBeNull();
    const [first, second] = await Promise.all(sent(openKey).map((request) => request.json()));
    expect(second.id).toBe(first.id);
    expect(sent(listKey)).toHaveLength(2);
  });
});
