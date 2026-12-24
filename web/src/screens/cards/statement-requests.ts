// The calls about the statements of a card (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import { everyPage } from "../organize/every-page.ts";

type Summary = Schemas["StatementSummaryResource"];
type Statement = Schemas["StatementResource"];
type NewPayment = Omit<Schemas["PayStatementBody"], "version">;
type Payment = Schemas["PaymentResource"];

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

const at = ({ cardId, statement }: Seen) => ({
  params: { path: { id: cardId, closing: statement.closingDate } },
});

function payStatement(api: Api, seen: Seen, payment: NewPayment): Promise<Outcome<Statement>> {
  const body = { ...payment, version: seen.statement.version };
  return api.send((http) =>
    http.POST("/cards/{id}/statements/{closing}/pay", { ...at(seen), body }),
  );
}

function voidPayment(api: Api, seen: Seen, paymentId: string): Promise<Outcome<Statement>> {
  const body = { paymentId, version: seen.statement.version };
  return api.send((http) =>
    http.POST("/cards/{id}/statements/{closing}/void-payment", { ...at(seen), body }),
  );
}

function changeDueDate(api: Api, seen: Seen, dueDate: string): Promise<Outcome<Statement>> {
  const body = { dueDate, version: seen.statement.version };
  return api.send((http) =>
    http.POST("/cards/{id}/statements/{closing}/change-due-date", { ...at(seen), body }),
  );
}

export {
  type Asked,
  changeDueDate,
  listStatements,
  type Payment,
  type Purchase,
  payStatement,
  readStatement,
  type Seen,
  type Statement,
  type Summary,
  voidPayment,
};
