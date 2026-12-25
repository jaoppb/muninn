// The calls about the statements of a card (ADR 0017).
import { type Api, ifMatch, type Outcome, type Schemas } from "../../api/client.ts";
import { everyPage } from "../organize/every-page.ts";

type Summary = Schemas["StatementSummaryResource"];
type Statement = Schemas["StatementResource"];
type NewPayment = Schemas["PayStatementBody"];
type Payment = Schemas["PaymentResource"];
type RefundLine = Schemas["RefundLineResource"];

type Purchase = Statement["purchases"][number];
// The dialog asked of a statement.
type Asked = "pay" | "due";

// One statement of one card, at the version that was seen.
interface Seen {
  readonly cardId: string;
  readonly statement: Statement;
}

// Latest first: those with something on them, and the open one.
function listStatements(api: Api, id: string): Promise<Outcome<Summary[]>> {
  return everyPage((query) =>
    api.send((http) => http.GET("/cards/{id}/statements", { params: { path: { id }, query } })),
  );
}

function readStatement(api: Api, id: string, closing: string): Promise<Outcome<Statement>> {
  const params = { path: { id, closing } };
  return api.send((http) => http.GET("/cards/{id}/statements/{closing}", { params }));
}

// A change to a statement, at the version that was seen.
const at = ({ cardId, statement }: Seen) => ({
  path: { id: cardId, closing: statement.period.closingDate },
  header: ifMatch(statement.version),
});

function payStatement(api: Api, seen: Seen, body: NewPayment): Promise<Outcome<Statement>> {
  return api.send((http) =>
    http.POST("/cards/{id}/statements/{closing}/payments", { params: at(seen), body }),
  );
}

function voidPayment(api: Api, seen: Seen, paymentId: string): Promise<Outcome<Statement>> {
  const { path, header } = at(seen);
  const params = { path: { ...path, paymentId }, header };
  return api.send((http) =>
    http.PUT("/cards/{id}/statements/{closing}/payments/{paymentId}/voided", { params }),
  );
}

function changeDueDate(api: Api, seen: Seen, dueDate: string): Promise<Outcome<Statement>> {
  return api.send((http) =>
    http.PUT("/cards/{id}/statements/{closing}/due-date", { params: at(seen), body: { dueDate } }),
  );
}

export {
  type Asked,
  changeDueDate,
  listStatements,
  type Payment,
  type Purchase,
  payStatement,
  type RefundLine,
  readStatement,
  type Seen,
  type Statement,
  type Summary,
  voidPayment,
};
