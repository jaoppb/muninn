import type { ComponentChildren, VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { Icon } from "../atoms/icon.tsx";
import { focusRing } from "../shared/classes.ts";

const percent = 100;

interface Props {
  label: string;
  // The item's icon, before the label.
  mark?: ComponentChildren;
  amount: Money;
  // Of the largest value, from 0 to 1.
  share: number;
  // Said after the label, such as that the tag is archived.
  note?: string | undefined;
  // Where its entries are listed; a row without one is not a link.
  href?: string;
}

// The total of a tag or account, linking to its entries.
function BreakdownRow({ label, mark, amount, share, note, href }: Props): VNode {
  const { locale } = useI18n();
  const width = Math.min(Math.max(share, 0), 1) * percent;
  const Row = href === undefined ? "div" : "a";
  const link = href === undefined ? {} : { href };
  return (
    <Row {...link} class={`flex flex-col gap-1 rounded-md px-4 py-2 ${focusRing}`}>
      <span class="flex items-center gap-2 text-text-primary">
        {mark}
        <span class="min-w-0 flex-1 text-body">
          {label}
          {note === undefined ? null : (
            <span class="ml-2 text-label text-text-secondary">{note}</span>
          )}
        </span>
        <span class="text-amount tabular-nums">{formatMoney(amount, locale)}</span>
        {href === undefined ? <span class="size-5 shrink-0" /> : <Icon name="chevron-right" />}
      </span>
      <svg aria-hidden="true" class="h-1.5 w-full rounded-full bg-bg-subtle">
        <rect class="fill-accent-graphic" width={`${width}%`} height="100%" rx="3" />
      </svg>
    </Row>
  );
}

export { BreakdownRow };
