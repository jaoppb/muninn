// What the month has to pay: the statements due in it, on a calendar and as a list.
import type { VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { card, focusRing } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatCalendarDate, formatDayMonth, today } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { sectionPaths } from "../../session/destination.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { DueCalendar } from "./due-calendar.tsx";
import type { Currency } from "./requests.ts";

type Statement = Currency["statementsDue"][number];

interface Props {
  section: Currency;
  month: string;
  heading: "h2" | "h3";
}

const owed = ({ amounts }: Statement): boolean => amounts.outstanding.minorUnits > 0;

// Closed, still owing and past its day.
const overdue = (statement: Statement): boolean =>
  owed(statement) && statement.status !== "open" && statement.dueDate < today();

function monthName(month: string, locale: Parameters<typeof formatCalendarDate>[1]): string {
  return formatCalendarDate(`${month}-01`, locale, { month: "long" });
}

function LeftToPay({ section, month }: Props): VNode {
  const { locale, t } = useI18n();
  const sum = (of: (one: Statement) => number) => ({
    minorUnits: section.statementsDue.reduce((total, one) => total + of(one), 0),
    currency: section.currency,
  });
  // A statement paid early past its total owes nothing, not less than nothing; what was paid
  // over is paid all the same.
  const left = sum((one) => Math.max(0, one.amounts.outstanding.minorUnits));
  const paid = sum((one) => one.amounts.total.minorUnits - one.amounts.outstanding.minorUnits);
  return (
    <div class="flex flex-col gap-1">
      <p class="text-label text-text-secondary">
        {t("month.left_to_pay", { month: monthName(month, locale) })}
      </p>
      <p class="text-amount-large tabular-nums text-text-primary">{formatMoney(left, locale)}</p>
      <p class="text-label text-text-secondary">
        {section.statementsDue.length === 0
          ? t("month.nothing_left")
          : t("month.already_paid", { amount: formatMoney(paid, locale) })}
      </p>
    </div>
  );
}

function Owed({ statement }: { statement: Statement }): VNode {
  const { locale, t } = useI18n();
  const late = overdue(statement);
  const { card: owing, period, dueDate, amounts } = statement;
  const date = formatDayMonth(dueDate, locale);
  return (
    <li>
      <a
        href={`${sectionPaths.cards}?card=${owing.id}&statement=${period.closingDate}`}
        class={`flex items-center gap-3 rounded-md py-2 ${focusRing}`}
      >
        {late ? (
          <span class="inline-flex size-10 shrink-0 items-center justify-center rounded-md border border-danger-solid bg-danger-subtle text-danger-solid">
            <Icon name="alert" />
          </span>
        ) : (
          <ItemIcon kind="card" icon={shownIcon(owing)} color={shownColor(owing)} />
        )}
        <span class="flex min-w-0 flex-1 flex-col">
          <span class="truncate text-body-strong text-text-primary">{owing.name}</span>
          <span class={`text-label ${late ? "text-danger-solid" : "text-text-secondary"}`}>
            {t(late ? "month.overdue" : "month.statement_due", { date })}
          </span>
        </span>
        <span class="whitespace-nowrap text-amount tabular-nums text-text-primary">
          {formatMoney(amounts.outstanding, locale)}
        </span>
      </a>
    </li>
  );
}

function ToPay({ section, month, heading: Heading }: Props): VNode | null {
  const { locale, t } = useI18n();
  const { statementsDue } = section;
  if (statementsDue.length === 0) {
    return (
      <section class="flex flex-col gap-2">
        <Heading class="text-title text-text-primary">
          {t("month.nothing_due_title", { month: monthName(month, locale) })}
        </Heading>
        <p class="text-body text-text-secondary">{t("month.nothing_due_body")}</p>
      </section>
    );
  }
  const unpaid = statementsDue.filter(owed);
  return unpaid.length === 0 ? null : (
    <section class="flex flex-col gap-3">
      <Heading class="text-title text-text-primary">{t("month.to_pay")}</Heading>
      <ul class={`${card} flex flex-col bg-bg-surface`}>
        {unpaid.map((statement) => (
          <Owed
            key={`${statement.card.id}:${statement.period.closingDate}`}
            statement={statement}
          />
        ))}
      </ul>
    </section>
  );
}

function Due(props: Props): VNode {
  const { section, month } = props;
  const stateOf = (statement: Statement): "paid" | "owed" | "overdue" => {
    if (overdue(statement)) {
      return "overdue";
    }
    return owed(statement) ? "owed" : "paid";
  };
  const statements = section.statementsDue.map((statement) => ({
    statement,
    state: stateOf(statement),
  }));
  return (
    <div class="flex flex-col gap-3 md:gap-4">
      <LeftToPay {...props} />
      <div class="grid items-start gap-4 lg:grid-cols-[22.375rem_minmax(0,1fr)]">
        <DueCalendar month={month} due={statements} />
        <ToPay {...props} />
      </div>
    </div>
  );
}

export { Due };
