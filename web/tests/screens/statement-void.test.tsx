import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { reais } from "./cards-support.tsx";
import { detail, inDialog, november, press, stated, statementKey } from "./statements-support.tsx";
import { answer, refusal, status } from "./support.tsx";

const voidKey = "PUT /cards/c1/statements/2026-11-21/payments/y/voided";
const plain =
  "Void this payment of R$500.00? The statement owes it again and the account balance is restored. This cannot be undone.";
const carrying =
  "Void this payment of R$500.00? The statement owes it again, the R$507.20 leave the December statement and the account balance is restored. This cannot be undone.";

const payment = (more: Record<string, unknown> = {}) => ({
  id: "y",
  accountId: "a",
  amount: reais(50_000),
  date: "2026-11-23",
  carried: null,
  ...more,
});

const paid = (more: Record<string, unknown> = {}) =>
  answer(detail(november, { payments: [payment(more)] }));

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

async function voiding(routes = {}, more: Record<string, unknown> = {}) {
  const app = stated({ [statementKey(november.period.closingDate)]: paid(more), ...routes });
  const name = "Actions for Conta corrente";
  fireEvent.click(await screen.findByRole("button", { name }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Void" }));
  await screen.findByRole("dialog", { name: "Void payment" });
  return app;
}

describe("voiding a statement payment", () => {
  it("asks first, with no accessibility violations, then says it was done", async () => {
    const { sent } = await voiding({ [voidKey]: answer(detail(november)) });
    expect(inDialog().getByText(plain)).toBeTruthy();
    expect(await violations(document.body)).toEqual([]);

    press("Void");

    await closed();
    expect(await screen.findByText("Payment voided")).toBeTruthy();
    expect(sent(voidKey)[0]?.headers.get("If-Match")).toBe('"3"');
  });

  it("says what leaves the next statement when something was carried", async () => {
    await voiding({}, { carried: reais(50_720) });

    expect(inDialog().getByText(carrying)).toBeTruthy();
  });

  it("says why when the next statement is paid", async () => {
    await voiding({ [voidKey]: refusal(status.conflict, "next_statement_paid") });

    press("Void");

    const said = "Void the payment of the next statement first.";
    expect(await inDialog().findByText(said)).toBeTruthy();
  });
});
