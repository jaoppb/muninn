// The payment methods a person can choose. A card expense records none (#42 adds the card).
import type { Schemas } from "../../api/client.ts";

type Method = Schemas["PaymentMethodBody"]["type"];
type MethodInput = Schemas["PaymentMethodInput"];

const expenseMethods: readonly Method[] = ["pix", "boleto", "debit", "cash", "ted"];
// Money is not received by debit.
const incomeMethods: readonly Method[] = expenseMethods.filter((method) => method !== "debit");

const methodsFor = (kind: "expense" | "income"): readonly Method[] =>
  kind === "expense" ? expenseMethods : incomeMethods;

// Only a boleto holds a due date.
function methodInput(method: Method, dueDate: string | undefined): MethodInput {
  if (method === "boleto" && dueDate !== undefined) {
    return { type: method, dueDate };
  }
  return { type: method };
}

export { expenseMethods, type Method, methodInput, methodsFor };
