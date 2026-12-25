// The income, expenses and balance of one currency.
import type { VNode } from "preact";
import { StatCard } from "../../components/molecules/stat-card.tsx";
import { entriesHref } from "./links.ts";
import type { Currency } from "./requests.ts";

interface Props {
  section: Currency;
  month: string;
  // The accounts that narrow a link to this currency, when there are several.
  accountIds: readonly string[];
}

function Totals({ section, month, accountIds }: Props): VNode {
  return (
    <div class="grid gap-3 lg:grid-cols-3">
      <StatCard
        kind="income"
        amount={section.totals.income}
        href={entriesHref(month, { kind: "income", accountIds })}
      />
      <StatCard
        kind="expenses"
        amount={section.totals.expenses}
        href={entriesHref(month, { kind: "expense", accountIds })}
      />
      <StatCard kind="balance" amount={section.totals.net} />
    </div>
  );
}

export { Totals };
