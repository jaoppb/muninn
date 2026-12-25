// The calls about the refunds of card purchases (ADR 0017).
import { type Api, type Outcome, type Schemas, seenParams } from "../../api/client.ts";

type Refund = Schemas["RefundResource"];
type NewRefund = Schemas["RegisterRefundBody"];
type RefundValues = Schemas["AmendRefundBody"];
type Purchase = Schemas["ExpenseResource"];
type Rule = Schemas["InstallmentRefundKey"];

// All refunds of one purchase share a version: read again before each change.
function readRefund(api: Api, id: string): Promise<Outcome<Refund>> {
  return api.send((http) => http.GET("/refunds/{id}", { params: { path: { id } } }));
}

function readPurchase(api: Api, id: string): Promise<Outcome<Purchase>> {
  return api.send((http) => http.GET("/expenses/{id}", { params: { path: { id } } }));
}

function registerRefund(api: Api, body: NewRefund): Promise<Outcome<Refund>> {
  return api.send((http) => http.POST("/refunds", { body }));
}

function amendRefund(api: Api, seen: Refund, body: RefundValues): Promise<Outcome<Refund>> {
  return api.send((http) => http.PUT("/refunds/{id}", { params: seenParams(seen), body }));
}

function voidRefund(api: Api, seen: Refund): Promise<Outcome<Refund>> {
  return api.send((http) => http.PUT("/refunds/{id}/voided", { params: seenParams(seen) }));
}

export {
  amendRefund,
  type Purchase,
  type Refund,
  type Rule,
  readPurchase,
  readRefund,
  registerRefund,
  voidRefund,
};
