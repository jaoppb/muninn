// The Figma `Payment icon`: fixed per method, always beside the method's written name.
import {
  ArrowLeftRight,
  Banknote,
  Barcode,
  BriefcaseBusiness,
  CreditCard,
  type LucideIcon,
  WalletCards,
} from "lucide-preact";
import type { VNode } from "preact";
import type { Schemas } from "../../api/client.ts";

type Method = Schemas["PaymentMethodBody"]["type"] | "credit_card";

const drawings: Readonly<Record<Exclude<Method, "pix" | "credit_card">, LucideIcon>> = {
  boleto: Barcode,
  debit: WalletCards,
  cash: Banknote,
  ted: ArrowLeftRight,
  payroll: BriefcaseBusiness,
};

// 24px: the Pix symbol is not to be drawn smaller, and it keeps the file's own colour and shape.
function PaymentIcon({ method }: { method: Method }): VNode {
  if (method === "pix") {
    return (
      <img
        aria-hidden="true"
        class="size-6 shrink-0"
        width="24"
        height="24"
        src="/brands/pix.svg"
        alt=""
      />
    );
  }
  const Drawing = method === "credit_card" ? CreditCard : drawings[method];
  return <Drawing aria-hidden="true" class="size-6 shrink-0" />;
}

export { PaymentIcon };
