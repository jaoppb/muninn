// What a statement is made of: the line carried into it, its purchases and its payments.
import type { ComponentChildren, VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { ActionMenu } from "../../components/organisms/action-menu.tsx";
import { card as frame } from "../../components/shared/classes.ts";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import type { Card } from "./requests.ts";
import { monthBeside, monthName } from "./statement-names.ts";
import type { Payment, Purchase } from "./statement-requests.ts";
import type { Found } from "./use-statements.ts";

interface RowProps {
  mark: ComponentChildren;
  name: string;
  note: ComponentChildren;
  amount: Money;
  actions?: readonly Action[] | undefined;
}

function Row({ mark, name, note, amount, actions }: RowProps): VNode {
  const { locale } = useI18n();
  return (
    <li class="flex items-center gap-3 border-border-default border-b px-4 py-3 last:border-b-0">
      {mark}
      <div class="flex min-w-0 flex-1 flex-col">
        <span class="truncate text-body-strong text-text-primary">{name}</span>
        <span class="text-label text-text-secondary">{note}</span>
      </div>
      <span class="whitespace-nowrap text-amount tabular-nums text-text-primary">
        {formatMoney(amount, locale)}
      </span>
      {actions === undefined ? (
        <span aria-hidden="true" class="size-8 shrink-0" />
      ) : (
        <ActionMenu name={name} actions={actions} />
      )}
    </li>
  );
}

function Section({ title, children }: { title: string; children: ComponentChildren }): VNode {
  return (
    <section class="flex flex-col gap-3">
      <h2 class="text-title text-text-primary">{title}</h2>
      {children}
    </section>
  );
}

const list = `${frame} flex flex-col overflow-clip bg-bg-surface p-0`;

const tile = (child: ComponentChildren): VNode => (
  <span class="inline-flex size-10 shrink-0 items-center justify-center rounded-md bg-bg-subtle text-text-primary">
    {child}
  </span>
);

interface LinesProps {
  found: Found;
  card: Card;
  actionsOf: (purchase: Purchase, name: string) => readonly Action[];
}

function PurchaseNote({ purchase, card }: { purchase: Purchase; card: Card }): VNode {
  const { locale, t } = useI18n();
  const { number, of } = purchase.installment;
  const part = of > 1 ? ` · ${t("statement.installment", { number, of })}` : "";
  return (
    <>
      {`${formatDayMonth(purchase.date, locale)}${part} `}
      <span class="inline-flex items-center gap-1 align-text-bottom">
        <ItemIcon kind="card" icon={shownIcon(card)} color={shownColor(card)} size="inline" />
        {card.bank.name}
      </span>
    </>
  );
}

// The rest of the statement before, with what it cost to carry it.
function Carried({ found }: { found: Found }): VNode {
  const { locale, t } = useI18n();
  const { statements, statement } = found;
  const index = statements.findIndex((one) => one.closingDate === statement.closingDate);
  const before = statements[index + 1];
  const month =
    before === undefined ? monthBeside(statement, -1, locale) : monthName(before, locale);
  return (
    <Row
      mark={tile(<Icon name="list" />)}
      name={t("statement.carried", { month })}
      note={t("statement.carried_note")}
      amount={statement.carried}
    />
  );
}

function Purchases({ found, card, actionsOf }: LinesProps): VNode {
  const { t } = useI18n();
  const { statement, places } = found;
  const { purchases, carried } = statement;
  const empty = purchases.length === 0 && carried.minorUnits === 0;
  return (
    <Section title={t("statement.purchases")}>
      {empty ? (
        <p class="text-body text-text-secondary">{t("statement.none")}</p>
      ) : (
        <ul class={list}>
          {carried.minorUnits > 0 ? <Carried found={found} /> : null}
          {purchases.map((purchase) => {
            const place = places.find((one) => one.id === purchase.placeId);
            const name = place?.name ?? "";
            return (
              <Row
                key={purchase.id}
                mark={<ItemIcon kind="place" icon={place?.icon} color={place?.color} />}
                name={name}
                note={<PurchaseNote purchase={purchase} card={card} />}
                amount={purchase.amount}
                actions={actionsOf(purchase, name)}
              />
            );
          })}
        </ul>
      )}
    </Section>
  );
}

// Absent while there is none.
interface PaymentsProps {
  found: Found;
  onVoid: (payment: Payment) => void;
}

function Payments({ found, onVoid }: PaymentsProps): VNode | null {
  const { locale, t } = useI18n();
  const { statement, accounts } = found;
  const { payments } = statement;
  if (payments.length === 0) {
    return null;
  }
  const noteOf = ({ date, carried }: Payment): string => {
    const day = formatDayMonth(date, locale);
    if (carried === undefined || carried === null) {
      return day;
    }
    const month = monthBeside(statement, 1, locale);
    return `${day} · ${t("statement.carried_to", { amount: formatMoney(carried, locale), month })}`;
  };
  return (
    <Section title={t("statement.payments")}>
      <ul class={list}>
        {payments.map((payment) => (
          <Row
            key={payment.id}
            mark={tile(<Icon name="bank" />)}
            name={accounts.find((account) => account.id === payment.accountId)?.name ?? ""}
            note={noteOf(payment)}
            amount={payment.amount}
            actions={[{ label: t("entries.void"), onSelect: (): void => onVoid(payment) }]}
          />
        ))}
      </ul>
    </Section>
  );
}

export { Payments, Purchases };
