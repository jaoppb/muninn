// What a refund adds to the "Amend entry" dialog of a card purchase.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney } from "../../i18n/money.ts";
import type { Item } from "../entries/requests.ts";
import { refundable, refundedOf } from "../refunds/refunded.ts";
import type { Amending } from "./use-amend.ts";

// Said up front: what a refund holds in place.
function Held({ entry }: { entry: Item }): VNode | null {
  const { locale, t } = useI18n();
  const refunded = refundedOf(entry);
  return refunded === undefined ? null : (
    <Alert kind="info" message={t("refunds.holds", { amount: formatMoney(refunded, locale) })} />
  );
}

function RefundButton({ amend }: { amend: Amending }): VNode | null {
  const { t } = useI18n();
  return refundable(amend.entry) ? (
    <Button variant="secondary" block={true} onClick={amend.onRefund}>
      {t("refunds.action")}
    </Button>
  ) : null;
}

export { Held, RefundButton };
