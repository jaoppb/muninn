import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { reais } from "./cards-support.tsx";
import {
  detail,
  dueKey,
  fill,
  heading,
  inDialog,
  november,
  payKey,
  press,
  stated,
  statementKey,
  statementsKey,
  summary,
} from "./statements-support.tsx";
import { answer, refusal, status } from "./support.tsx";

const serverError = 500;
const carriedName = /October statement balance/u;
const julyBalance = /July statement balance/u;
const installmentNote = /installment 1 of 4/u;
const tomorrow = /^Closes tomorrow/u;

beforeEach(() => {
  localStorage.clear();
});

const body = async (requests: Request[]) =>
  (await requests.at(-1)?.clone().json()) as Record<string, unknown>;
const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const button = (name: string) => screen.queryByRole("button", { name });
const press1 = (name: string): void => {
  fireEvent.click(screen.getByRole("button", { name }));
};

describe("the statements of a card", () => {
  it("shows the oldest closed one still owing, with no accessibility violations", async () => {
    const { container } = stated();

    expect(await heading("November statement")).toBeTruthy();

    expect(await screen.findByText("Padaria Central")).toBeTruthy();
    expect(screen.getByText("Closed")).toBeTruthy();
    expect(screen.getByText("Closed on 11/21 · due 11/28")).toBeTruthy();
    expect(screen.getByText("R$4,300.10 of R$5,000.00")).toBeTruthy();
    expect(screen.getByText(installmentNote)).toBeTruthy();
    expect(button("Pay statement")).toBeTruthy();
    expect(await violations(container)).toEqual([]);
  });

  it("moves to the next one, which is open and takes no payment", async () => {
    stated();
    await heading("November statement");

    press1("Next statement");

    expect(await heading("December statement")).toBeTruthy();
    expect(await screen.findByText("No purchases on this statement yet.")).toBeTruthy();
    expect(screen.getByText("Total so far")).toBeTruthy();
    expect(button("Pay statement")).toBeNull();
    expect(new URLSearchParams(location.search).get("statement")).toBe("2999-12-21");
  });
});

