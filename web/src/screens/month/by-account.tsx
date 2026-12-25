// What each bank account took in, paid out and held: a table from 1024px up, blocks below.
import type { VNode } from "preact";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { card, focusRing } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { entriesHref } from "./links.ts";
import type { Currency } from "./requests.ts";

type Row = Currency["accounts"][number];

const columns = ["income", "expenses", "start", "end"] as const;

type Column = (typeof columns)[number];

const labels = {
  income: "stat.income",
  expenses: "stat.expenses",
  start: "month.start",
  end: "month.end",
} as const;

const tones: Record<Column, string> = {
  income: "text-money-income",
  expenses: "text-money-expense",
  start: "text-text-secondary",
  end: "text-text-primary",
};

const blank = "\u2014";

const moneyOf = ({ totals, balances }: Row, column: Column): Money | null =>
  column === "income" || column === "expenses" ? totals[column] : balances[column];

// A balance is missing before the account's opening date.
function Amount({ money, column }: { money: Money | null; column: Column }): VNode {
  const { locale, t } = useI18n();
  return money === null ? (
    <span class="text-text-secondary">
      <span aria-hidden="true">{blank}</span>
      <span class="sr-only">{t("month.not_opened")}</span>
    </span>
  ) : (
    <span class={`whitespace-nowrap text-amount tabular-nums ${tones[column]}`}>
      {formatMoney(money, locale)}
    </span>
  );
}

function Name({ account, month }: { account: Row["account"]; month: string }): VNode {
  const { t } = useI18n();
  return (
    <span class="inline-flex items-center gap-2 align-middle">
      <ItemIcon kind="account" icon={account.look.icon} color={account.look.color} size="cell" />
      <a
        href={entriesHref(month, { accountIds: [account.id] })}
        class={`rounded-sm text-body text-accent-text ${focusRing}`}
      >
        {account.name}
      </a>
      {account.archivedAt === null ? null : (
        <span class="text-label text-text-secondary">{t("month.account_archived")}</span>
      )}
    </span>
  );
}

interface Props {
  accounts: readonly Row[];
  month: string;
}

function Table({ accounts, month }: Props): VNode {
  const { t } = useI18n();
  return (
    <div class="hidden overflow-x-auto lg:block">
      <table aria-label={t("month.by_account")} class="w-full">
        <thead>
          <tr class="text-label text-text-secondary">
            <th scope="col" class="py-1 pr-3 text-left font-medium">
              {t("entry.account")}
            </th>
            {columns.map((column) => (
              <th key={column} scope="col" class="py-1 pl-3 text-right font-medium">
                {t(labels[column])}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {accounts.map((row) => (
            <tr key={row.account.id} class="border-border-default border-t">
              <th scope="row" class="py-3 pr-3 text-left font-normal">
                <Name account={row.account} month={month} />
              </th>
              {columns.map((column) => (
                <td key={column} class="py-3 pl-3 text-right">
                  <Amount money={moneyOf(row, column)} column={column} />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Blocks({ accounts, month }: Props): VNode {
  const { t } = useI18n();
  return (
    <ul class="flex flex-col gap-3 lg:hidden">
      {accounts.map((row) => (
        <li key={row.account.id} class="flex flex-col gap-1 py-2">
          <p>
            <Name account={row.account} month={month} />
          </p>
          <dl class="flex flex-col gap-1">
            {columns.map((column) => (
              <div key={column} class="flex items-center justify-between gap-3">
                <dt class="text-label text-text-secondary">{t(labels[column])}</dt>
                <dd>
                  <Amount money={moneyOf(row, column)} column={column} />
                </dd>
              </div>
            ))}
          </dl>
        </li>
      ))}
    </ul>
  );
}

function ByAccount(props: Props & { heading: "h2" | "h3" }): VNode {
  const { t } = useI18n();
  const { heading: Heading, accounts } = props;
  const unopened = accounts.some(
    ({ balances }) => balances.start === null || balances.end === null,
  );
  return (
    <section class={`${card} flex min-w-0 flex-col gap-3 bg-bg-surface`}>
      <Heading class="text-title text-text-primary">{t("month.by_account")}</Heading>
      <Table {...props} />
      <Blocks {...props} />
      {unopened ? <p class="text-label text-text-secondary">{t("month.balances_note")}</p> : null}
    </section>
  );
}

export { ByAccount };
