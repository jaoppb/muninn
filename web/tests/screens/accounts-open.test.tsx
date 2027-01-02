import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { banks, fill, form, submit } from "./accounts-open-support.tsx";
import {
  account,
  dialog,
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
} from "./accounts-support.tsx";
import { choose, offered } from "./select-support.ts";
import { answer, refusal, status } from "./support.tsx";

const serverError = 500;
const yen = /^JPY /u;
const fullYear = /\/\d{4}$/u;
const uuidSeven = /^[\da-f]{8}-[\da-f]{4}-7/u;
const saved = answer(account("n", "Poupança"), status.created);

beforeEach(() => {
  localStorage.clear();
});

describe("opening an account", () => {
  it("starts in BRL at zero today, with every currency to choose", async () => {
    await form();

    const currency = screen.getByLabelText<HTMLButtonElement>("Currency");
    expect(currency.value).toBe("BRL");
    const codes = offered(currency).map((name) => name.split(" ")[0]);
    expect(codes[0]).toBe("BRL");
    expect(codes).toContain("JPY");
    expect(screen.getByLabelText<HTMLInputElement>("Opening balance").value).toBe("0.00");
    expect(screen.getByLabelText<HTMLInputElement>("Opening date").value).toMatch(fullYear);
    expect(await violations(dialog())).toEqual([]);
  });

  it("sends the account, shows it first and says so", async () => {
    const { sent } = await form({ [openKey]: saved });

    await fill();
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

describe("an account that cannot be opened yet", () => {
  it("points at what is missing without asking the server", async () => {
    const { sent } = await form();

    type("Opening balance", "12,,5");
    type("Opening date", "31/31/2026");
    submit();

    await screen.findByText("Enter a name.");
    expect(screen.getByText("Choose a bank", { selector: "p" })).toBeTruthy();
    expect(screen.getByText("Enter a valid amount.")).toBeTruthy();
    expect(screen.getByText("Enter a valid date.")).toBeTruthy();
    await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText("Name")));
    expect(sent(openKey)).toEqual([]);
  });

  it("drops the amount when the new currency counts decimals differently", async () => {
    await form();
    type("Opening balance", "10");

    choose(screen.getByLabelText("Currency"), yen);

    expect(screen.getByLabelText<HTMLInputElement>("Opening balance").value).toBe("0");
  });

  it("puts a currency the server does not know on its field", async () => {
    await form({ [openKey]: refusal(422, "unknown_currency") });

    await fill();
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

    await fill();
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

describe("the icon of a new account", () => {
  async function opened(bankName: string, before: () => void = () => undefined) {
    const found = await form({ [openKey]: saved });
    type("Name", "Poupança");
    await pickBank(bankName);
    before();
    submit();
    await screen.findByText("Account opened");
    return (await found.sent(openKey)[0]?.json()) as { look: { icon: string | null } };
  }

  it("is the brand the bank's name suggests, and the button shows it", async () => {
    const body = await opened("Nubank", () => expect(shownIcon()).toBe("brand-nubank"));

    expect(body.look.icon).toBe("brand-nubank");
  });

  it("is none for a bank that matches no brand, whose own icon is only shown", async () => {
    const body = await opened("Cooperativa", () => expect(shownIcon()).toBe("wallet"));

    expect(body.look.icon).toBeNull();
  });

  it("is what the person chose, whatever the bank", async () => {
    const body = await opened("Nubank", () => pickIcon("Wallet"));

    expect(body.look.icon).toBe("wallet");
  });

  it("is none once the person picks Default", async () => {
    const body = await opened("Nubank", () => pickIcon("Default"));

    expect(body.look.icon).toBeNull();
  });

  it("speaks Portuguese", async () => {
    localStorage.setItem("muninn.preferences", JSON.stringify({ locale: "pt-BR" }));
    visit({ [listKey]: page([main]), "GET /banks": banks() });
    fireEvent.click(await screen.findByRole("button", { name: "Abrir conta" }));

    press("Abrir conta", dialog());

    expect(await screen.findByText("Escolha um banco", { selector: "p" })).toBeTruthy();
    expect(screen.getByRole("combobox", { name: "Banco" })).toBeTruthy();
  });
});