describe("the lines of a statement", () => {
  it("opens the current one when nothing is owed, saying it closes tomorrow", async () => {
    const day = new Date();
    day.setDate(day.getDate() + 1);
    const date = `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
    const open = summary(date, date, { status: "open", total: 0 });
    stated({
      [statementsKey]: answer({ items: [open], next: null }),
      [statementKey(date)]: answer(detail(open, { purchases: [] })),
    });

    expect(await screen.findByText(tomorrow)).toBeTruthy();
  });

  it("shows what was carried and the payments, saying where the carry went", async () => {
    const partly = summary("2026-11-21", "2026-11-28", {
      status: "partly_paid",
      total: 98_000,
      paid: 50_000,
    });
    const payment = {
      id: "y",
      accountId: "a",
      amount: reais(50_000),
      date: "2026-11-23",
      carried: reais(50_720),
    };
    stated({
      [statementKey(november.period.closingDate)]: answer(
        detail(partly, { payments: [payment], carried: { line: reais(12_000), credit: reais(0) } }),
      ),
    });

    expect(await screen.findByText("Partly paid")).toBeTruthy();
    expect(screen.getByText("R$500.00 paid of R$980.00")).toBeTruthy();
    expect(await screen.findByRole("heading", { name: "Payments" })).toBeTruthy();
    expect(screen.getByText("11/23 · R$507.20 to December")).toBeTruthy();
    expect(screen.getByText(carriedName)).toBeTruthy();
  });

  it("offers to try again when a statement cannot be read", async () => {
    stated({ [statementsKey]: refusal(serverError, "internal_error") });

    expect(await screen.findByText("Could not load this statement.")).toBeTruthy();
    expect(button("Try again")).toBeTruthy();
  });
});

describe("the month a statement is named by", () => {
  it("names it and its neighbours as answered, whatever the card's days say now", async () => {
    const payment = {
      id: "y",
      accountId: "a",
      amount: reais(50_000),
      date: "2026-11-23",
      carried: reais(50_720),
    };
    const more = {
      neighbours: { previousMonth: "2026-07", nextMonth: "2027-02" },
      carried: { line: reais(12_000), credit: reais(0) },
    };
    stated({
      [statementKey(november.period.closingDate)]: answer(
        detail({ ...november, month: "2026-09" }, { ...more, payments: [payment] }),
      ),
    });

    expect(await heading("September statement")).toBeTruthy();
    expect(screen.getByText(julyBalance)).toBeTruthy();
    expect(screen.getByText("11/23 · R$507.20 to February")).toBeTruthy();
    press1("Pay statement");
    await screen.findByRole("dialog", { name: "Pay September statement" });
    fill("Amount", "500.00");
    expect(inDialog().getByLabelText("Carry to February, with interest")).toBeTruthy();
  });
});

async function paying(routes = {}) {
  const app = stated(routes);
  await heading("November statement");
  await screen.findByText("Padaria Central");
  press1("Pay statement");
  await screen.findByRole("dialog", { name: "Pay November statement" });
  return app;
}

describe("paying a statement", () => {
  it("pays what is left from the suggested account", async () => {
    const { sent } = await paying({ [payKey]: answer(detail(november)) });

    press("Pay");

    await closed();
    expect(await screen.findByText("Statement paid")).toBeTruthy();
    // Paid off, it stays on screen.
    expect(new URLSearchParams(location.search).get("statement")).toBe("2026-11-21");
    expect(await body(sent(payKey))).toMatchObject({
      accountId: "a",
      amount: reais(98_000),
    });
    expect(await body(sent(payKey))).not.toHaveProperty("carry");
    expect(sent(payKey)[0]?.headers.get("If-Match")).toBe('"3"');
  });

  it("asks what to carry when only part is paid", async () => {
    const { sent } = await paying({ [payKey]: answer(detail(november)) });
    expect(inDialog().queryByLabelText("Carry to December, with interest")).toBeNull();

    fill("Amount", "500.00");
    fill("Carry to December, with interest", "507.20");
    press("Pay");

    await closed();
    expect(await body(sent(payKey))).toMatchObject({
      amount: reais(50_000),
      carry: reais(50_720),
    });
  });

  it("refuses text that is not an amount to carry", async () => {
    const { sent } = await paying();
    fill("Amount", "500.00");
    fill("Carry to December, with interest", "lots");

    press("Pay");

    expect(await inDialog().findByText("Enter a valid amount.")).toBeTruthy();
    expect(sent(payKey)).toHaveLength(0);
  });

  it("says why the server refused", async () => {
    await paying({ [payKey]: refusal(412, "precondition_failed") });

    press("Pay");

    const said = "This changed somewhere else. Reload and try again.";
    expect(await inDialog().findByText(said)).toBeTruthy();
  });
});

// The server's refusals that are about one field (#161).
describe("a payment the server refuses", () => {
  it.each([
    ["payment_date_outside_statement", "Date"],
    ["carry_before_closing", "Carry to December, with interest"],
  ])("says %s at its field", async (code, field) => {
    await paying({ [payKey]: refusal(status.conflict, code) });
    fill("Amount", "500.00");
    fill("Carry to December, with interest", "507.20");

    press("Pay");

    const input = inDialog().getByLabelText(field);
    await waitFor(() => expect(input.getAttribute("aria-invalid")).toBe("true"));
    expect(inDialog().queryByRole("alert")).toBeNull();
  });
});

describe("the focus after a payment", () => {
  it("goes to the statement when the button that paid it is gone", async () => {
    const off = summary("2026-11-21", "2026-11-28", {
      status: "paid",
      total: 98_000,
      paid: 98_000,
    });
    await paying({
      [statementKey(november.period.closingDate)]: [answer(detail(november)), answer(detail(off))],
      [payKey]: answer(detail(off)),
    });

    press("Pay");

    await waitFor(() => expect(button("Pay statement")).toBeNull());
    const title = screen.getByRole("heading", { name: "November statement" });
    await waitFor(() => expect(document.activeElement).toBe(title));
  });
});

describe("the due date of one statement", () => {
  it("is changed at the version seen", async () => {
    const { sent } = stated({ [dueKey]: answer(detail(november)) });
    await heading("November statement");
    await screen.findByText("Padaria Central");
    press1("Change due date");
    await screen.findByRole("dialog", { name: "Change due date" });
    expect(inDialog().getByText("Only this statement changes. The card stays on day 30."));

    fill("New due date", "11/30/2026");
    press("Save");

    await closed();
    expect(await screen.findByText("Due date saved")).toBeTruthy();
    expect(await body(sent(dueKey))).toEqual({ dueDate: "2026-11-30" });
    expect(sent(dueKey)[0]?.headers.get("If-Match")).toBe('"3"');
  });
});
