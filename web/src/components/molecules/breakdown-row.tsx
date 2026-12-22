import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { Icon } from "../atoms/icon.tsx";
import { focusRing } from "../shared/classes.ts";

const percent = 100;

interface Props {
  label: string;
  amount: Money;
  // Of the largest value, from 0 to 1.
  share: number;
  href: string;
}

// The total of a tag or account, linking to its entries.
function BreakdownRow({ label, amount, share, href }: Props): VNode {
  const { locale } = useI18n();
  const width = Math.min(Math.max(share, 0), 1) * percent;
  return (
    <a href={href} class={`flex flex-col gap-1 rounded-md px-4 py-2 ${focusRing}`}>
      <span class="flex items-center gap-2 text-text-primary">
        <span class="min-w-0 flex-1 text-body">{label}</span>
        <span class="text-amount tabular-nums">{formatMoney(amount, locale)}</span>
        <Icon name="chevron-right" />
      </span>
      <svg aria-hidden="true" class="h-1.5 w-full rounded-full bg-bg-subtle">
        <rect class="fill-accent-solid" width={`${width}%`} height="100%" rx="3" />
      </svg>
    </a>
  );
}

export { BreakdownRow };
