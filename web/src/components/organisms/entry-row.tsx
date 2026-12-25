import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { ItemIcon } from "../atoms/item-icon.tsx";
import { TagChip } from "../atoms/tag-chip.tsx";
import type { Action, Entry } from "../types.ts";
import { ActionMenu } from "./action-menu.tsx";

interface Props {
  entry: Entry;
  actions: readonly Action[];
}

function Amount({ entry }: { entry: Entry }): VNode {
  const { locale } = useI18n();
  const income = entry.kind === "income";
  const tone = income ? "text-money-income" : "text-money-expense";
  return (
    <span
      class={`whitespace-nowrap text-right text-amount tabular-nums lg:w-35 ${entry.voided === true ? "text-text-secondary" : tone}`}
    >
      {`${income ? "+" : "−"} ${formatMoney(entry.amount, locale)}`}
    </span>
  );
}

// The account with its icon, as the wide column and the narrow second line write it. It stays
// inline, so a long name wraps with the text around it.
function AccountName({ entry }: { entry: Entry }): VNode {
  return (
    <>
      <span class="mr-1.5 inline-flex align-text-bottom">
        <ItemIcon
          kind={entry.onCard === true ? "card" : "account"}
          icon={entry.accountIcon}
          color={entry.accountColor}
          size="inline"
        />
      </span>
      {entry.account}
    </>
  );
}

function Main({ entry }: { entry: Entry }): VNode {
  const { locale, t } = useI18n();
  const voided = entry.voided === true;
  const refunded =
    entry.refunded === undefined
      ? undefined
      : t("refunds.amount", { amount: formatMoney(entry.refunded, locale) });
  return (
    <div class="flex min-w-0 flex-1 flex-col items-start gap-1 lg:flex-row lg:items-center lg:gap-2">
      <span
        class={`text-body-strong lg:w-1/2 lg:max-w-80 lg:shrink-0 ${voided ? "text-text-secondary" : "text-text-primary"}`}
      >
        {entry.name}
      </span>
      <span class="text-label text-text-secondary lg:hidden">
        {`${formatDayMonth(entry.date, locale)} · `}
        {refunded === undefined ? null : `${refunded} · `}
        <AccountName entry={entry} />
      </span>
      <span class="flex flex-wrap gap-1">
        {entry.tags.map((tag) => (
          <TagChip key={tag.name} name={tag.name} icon={tag.icon} color={tag.color} />
        ))}
      </span>
      {refunded === undefined ? null : (
        <span class="hidden text-label text-text-secondary lg:inline">{refunded}</span>
      )}
      {voided ? <span class="text-label text-text-secondary">{t("entry.voided")}</span> : null}
    </div>
  );
}

// One entry: a table row from 1024px up, stacked below. Sign and colour both carry the kind.
function EntryRow({ entry, actions }: Props): VNode {
  const { locale } = useI18n();
  return (
    <li class="flex items-center gap-3 border-border-default border-b bg-bg-surface px-4 py-3">
      <span class="hidden w-14 text-body text-text-secondary lg:block">
        {formatDayMonth(entry.date, locale)}
      </span>
      <ItemIcon
        kind={entry.kind === "expense" ? "place" : "source"}
        icon={entry.icon}
        color={entry.color}
        size="row"
        faded={entry.voided === true}
      />
      <Main entry={entry} />
      <span class="hidden w-45 text-body text-text-secondary lg:block">
        <AccountName entry={entry} />
      </span>
      <Amount entry={entry} />
      {actions.length === 0 ? (
        <span class="size-8 shrink-0" />
      ) : (
        <ActionMenu name={entry.name} actions={actions} />
      )}
    </li>
  );
}

export { EntryRow };
