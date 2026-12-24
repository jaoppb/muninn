// The payment methods a person can choose. A card expense records none: it names the card.
import type { Schemas } from "../../api/client.ts";

type Recorded = Schemas["PaymentMethodBody"]["type"];
type Method = Recorded | "credit_card";
type MethodInput = Schemas["PaymentMethodInput"];

const recordedMethods: readonly Recorded[] = ["pix", "boleto", "debit", "cash", "ted"];
const expenseMethods: readonly Method[] = [...recordedMethods, "credit_card"];
// Money is not received by debit, nor on a card.
const incomeMethods: readonly Method[] = recordedMethods.filter((method) => method !== "debit");

const methodsFor = (kind: "expense" | "income"): readonly Method[] =>
  kind === "expense" ? expenseMethods : incomeMethods;

// Only a boleto holds a due date.
function methodInput(method: Recorded, dueDate: string | undefined): MethodInput {
  if (method === "boleto" && dueDate !== undefined) {
    return { type: method, dueDate };
  }
  return { type: method };
}

export { type Method, methodInput, methodsFor, type Recorded, recordedMethods };
