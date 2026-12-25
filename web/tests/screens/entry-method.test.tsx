import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { choose, expense, fromAccount, income, listed, queryOf, show } from "./entries-support.tsx";
import { answer, status } from "./support.tsx";
import { inDialog, offered, pick } from "./transfers-support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const sentBody = async (requests: Request[]) =>
  (await requests.at(-1)?.clone().json()) as { paidFrom: { method?: unknown } };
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

async function add(routes = {}) {
  const app = show({ "POST /expenses": answer({}, status.created), ...routes });
  const [button] = await screen.findAllByRole("button", { name: "Add" });
  fireEvent.click(button as HTMLElement);
  await screen.findByRole("dialog", { name: "Add entry" });
  await ready();
  return app;
}

async function fill(): Promise<void> {
  fireEvent.input(inDialog().getByLabelText("Amount"), { target: { value: "5.00" } });
  const place = inDialog().getByRole("combobox", { name: "Place" });
  fireEvent.input(place, { target: { value: "padaria central" } });
  await inDialog().findAllByRole("option");
  fireEvent.keyDown(place, { key: "Enter" });
}

const incomeOffer = ["Not informed", "Pix", "boleto", "Cash", "TED", "Payroll"];

describe("the payment method of a new entry", () => {
  it("offers the methods of the kind, Pix first and preselected", async () => {
    await add();

    expect(method().value).toBe("pix");
    expect(offered("Payment method")).toEqual([
      "Pix",
      "boleto",
      "Debit",
      "Cash",
      "TED",
      "Credit card",
    ]);
    fireEvent.click(inDialog().getByRole("radio", { name: "Income" }));
    expect(offered("Payment method")).toEqual(incomeOffer);
  });

  it("remembers the method saved for that kind", async () => {
    const { sent } = await add();
    await fill();
    pick("Payment method", "Debit");

    press("Save");

    await closed();
    expect((await sentBody(sent("POST /expenses"))).paidFrom.method).toEqual({ type: "debit" });
    fireEvent.click(screen.getAllByRole("button", { name: "Add" })[0] as HTMLElement);
    await ready();
    expect(method().value).toBe("debit");
    fireEvent.click(inDialog().getByRole("radio", { name: "Income" }));
    expect(method().value).toBe("none");
  });

  it("can be chosen with the keyboard", async () => {
    await add();

    fireEvent.keyDown(method(), { key: "ArrowDown" });
    fireEvent.keyDown(method(), { key: "ArrowDown" });
    fireEvent.keyDown(method(), { key: "Enter" });

    expect(method().value).toBe("boleto");
    expect(inDialog().queryByRole("listbox", { name: "Payment method" })).toBeNull();
  });

  it("closes the list on Escape and keeps the dialog", async () => {
    await add();
    fireEvent.keyDown(method(), { key: "ArrowDown" });

    fireEvent.keyDown(method(), { key: "Escape" });

    expect(inDialog().queryByRole("listbox", { name: "Payment method" })).toBeNull();
    expect(method().value).toBe("pix");
  });
});

describe("a boleto", () => {
  it("may carry a due date", async () => {
    const { sent, container } = await add();
    await fill();
    expect(inDialog().queryByLabelText("Due date (optional)")).toBeNull();
    pick("Payment method", "boleto");
    fireEvent.input(inDialog().getByLabelText("Due date (optional)"), {
      target: { value: "01/05/2027" },
    });
    expect(await violations(container)).toEqual([]);

    press("Save");

    await closed();
    expect((await sentBody(sent("POST /expenses"))).paidFrom.method).toEqual({
      type: "boleto",
      dueDate: "2027-01-05",
    });
  });

  it("sends none when the field is empty", async () => {
    const { sent } = await add();
    await fill();
    pick("Payment method", "boleto");

    press("Save");

    await closed();
    expect((await sentBody(sent("POST /expenses"))).paidFrom.method).toEqual({ type: "boleto" });
  });

  it("refuses text that is not a date", async () => {
    const { sent } = await add();
    await fill();
    pick("Payment method", "boleto");
    fireEvent.input(inDialog().getByLabelText("Due date (optional)"), {
      target: { value: "13/45" },
    });

    press("Save");

    expect(await inDialog().findByText("Enter a valid date.")).toBeTruthy();
    expect(sent("POST /expenses")).toHaveLength(0);
  });
});

describe("amending the payment method", () => {
  it("asks for one when the entry records none", async () => {
    const { sent } = show({
      "GET /entries": listed([expense("1", { paidFrom: fromAccount(null) }), income("2")]),
      "PUT /expenses/1": answer({}),
    });
    await choose("Padaria Central", "Amend");
    await screen.findByRole("dialog", { name: "Amend entry" });
    await ready();
    expect(method().value).toBe("");

    press("Save");

    expect(await inDialog().findByText("Choose a payment method.")).toBeTruthy();
    expect(sent("PUT /expenses/1")).toHaveLength(0);
  });

  it("keeps a stored due date", async () => {
    const boleto = { type: "boleto", dueDate: "2027-01-05" };
    const { sent } = show({
      "GET /entries": listed([expense("1", { paidFrom: fromAccount(boleto) }), income("2")]),
      "PUT /expenses/1": answer({}),
    });
    await choose("Padaria Central", "Amend");
    await screen.findByRole("dialog", { name: "Amend entry" });
    await ready();

    press("Save");

    await closed();
    expect((await sentBody(sent("PUT /expenses/1"))).paidFrom.method).toEqual(boleto);
  });
});

describe("filtering by payment method", () => {
  it("offers payroll", async () => {
    const { sent } = show();
    await screen.findByText("Padaria Central");

    fireEvent.click(screen.getByRole("button", { name: "Method: All" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Payroll" }));

    await waitFor(() =>
      expect(queryOf(sent("GET /entries").at(-1)).getAll("method")).toEqual(["payroll"]),
    );
  });

  it("writes each to the address and sends it", async () => {
    const { sent } = show();
    await screen.findByText("Padaria Central");

    fireEvent.click(screen.getByRole("button", { name: "Method: All" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Pix" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "No method" }));

    await waitFor(() =>
      expect(queryOf(sent("GET /entries").at(-1)).getAll("method")).toEqual(["pix", "none"]),
    );
    expect(new URLSearchParams(location.search).getAll("method")).toEqual(["pix", "none"]);
  });
});
