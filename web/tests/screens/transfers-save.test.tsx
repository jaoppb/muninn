import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { today } from "../../src/i18n/date.ts";
import { violations } from "../components/support.tsx";
import { choose, listed } from "./entries-support.tsx";
import { answer, refusal } from "./support.tsx";
import {
  dollars,
  inDialog,
  main,
  offered,
  pick,
  savings,
  show,
  transfer,
} from "./transfers-support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const sentBody = async (requests: Request[]) => (await requests.at(-1)?.clone().json()) as unknown;
const row = "Conta corrente to Poupança";

const type = (label: string, value: string): void => {
  fireEvent.input(inDialog().getByLabelText(label), { target: { value } });
};

async function ready(): Promise<void> {
  await waitFor(() =>
    expect(inDialog().getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(
      false,
    ),
  );
}

async function add(routes = {}) {
  const app = show(routes);
  const [button] = await screen.findAllByRole("button", { name: "Add" });
  fireEvent.click(button as HTMLElement);
  await screen.findByRole("dialog", { name: "Add entry" });
  return app;
}

describe("adding a transfer", () => {
  it("sends the two accounts and says so", async () => {
    const { sent, container } = await add();
    await ready();
    expect(await violations(container)).toEqual([]);
    type("Amount", "500.00");
    pick("From", "Conta corrente");

    press("Save");

    await closed();
    expect(await sentBody(sent("POST /transfers"))).toEqual({
      id: expect.any(String),
      sourceAccountId: "a",
      destinationAccountId: "b",
      value: { minorUnits: 50_000, currency: "BRL" },
      date: today(),
      note: null,
      tagIds: [],
    });
    expect(screen.getByText("Transfer saved")).toBeTruthy();
  });

  it("says what is missing and sends nothing", async () => {
    const { sent } = await add();
    await ready();

    press("Save");

    expect(await inDialog().findByText("Enter an amount above zero.")).toBeTruthy();
    expect(inDialog().getAllByText("Choose an account.")).toHaveLength(2);
    expect(sent("POST /transfers")).toHaveLength(0);
  });
});

describe("the accounts of a transfer", () => {
  it("waits for the source before offering a destination", async () => {
    await add();
    await ready();
    const to = () => inDialog().getByRole<HTMLButtonElement>("combobox", { name: "To" });

    expect(to().disabled).toBe(true);
    pick("From", "Conta corrente");

    expect(to().disabled).toBe(false);
  });

  it("offers as destination only other accounts in the source's currency", async () => {
    const third = { ...savings, id: "c", name: "Carteira" };
    await add({ "GET /accounts": listed([main, savings, third, dollars]) });
    await ready();

    expect(offered("From")).not.toContain("Dólares");
    pick("From", "Poupança");

    expect(offered("To")).toEqual(["Conta corrente", "Carteira"]);
  });

  it("asks for two accounts in one currency when there is no pair", async () => {
    await add({ "GET /accounts": listed([main, dollars]) });

    expect(await inDialog().findByRole("heading", { name: "Two accounts needed" })).toBeTruthy();
    expect(inDialog().getByRole("button", { name: "Open account" })).toBeTruthy();
    expect(inDialog().queryByRole("button", { name: "Save" })).toBeNull();
    fireEvent.click(inDialog().getByRole("radio", { name: "Expense" }));
    expect(inDialog().getByLabelText("Amount")).toBeTruthy();
  });

  it("puts a refusal about the accounts under the destination", async () => {
    await add({ "POST /transfers": refusal(422, "same_account") });
    await ready();
    type("Amount", "5.00");
    pick("From", "Conta corrente");

    press("Save");

    expect(await inDialog().findByText("Choose two different accounts.")).toBeTruthy();
  });
});

describe("amending a transfer", () => {
  it("is prefilled and replaces every value", async () => {
    const { sent } = show({
      "GET /transfers": listed([transfer("1", { note: "rent", tagIds: ["t"] })]),
      "PUT /transfers/1": answer({}),
    });
    await choose(row, "Amend");
    await screen.findByRole("dialog", { name: "Amend transfer" });
    await ready();
    expect(inDialog().queryByRole("radio")).toBeNull();
    type("Amount", "1.00");

    press("Save");

    await closed();
    expect(sent("PUT /transfers/1")[0]?.headers.get("If-Match")).toBe('"1"');
    expect(await sentBody(sent("PUT /transfers/1"))).toEqual({
      sourceAccountId: "a",
      destinationAccountId: "b",
      value: { minorUnits: 100, currency: "BRL" },
      date: "2026-12-22",
      note: "rent",
      tagIds: ["t"],
    });
    expect(screen.getByText("Transfer amended")).toBeTruthy();
  });

  it("reads the transfer again when it changed elsewhere", async () => {
    show({
      "PUT /transfers/1": refusal(412, "precondition_failed"),
      "GET /transfers/1": answer(transfer("1", { note: "newer", version: 2 })),
    });
    await choose(row, "Amend");
    await screen.findByRole("dialog", { name: "Amend transfer" });
    await ready();

    press("Save");

    expect((await inDialog().findByRole("alert")).textContent).toBe(
      "This transfer changed somewhere else. Check it and try again.",
    );
    expect(inDialog().getByLabelText<HTMLInputElement>("Note (optional)").value).toBe("newer");
  });
});

function press(name: string): void {
  fireEvent.click(inDialog().getByRole("button", { name }));
}
