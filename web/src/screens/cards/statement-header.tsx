// Which statement is shown, where it stands and what it adds up to.
import type { ComponentChildren, Ref, VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { IconButton } from "../../components/atoms/icon-button.tsx";
import { focusRing } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { addDays, formatDayMonth, today } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import type { Card } from "./requests.ts";
import { monthName } from "./statement-names.ts";
import { Paid } from "./statement-paid.tsx";
import type { Statement, Summary } from "./statement-requests.ts";

const percent = 100;

const pills = new Map([
  ["open", "bg-bg-subtle text-text-primary"],
  ["closed", "bg-bg-inverse text-text-inverse"],
  ["partly_paid", "bg-accent-subtle text-accent-text"],
  ["paid", "bg-success-subtle text-money-income"],
]);

interface SwitcherProps {
  statements: readonly Summary[];
  statement: Statement;
  heading: Ref<HTMLHeadingElement>;
  onShow: (closing: string) => void;
}

// The list is latest first: the next statement is the one before in it.
function Switcher({ statements, statement, heading, onShow }: SwitcherProps): VNode {
  const { locale, t } = useI18n();
  const index = statements.findIndex(
    (one) => one.period.closingDate === statement.period.closingDate,
  );
  const to = (other: Summary | undefined) => ({
    disabled: other === undefined,
    onClick: (): void => onShow(other?.period.closingDate ?? ""),
  });
  return (
    <div class="flex items-center gap-3">
      <IconButton
        icon="chevron-left"
        label={t("statement.previous")}
        {...to(statements[index + 1])}
      />
      <h2
        ref={heading}
        tabIndex={-1}
        aria-live="polite"
        class="text-title text-text-primary outline-none"
      >
        {t("statement.title", { month: monthName(statement.month, locale) })}
      </h2>
      <IconButton icon="chevron-right" label={t("statement.next")} {...to(statements[index - 1])} />
    </div>
  );
}

// When it closes or closed, when it is due, and the way to change that.
function Dates({ statement, onChangeDue }: { statement: Statement; onChangeDue: () => void }) {
  const { locale, t } = useI18n();
  const { period, dueDate, status } = statement;
  const { closingDate } = period;
  const date = formatDayMonth(closingDate, locale);
  const closing = (): string => {
    if (status !== "open") {
      return t("statement.closed_on", { date });
    }
    const soon = closingDate === addDays(today(), 1);
    return t(soon ? "statement.closes_tomorrow" : "statement.closes_on", { date });
  };
  return (
    <p class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
      <span class="text-body text-text-secondary">
        {`${closing()} · ${t("statement.due_on", { date: formatDayMonth(dueDate, locale) })}`}
      </span>
      <button
        type="button"
        class={`cursor-pointer rounded-sm py-1 text-body-strong text-accent-text ${focusRing}`}
        onClick={onChangeDue}
      >
        {t("statement.change_due")}
      </button>
    </p>
  );
}

// What the statement adds up to: below zero it is a credit, written without its sign.
function Total({ statement }: { statement: Statement }): VNode {
  const { locale, t } = useI18n();
  const { status, amounts } = statement;
  const { total } = amounts;
  const credit = total.minorUnits < 0;
  const sum = credit ? { ...total, minorUnits: -total.minorUnits } : total;
  const label = status === "open" ? "statement.total_now" : "statement.total";
  return (
    <>
      <p class="text-body text-text-secondary">{t(credit ? "statement.credit_total" : label)}</p>
      <p class="text-amount-large tabular-nums text-text-primary">{formatMoney(sum, locale)}</p>
    </>
  );
}

function Totals({ statement, onChangeDue }: { statement: Statement; onChangeDue: () => void }) {
  const { t } = useI18n();
  const { status, amounts } = statement;
  return (
    <div class="flex min-w-0 flex-col items-start gap-1">
      <span class={`rounded-full px-2 py-0.5 text-label ${pills.get(status) ?? ""}`}>
        {t(`statement.${status}`)}
      </span>
      <Total statement={statement} />
      <Dates statement={statement} onChangeDue={onChangeDue} />
      {amounts.total.minorUnits < 0 ? (
        <p class="text-body text-text-secondary">{t("statement.credit_note")}</p>
      ) : null}
      <Paid statement={statement} />
    </div>
  );
}

// What the card can still take, with the part used drawn.
function Limit({ card }: { card: Card }): VNode {
  const { locale, t } = useI18n();
  const { limit, availableLimit } = card;
  const used = (limit.minorUnits - availableLimit.minorUnits) / limit.minorUnits;
  const width = Math.min(Math.max(used, 0), 1) * percent;
  return (
    <div class="flex w-full flex-col gap-1 md:w-75">
      <p class="text-body text-text-secondary">{t("statement.available")}</p>
      <p class="text-body-strong tabular-nums text-text-primary">
        {t("statement.available_of", {
          available: formatMoney(availableLimit, locale),
          limit: formatMoney(limit, locale),
        })}
      </p>
      <svg aria-hidden="true" class="h-1.5 w-full rounded-full bg-bg-subtle">
        <rect class="fill-accent-graphic" width={`${width}%`} height="100%" rx="3" />
      </svg>
    </div>
  );
}

interface Payable {
  // Before the statement closes.
  readonly early: boolean;
  readonly onPay: () => void;
}

// Paying sits by the month on a wide page and under the limit on a narrow one.
function Header(props: {
  switcher: ComponentChildren;
  totals: ComponentChildren;
  card: Card;
  payable: Payable | undefined;
}): VNode {
  const { t } = useI18n();
  const { switcher, totals, card, payable } = props;
  return (
    <div class="grid gap-3 md:grid-cols-[minmax(0,1fr)_auto] md:items-center">
      <div>{switcher}</div>
      {payable === undefined ? null : (
        <div class="order-last flex flex-col md:order-none md:items-end md:justify-self-end">
          <Button variant={payable.early ? "secondary" : "primary"} onClick={payable.onPay}>
            {t(payable.early ? "statement.pay_early" : "statement.pay")}
          </Button>
        </div>
      )}
      <div class="md:col-start-1">{totals}</div>
      <Limit card={card} />
    </div>
  );
}

export { Header, Switcher, Totals };
