import { fireEvent, screen } from "@testing-library/preact";
import { card, reais } from "./cards-support.tsx";
import {
  december,
  detail,
  purchase,
  stated,
  statementKey,
  summary,
} from "./statements-support.tsx";
import { answer, type Routes } from "./support.tsx";

const balance = (refunded: number, refundable: number) => ({
  refunded: reais(refunded),
  refundable: reais(refundable),
});

// A purchase of R$599.60 in 4 installments, of which `refunded` came back.
const bought = (refunded = 0, installments = 4) => ({
  id: "e1",
  value: reais(59_960),
  date: "2026-11-15",
  paidFrom: {
    type: "credit_card",
    cardId: "c1",
    installments: { count: installments, cancelledAfter: null },
    statement: { closingDate: "2999-12-21", month: "2999-12" },
    refunds: balance(refunded, 59_960 - refunded),
  },
  placeId: "p",
  note: null,
  tagIds: [],
  voidedAt: null,
  version: 1,
});

const refund = (more: Record<string, unknown> = {}) => ({
  id: "r1",
  expenseId: "e1",
  cardId: "c1",
  value: reais(3000),
  date: "2026-11-20",
  installmentRefund: "spread",
  note: "Returned",
  statement: { closingDate: "2999-12-21", month: "2999-12" },
  voidedAt: null,
  version: 5,
  ...more,
});

const line = (more: Record<string, unknown> = {}) => ({
  id: "r1",
  expenseId: "e1",
  date: "2026-11-20",
  amount: reais(3000),
  credit: reais(3000),
  ...more,
});

const line599 = (refunded: number) =>
  purchase("e1", { refunds: balance(refunded, 59_960 - refunded) });

// The Cards page on the open statement, holding the purchase above.
function openStatement(more: Record<string, unknown> = {}, routes: Routes = {}) {
  const open = detail(december, { purchases: [line599(0)], ...more });
  return stated(
    {
      [statementKey(december.period.closingDate)]: answer(open),
      "GET /cards/c1": answer(card("c1", "Nubank da Ana", { installmentRefund: "cancel_last" })),
      "GET /expenses/e1": answer(bought()),
      "GET /refunds/r1": answer(refund()),
      ...routes,
    },
    `/cards?card=c1&statement=${december.period.closingDate}`,
  );
}

async function pick(row: string, action: string): Promise<void> {
  const more = await screen.findByRole("button", { name: `Actions for ${row}` });
  more.focus();
  fireEvent.click(more);
  fireEvent.click(screen.getByRole("menuitem", { name: action }));
}

const credit = summary("2999-12-21", "2999-12-28", { status: "open", total: -5000 });

export { bought, credit, line, line599, openStatement, pick, refund };
