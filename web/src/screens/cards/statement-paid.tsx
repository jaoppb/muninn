// What was paid on a statement: ahead of its closing, or over what it owes.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import type { Statement } from "./statement-requests.ts";

// A statement below zero keeps its credit look, so its line only says what was paid.
function keyOf({ status, amounts }: Statement) {
  const open = status === "open";
  const { total, outstanding } = amounts;
  if (total.minorUnits < 0) {
    return "statement.paid_early";
  }
  if (outstanding.minorUnits < 0) {
    return open ? "statement.early_surplus" : "statement.paid_surplus";
  }
  if (!open) {
    return "statement.paid_of";
  }
  return outstanding.minorUnits === 0 ? "statement.early_nothing_left" : "statement.early_left";
}

function Paid({ statement }: { statement: Statement }): VNode | null {
  const { locale, t } = useI18n();
  const { total, paid, outstanding } = statement.amounts;
  if (paid.minorUnits <= 0) {
    return null;
  }
  const money = (sum: Money): string => formatMoney(sum, locale);
  return (
    <p class="text-body text-text-secondary">
      {t(keyOf(statement), {
        paid: money(paid),
        total: money(total),
        left: money(outstanding),
        extra: money({ ...outstanding, minorUnits: -outstanding.minorUnits }),
      })}
    </p>
  );
}

export { Paid };
