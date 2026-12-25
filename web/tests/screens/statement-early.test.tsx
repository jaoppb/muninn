import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { page, reais } from "./cards-support.tsx";
import {
  detail,
  heading,
  inDialog,
  press,
  stated,
  statementKey,
  statementsKey,
  summary,
} from "./statements-support.tsx";
import { answer, refusal, status } from "./support.tsx";

interface Sums {
  status?: string;
  total?: number;
  paid?: number;
}

const closing = "2999-12-21";
const payKey = `POST /cards/c1/statements/${closing}/payments`;
const voidKey = `PUT /cards/c1/statements/${closing}/payments/y/voided`;

const current = ({ status: state = "open", total = 98_000, paid = 0 }: Sums = {}) =>
  summary(closing, "2999-12-28", { status: state, total, paid });

const payment = (date = "2999-12-01") => ({
  id: "y",
  accountId: "a",
  amount: reais(30_000),
  date,
  carried: null,
});

beforeEach(() => {
  localStorage.clear();
});

async function shown(sums: Sums = {}, more: Record<string, unknown> = {}, routes = {}) {
  const one = current(sums);
  const app = stated({
    [statementsKey]: page([one]),
    [statementKey(closing)]: answer(detail(one, more)),
    ...routes,
  });
  await heading("December statement");
  await screen.findByRole("heading", { name: "Purchases" });
  return app;
}

const button = (name: string) => screen.queryByRole("button", { name });
const click = (name: string): void => {
  fireEvent.click(screen.getByRole("button", { name }));
};
const title = "Pay December statement early";

async function paying(routes = {}) {
  const app = await shown({}, {}, routes);
  click("Pay early");
  await screen.findByRole("dialog", { name: title });
  return app;
}

describe("paying the open statement early", () => {
  it("asks for account, amount and date, saying from which day, with no carry", async () => {
    await paying();

    expect(inDialog().getByText("From 11/21 to today.")).toBeTruthy();
    const note = "Not a new expense. It frees your limit now; the statement still closes on 12/21.";
    expect(inDialog().getByText(note)).toBeTruthy();
    fireEvent.input(inDialog().getByLabelText("Amount"), { target: { value: "100.00" } });
    expect(inDialog().queryByLabelText("Carry to January, with interest")).toBeNull();
    expect(await violations(document.body)).toEqual([]);
  });

  it("pays part of what is left and says it was done", async () => {
    const { sent } = await paying({ [payKey]: answer(detail(current({ paid: 10_000 }))) });
    fireEvent.input(inDialog().getByLabelText("Amount"), { target: { value: "100.00" } });

    press("Pay");

    expect(await screen.findByText("Early payment made")).toBeTruthy();
    const body = (await sent(payKey)[0]?.clone().json()) as Record<string, unknown>;
    expect(body).toMatchObject({ accountId: "a", amount: reais(10_000) });
    expect(body).not.toHaveProperty("carry");
  });

  it("says at the date field that the date is outside the statement", async () => {
    await paying({ [payKey]: refusal(status.conflict, "payment_date_outside_statement") });

    press("Pay");

    const said = "Date the payment from the statement's first day up to today.";
    expect(await inDialog().findByText(said)).toBeTruthy();
    expect(inDialog().getByLabelText("Date").getAttribute("aria-invalid")).toBe("true");
  });

  it.each([
    ["nothing on it", { total: 0 }],
    ["paid in full", { paid: 98_000 }],
    ["in credit", { total: -5000 }],
  ])("offers nothing on an open statement with %s", async (_, sums) => {
    await shown(sums);

    expect(button("Pay early")).toBeNull();
    expect(button("Pay statement")).toBeNull();
  });

  it("offers nothing on a later statement", async () => {
    const later = summary("3000-01-21", "3000-01-28", { status: "open", total: 5000 });
    stated(
      {
        [statementsKey]: page([later, current()]),
        [statementKey("3000-01-21")]: answer(detail(later)),
      },
      `/cards?card=c1&statement=${later.period.closingDate}`,
    );
    await heading("January statement");

    expect(button("Pay early")).toBeNull();
  });
});

describe("what a statement says was paid on it", () => {
  it.each([
    [{ paid: 30_000 }, "R$300.00 paid early · R$680.00 left"],
    [{ paid: 98_000 }, "R$980.00 paid early · nothing left"],
    [
      { total: 20_000, paid: 30_000 },
      "R$300.00 paid early · R$100.00 more than owed, comes off the next statement",
    ],
    [
      { status: "paid", total: 20_000, paid: 30_000 },
      "R$300.00 paid · R$100.00 more than owed, comes off the next statement",
    ],
    [{ total: -5000, paid: 30_000 }, "R$300.00 paid early"],
    [{ status: "paid", paid: 98_000 }, "R$980.00 paid of R$980.00"],
  ])("for %o", async (sums, said) => {
    await shown(sums);

    expect(screen.getByText(said)).toBeTruthy();
  });

  it.each(["open", "paid"])("notes an early payment on a %s statement", async (state) => {
    await shown({ status: state, paid: 30_000 }, { payments: [payment()] });

    expect(await screen.findByText("12/01 · early")).toBeTruthy();
  });

  it("notes nothing on a payment dated from the closing date on", async () => {
    await shown({ status: "paid", paid: 30_000 }, { payments: [payment(closing)] });

    expect(await screen.findByText("12/21")).toBeTruthy();
  });
});

async function voiding(sums: Sums, next?: Sums) {
  const one = current({ paid: 30_000, ...sums });
  const after = next && summary("3000-01-21", "3000-01-28", { status: "open", total: 0, ...next });
  stated(
    {
      [statementsKey]: page(after ? [after, one] : [one]),
      [statementKey(closing)]: answer(detail(one, { payments: [payment()] })),
      [voidKey]: answer(detail(one)),
    },
    `/cards?card=c1&statement=${closing}`,
  );
  fireEvent.click(await screen.findByRole("button", { name: "Actions for Conta corrente" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Void" }));
  await screen.findByRole("dialog", { name: "Void payment" });
}

const start =
  "Void this payment of R$300.00? The statement owes it again and the account balance is restored.";
const end = "This cannot be undone.";
const passed = `${start} R$100.00 of it went to the January statement, which`;

describe("voiding an early payment", () => {
  it.each([
    ["the statement is open", { total: 20_000 }],
    ["nothing went over", { status: "paid", total: 30_000 }],
  ])("asks as for any payment while %s", async (_, sums) => {
    await voiding(sums);

    expect(inDialog().getByText(`${start} ${end}`)).toBeTruthy();
  });

  it("warns that the next statement will owe again what had passed to it", async () => {
    await voiding({ status: "paid", total: 20_000 });

    expect(inDialog().getByText(`${passed} will owe it again. ${end}`)).toBeTruthy();
    press("Void");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("says so when that next statement is already paid", async () => {
    await voiding({ status: "paid", total: 20_000 }, { status: "paid", total: 5000 });

    const said = `${passed} is already paid and will have an amount to pay again. ${end}`;
    expect(inDialog().getByText(said)).toBeTruthy();
  });
});
