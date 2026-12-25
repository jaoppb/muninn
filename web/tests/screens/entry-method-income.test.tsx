import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { choose, expense, income, listed, show } from "./entries-support.tsx";
import { answer, status } from "./support.tsx";
import { inDialog, pick } from "./transfers-support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const method = () =>
  inDialog().getByRole<HTMLButtonElement>("combobox", { name: "Payment method" });
const press = (name: string): void => {
  fireEvent.click(inDialog().getByRole("button", { name }));
};

async function ready(): Promise<void> {
  await waitFor(() =>
    expect(inDialog().getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(
      false,
    ),
  );
}

async function openForm(): Promise<void> {
  const [button] = await screen.findAllByRole("button", { name: "Add" });
  fireEvent.click(button as HTMLElement);
  await screen.findByRole("dialog", { name: "Add entry" });
  await ready();
  fireEvent.click(inDialog().getByRole("radio", { name: "Income" }));
}

async function addIncome() {
  const app = show({ "POST /incomes": answer({}, status.created) });
  await openForm();
  return app;
}

async function fillIncome(): Promise<void> {
  fireEvent.input(inDialog().getByLabelText("Amount"), { target: { value: "5.00" } });
  const source = inDialog().getByRole("combobox", { name: "Source" });
  fireEvent.input(source, { target: { value: "empresa ltda" } });
  await inDialog().findAllByRole("option");
  fireEvent.keyDown(source, { key: "Enter" });
}

const sentIncome = async (requests: Request[]) =>
  (await requests.at(-1)?.clone().json()) as Record<string, unknown>;

describe("the payment method of a new income", () => {
  it("is not informed until chosen, and is then not sent", async () => {
    const { sent } = await addIncome();
    expect(method().value).toBe("none");
    expect(method().textContent).toBe("Not informed");
    await fillIncome();

    press("Save");

    await closed();
    expect(await sentIncome(sent("POST /incomes"))).not.toHaveProperty("method");
  });

  it("can be payroll, which the next income does not remember", async () => {
    const { sent } = await addIncome();
    await fillIncome();
    pick("Payment method", "Payroll");

    press("Save");

    await closed();
    expect((await sentIncome(sent("POST /incomes"))).method).toEqual({ type: "payroll" });
    await openForm();
    expect(method().value).toBe("none");
  });

  it("stays as chosen when adding another", async () => {
    await addIncome();
    await fillIncome();
    pick("Payment method", "TED");

    press("Save and add another");

    await waitFor(() =>
      expect(inDialog().getByLabelText<HTMLInputElement>("Amount").value).toBe(""),
    );
    expect(method().value).toBe("ted");
  });
});

async function amendIncome(recorded: unknown) {
  const app = show({
    "GET /entries": listed([expense("1"), income("2", { method: recorded })]),
    "PUT /incomes/2": answer({}),
  });
  await choose("Empresa Ltda", "Amend");
  await screen.findByRole("dialog", { name: "Amend entry" });
  await ready();
  return app;
}

describe("amending the method of an income", () => {
  it("saves one that records none without asking", async () => {
    const { sent } = await amendIncome(null);
    expect(method().value).toBe("none");

    press("Save");

    await closed();
    expect(await sentIncome(sent("PUT /incomes/2"))).not.toHaveProperty("method");
  });

  it("can set it back to not informed", async () => {
    const { sent } = await amendIncome({ type: "pix" });
    pick("Payment method", "Not informed");

    press("Save");

    await closed();
    expect(await sentIncome(sent("PUT /incomes/2"))).not.toHaveProperty("method");
  });
});
