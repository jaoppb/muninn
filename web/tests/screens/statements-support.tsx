import { fireEvent, screen, within } from "@testing-library/preact";
import { card, page, reais, visit } from "./cards-support.tsx";
import { bakery } from "./entry-support.tsx";
import { answer, type Routes } from "./support.tsx";

const ana = card("c1", "Nubank da Ana");

interface Sums {
  status: string;
  total: number;
  paid?: number;
}

const beside = (month: string, step: number): string => {
  const moved = new Date(Date.parse(`${month}-15`));
  moved.setUTCMonth(moved.getUTCMonth() + step);
  return moved.toISOString().slice(0, 7);
};

// The first day of a statement: a month before its closing date.
const opening = (closingDate: string): string =>
  `${beside(closingDate.slice(0, 7), -1)}${closingDate.slice(7)}`;

const summary = (closingDate: string, dueDate: string, { status, total, paid = 0 }: Sums) => ({
  period: { firstDay: opening(closingDate), closingDate },
  month: dueDate.slice(0, 7),
  dueDate,
  status,
  amounts: { total: reais(total), paid: reais(paid), outstanding: reais(total - paid) },
});

const purchase = (id: string, more: Record<string, unknown> = {}) => ({
  id,
  date: "2026-11-15",
  amount: reais(14_990),
  placeId: "p",
  note: null,
  tagIds: [],
  installment: { number: 1, of: 4 },
  refunds: { refunded: reais(0), refundable: reais(59_960) },
  ...more,
});

const detail = (of: ReturnType<typeof summary>, more: Record<string, unknown> = {}) => ({
  ...of,
  purchases: [purchase("e1")],
  refunds: [],
  carried: { line: reais(0), credit: reais(0) },
  payments: [],
  neighbours: { previousMonth: beside(of.month, -1), nextMonth: beside(of.month, 1) },
  suggestedAccountId: "a",
  version: 3,
  ...more,
});

// Named by the month each is due: November is owed, December is open.
const november = summary("2026-11-21", "2026-11-28", { status: "closed", total: 98_000 });
const december = summary("2999-12-21", "2999-12-28", { status: "open", total: 0 });

const statementsKey = "GET /cards/c1/statements";
const statementKey = (closing: string) => `GET /cards/c1/statements/${closing}`;
const payKey = "POST /cards/c1/statements/2026-11-21/payments";
const dueKey = "PUT /cards/c1/statements/2026-11-21/due-date";

const stated = (routes: Routes = {}, path = "/cards") =>
  visit(
    {
      "GET /cards": page([ana]),
      "GET /places": page([bakery]),
      [statementsKey]: page([december, november]),
      [statementKey(november.period.closingDate)]: answer(detail(november)),
      [statementKey(december.period.closingDate)]: answer(detail(december, { purchases: [] })),
      ...routes,
    },
    path,
  );

const heading = (name: string) => screen.findByRole("heading", { name });
const inDialog = () => within(screen.getByRole("dialog"));
const press = (name: string): void => {
  fireEvent.click(inDialog().getByRole("button", { name }));
};
const fill = (label: string, value: string): void => {
  fireEvent.input(inDialog().getByLabelText(label), { target: { value } });
};

export {
  december,
  detail,
  dueKey,
  fill,
  heading,
  inDialog,
  november,
  payKey,
  press,
  purchase,
  stated,
  statementKey,
  statementsKey,
  summary,
};
