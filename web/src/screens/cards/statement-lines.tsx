// What a statement is made of: the line carried into it, its purchases and its payments.
import type { VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { bankedOf, type Card } from "./requests.ts";
import { monthName } from "./statement-names.ts";
import type { Payment, Purchase } from "./statement-requests.ts";
import { List, Row, Section, Tile } from "./statement-row.tsx";
import type { Found } from "./use-statements.ts";

interface LinesProps {
  found: Found;
  card: Card;
  actionsOf: (purchase: Purchase, name: string) => readonly Action[];
}

function PurchaseNote({ purchase, card }: { purchase: Purchase; card: Card }): VNode {
  const { locale, t } = useI18n();
  const { number, of } = purchase.installment;
  const banked = bankedOf(card);
  const part = of > 1 ? ` · ${t("statement.installment", { number, of })}` : "";
  const { refunded } = purchase.refunds;
  const back =
    refunded.minorUnits > 0
      ? ` · ${t("refunds.amount", { amount: formatMoney(refunded, locale) })}`
      : "";
  return (
    <>
      {`${formatDayMonth(purchase.date, locale)}${part}${back} `}
      <span class="inline-flex items-center gap-1 align-text-bottom">
        <ItemIcon kind="card" icon={shownIcon(banked)} color={shownColor(banked)} size="inline" />
        {card.issuer.bank.name}
      </span>
    </>
  );
}

// The rest of the statement before, with what it cost to carry it.
function Carried({ found }: { found: Found }): VNode {
  const { locale, t } = useI18n();
  const { statement } = found;
  // Carried from the statement right before.
  const month = monthName(statement.neighbours.previousMonth, locale);
  return (
    <Row
      mark={
        <Tile>
          <Icon name="list" />
        </Tile>
      }
      name={t("statement.carried", { month })}
      note={t("statement.carried_note")}
      amount={statement.carried.line}
    />
  );
}

function Purchases({ found, card, actionsOf }: LinesProps): VNode {
  const { t } = useI18n();
  const { statement, places } = found;
  const { purchases, carried } = statement;
  const empty = purchases.length === 0 && carried.line.minorUnits === 0;
  return (
    <Section title={t("statement.purchases")}>
      {empty ? (
        <p class="text-body text-text-secondary">{t("statement.none")}</p>
      ) : (
        <List>
          {carried.line.minorUnits > 0 ? <Carried found={found} /> : null}
          {purchases.map((purchase) => {
            const place = places.find((one) => one.id === purchase.placeId);
            const name = place?.name ?? "";
            return (
              <Row
                key={purchase.id}
                mark={<ItemIcon kind="place" icon={place?.look?.icon} color={place?.look?.color} />}
                name={name}
                note={<PurchaseNote purchase={purchase} card={card} />}
                amount={purchase.amount}
                actions={actionsOf(purchase, name)}
              />
            );
          })}
        </List>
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
    const formatted = formatDayMonth(date, locale);
    const early = date < statement.period.closingDate;
    const day = early ? t("statement.early_note", { date: formatted }) : formatted;
    if (carried === null) {
      return day;
    }
    const month = monthName(statement.neighbours.nextMonth, locale);
    return `${day} · ${t("statement.carried_to", { amount: formatMoney(carried, locale), month })}`;
  };
  return (
    <Section title={t("statement.payments")}>
      <List>
        {payments.map((payment) => (
          <Row
            key={payment.id}
            mark={
              <Tile>
                <Icon name="bank" />
              </Tile>
            }
            name={accounts.find((account) => account.id === payment.accountId)?.name ?? ""}
            note={noteOf(payment)}
            amount={payment.amount}
            actions={[{ label: t("entries.void"), onSelect: (): void => onVoid(payment) }]}
          />
        ))}
      </List>
    </Section>
  );
}

export { Payments, Purchases };
