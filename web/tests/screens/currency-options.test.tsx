import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { offeredCurrencies } from "../../src/api/currencies.ts";
import { form } from "./accounts-open-support.tsx";
import { card, dialog, page, press, type, visit } from "./cards-support.tsx";
import { refusal } from "./support.tsx";

const listed = ["BRL", ...offeredCurrencies.filter((code) => code !== "BRL")];

beforeEach(() => {
  localStorage.clear();
});

afterEach(() => {
  vi.restoreAllMocks();
});

const options = (): string[] =>
  [...screen.getByLabelText<HTMLSelectElement>("Currency").options]
    .map((option) => option.value)
    .filter((value) => value !== "");

async function addCard(routes = {}): Promise<void> {
  visit(routes);
  fireEvent.click(await screen.findByRole("button", { name: "Add card" }));
  await screen.findByRole("dialog", { name: "New card" });
}

describe("the currencies offered", () => {
  // A browser still lists withdrawn codes, and lacks some that ISO 4217 has.
  beforeEach(() => {
    vi.spyOn(Intl, "supportedValuesOf").mockReturnValue(["ANG", "BRL"]);
  });

  it("are the server's in the account form, BRL first", async () => {
    await form();

    expect(options()).toEqual(listed);
  });

  it("are the server's in the card form", async () => {
    await addCard();

    expect(options()).toEqual(listed);
  });

  it("include the one a card already has, offered or not", async () => {
    const gold = card("c1", "Ouro", { limit: { minorUnits: 100, currency: "XAU" } });
    visit({ "GET /cards": page([gold]) });

    fireEvent.click(await screen.findByRole("button", { name: "Edit" }));
    await screen.findByRole("dialog", { name: "Edit card" });

    expect(within(dialog()).getByLabelText<HTMLSelectElement>("Currency").value).toBe("XAU");
  });
});

describe("a card in a currency the server does not know", () => {
  it("says so on the currency field", async () => {
    await addCard({ "POST /cards": refusal(422, "unknown_currency") });
    const bank = within(dialog()).getByRole<HTMLInputElement>("combobox", { name: "Bank" });
    await waitFor(() => expect(bank.disabled).toBe(false));
    fireEvent.click(bank);
    fireEvent.click(screen.getByRole("option", { name: "Nubank" }));
    type("Card name", "Roxinho");
    type("Limit", "5000");
    type("Closing day", "23");
    type("Due day", "30");

    press("Add card");

    expect(await screen.findByText("This currency code is not known.")).toBeTruthy();
    expect(screen.getByLabelText("Currency").getAttribute("aria-invalid")).toBe("true");
  });
});
