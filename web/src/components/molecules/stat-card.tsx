import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { card, focusRing } from "../shared/classes.ts";

type Kind = "income" | "expenses" | "balance";

const tones: Record<Kind, string> = {
  income: "text-money-income",
  expenses: "text-money-expense",
  balance: "text-text-primary",
};

interface Props {
  kind: Kind;
  amount: Money;
  // Where its entries are listed.
  href?: string;
}

// A month total.
function StatCard({ kind, amount, href }: Props): VNode {
  const { locale, t } = useI18n();
  return (
    <div class={`${card} flex flex-col items-start gap-1 bg-bg-surface`}>
      <p class="text-label text-text-secondary">{t(`stat.${kind}`)}</p>
      <p class={`text-amount-large tabular-nums ${tones[kind]}`}>{formatMoney(amount, locale)}</p>
      {href === undefined ? null : (
        <a href={href} class={`rounded-sm text-label text-accent-text ${focusRing}`}>
          {t("stat.view_entries")}
        </a>
      )}
    </div>
  );
}

export { StatCard };
