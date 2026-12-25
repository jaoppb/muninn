// The refunds of a statement, under the credit carried into it. Absent while there is neither.
import type { VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { monthName } from "./statement-names.ts";
import type { RefundLine } from "./statement-requests.ts";
import { List, Row, Section, Tile } from "./statement-row.tsx";
import type { Found } from "./use-statements.ts";

type ActionsOf = (line: RefundLine, name: string) => readonly Action[];

function CarriedCredit({ found }: { found: Found }): VNode {
  const { locale, t } = useI18n();
  const { statement } = found;
  const month = monthName(statement.neighbours.previousMonth, locale);
  return (
    <Row
      mark={
        <Tile>
          <Icon name="bank" />
        </Tile>
      }
      name={t("statement.credit_carried", { month })}
      note={t("statement.credit_carried_note")}
      amount={statement.carried.credit}
      taken={true}
    />
  );
}

// The day, what it takes off when that is not all of it, and why nothing can be done to it.
function useNote(open: boolean): (line: RefundLine) => string {
  const { locale, t } = useI18n();
  return ({ date, amount, credit }) => {
    const off = t("statement.off_this", { amount: formatMoney(credit, locale) });
    const parts = [
      formatDayMonth(date, locale),
      credit.minorUnits === amount.minorUnits ? undefined : off,
      open ? undefined : t("statement.refund_closed"),
    ];
    return parts.filter((part) => part !== undefined).join(" · ");
  };
}

// A closed statement's refunds cannot change: they have no menu.
function Refunds({ found, actionsOf }: { found: Found; actionsOf: ActionsOf }): VNode | null {
  const { t } = useI18n();
  const { statement, places, refundedAt } = found;
  const { refunds, carried, status } = statement;
  const open = status === "open";
  const noteOf = useNote(open);
  if (refunds.length === 0 && carried.credit.minorUnits === 0) {
    return null;
  }
  return (
    <Section title={t("statement.refunds")}>
      <List>
        {carried.credit.minorUnits > 0 ? <CarriedCredit found={found} /> : null}
        {refunds.map((line) => {
          const place = places.find((one) => one.id === refundedAt.get(line.expenseId));
          const name = place?.name ?? "";
          return (
            <Row
              key={line.id}
              mark={<ItemIcon kind="place" icon={place?.look?.icon} color={place?.look?.color} />}
              name={name}
              menuName={t("statement.refund_name", { name })}
              note={noteOf(line)}
              amount={line.amount}
              taken={true}
              actions={open ? actionsOf(line, name) : undefined}
            />
          );
        })}
      </List>
    </Section>
  );
}

export { Refunds };
