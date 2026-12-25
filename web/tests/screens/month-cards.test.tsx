import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { looked } from "./look.ts";
import { december, dollars, money, monthKey, reais, report, visit } from "./month-support.tsx";

const overdueNote = /^Overdue since 12\/18/u;
const itauRow = /Itaú card/u;
const paidDay = /Inter card, R\$500\.00, paid/u;
const nubankCard = /Nubank da Ana/u;
const creditDay = /Credit card, R\$0\.00, paid/u;
const creditRow = /Credit card/u;

const bank = looked({ id: "n1", name: "Nubank", icon: "brand-nubank", archivedAt: null });
const named = (id: string, name: string) => looked({ id, name, archivedAt: null });
const paying = (id: string, name: string) => ({ ...named(id, name), bank });

const due = (name: string, dueDate: string, outstanding: number, status = "closed") => ({
  card: paying(name, name),
  period: { firstDay: "2026-11-10", closingDate: "2026-12-10" },
  month: "2026-12",
  dueDate,
  status,
  amounts: {
    total: money(50_000),
    paid: money(50_000 - outstanding),
    outstanding: money(outstanding),
  },
});

const spent = { card: paying("c1", "Nubank da Ana"), amount: money(234_030) };
const paidOut = { card: paying("c1", "Nubank da Ana"), amount: money(98_000) };

const detailed = {
  ...reais,
  statementsDue: [
    due("Inter card", "2026-12-05", 0, "paid"),
    due("Itaú card", "2026-12-18", 21_460, "partly_paid"),
    due("Nubank card", "2999-12-30", 64_230, "open"),
  ],
  byCard: [spent],
  byMethod: [{ method: "credit_card", amount: money(234_030) }],
  leftAccounts: {
    total: money(180_000),
    byCard: [paidOut],
    byMethod: [{ method: "pix", amount: money(82_000) }],
    byTag: { tags: [], overlap: false, untagged: money(180_000) },
  },
  transfers: [
    {
      id: "x",
      date: "2026-12-22",
      value: money(50_000),
      source: named("a", "Conta corrente"),
      destination: named("b", "Poupança"),
    },
  ],
};

const visited = (section: unknown = detailed) =>
  visit({
    [monthKey(december)]: report(december, section),
    "GET /accounts": { status: 200, body: { items: [], next: null } },
  });

const blockOf = async (name: string) =>
  within((await screen.findByRole("heading", { name })).closest("section") as HTMLElement);

beforeEach(() => {
  localStorage.clear();
});

describe("the statements due in a month", () => {
  it("says what is left to pay and what was paid, with no accessibility violations", async () => {
    const { container } = visited();

    expect(await screen.findByText("Left to pay in December")).toBeTruthy();
    expect(screen.getByText("R$856.90")).toBeTruthy();
    expect(screen.getByText("R$643.10 already paid")).toBeTruthy();
    expect(await violations(container)).toEqual([]);
  });

  it("lists what is owed, saying what is overdue, and links to the statement", async () => {
    visited();

    const owed = await blockOf("To pay");

    expect(owed.getAllByRole("link")).toHaveLength(2);
    expect(owed.getByText(overdueNote)).toBeTruthy();
    expect(owed.getByRole("link", { name: itauRow }).getAttribute("href")).toBe(
      "/cards?card=Itaú card&statement=2026-12-10",
    );
  });

  it("marks the due days of the calendar", async () => {
    visited();

    const calendar = await screen.findByRole("table", { name: "Due dates in December 2026" });

    expect(within(calendar).getByRole("img", { name: paidDay })).toBeTruthy();
  });

  it("says when nothing is due", async () => {
    visited({ ...detailed, statementsDue: [] });

    expect(await screen.findByText("Nothing is due this month")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Nothing due in December" })).toBeTruthy();
  });

  it("counts nothing owed for a statement paid past its total", async () => {
    const surplus = { ...due("Early card", "2026-12-28", -10_000, "open") };
    visited({ ...detailed, statementsDue: [...detailed.statementsDue, surplus] });

    expect(await screen.findByText("R$856.90")).toBeTruthy();
    expect(screen.getByText("R$1,243.10 already paid")).toBeTruthy();
  });
});

// Refunds took it below zero: nothing was paid on it and nothing is owed.
const credit = {
  ...due("Credit card", "2026-12-28", 0),
  status: "paid",
  amounts: { total: money(-5000), paid: money(0), outstanding: money(-5000) },
};

describe("a statement below zero in the month", () => {
  const withCredit = { ...detailed, statementsDue: [...detailed.statementsDue, credit] };

  it("is marked in the calendar with nothing owed", async () => {
    visited(withCredit);

    const calendar = await screen.findByRole("table", { name: "Due dates in December 2026" });

    expect(within(calendar).getByRole("img", { name: creditDay })).toBeTruthy();
  });

  it("is not to pay and leaves both sums as they are", async () => {
    visited(withCredit);

    const owed = await blockOf("To pay");

    expect(owed.getAllByRole("link")).toHaveLength(2);
    expect(owed.queryByRole("link", { name: creditRow })).toBeNull();
    expect(screen.getByText("R$856.90")).toBeTruthy();
    expect(screen.getByText("R$643.10 already paid")).toBeTruthy();
  });
});

describe("a month with more than what is due", () => {
  it("leaves out a second currency with nothing due", async () => {
    visit({
      [monthKey(december)]: report(december, detailed, dollars),
      "GET /accounts": { status: 200, body: { items: [], next: null } },
    });

    expect(await screen.findAllByText("Left to pay in December")).toHaveLength(1);
  });

  it("shows a month that only has something to pay", async () => {
    const quiet = { ...detailed, income: money(0), expenses: money(0) };
    visited(quiet);

    expect(await screen.findByText("Left to pay in December")).toBeTruthy();
  });
});

describe("the two readings of a month", () => {
  it("shows what was spent, and on request what left the accounts", async () => {
    visited();
    expect((await blockOf("By card")).getByText("R$2,340.30")).toBeTruthy();
    expect((await blockOf("By method")).getByText("Credit card")).toBeTruthy();

    fireEvent.click(screen.getByRole("radio", { name: "Left the accounts" }));

    expect((await blockOf("By card")).getByText("R$980.00")).toBeTruthy();
    expect((await blockOf("By method")).getByText("Pix")).toBeTruthy();
    expect((await blockOf("By card")).getByText(nubankCard)).toBeTruthy();
  });

  it("lists the transfers apart", async () => {
    visited();

    const moved = await blockOf("Transfers");

    expect(moved.getByText("Conta corrente to Poupança")).toBeTruthy();
    expect(moved.getByText("12/22 · Transfer")).toBeTruthy();
  });
});
