// The Figma `Due calendar`: a wall calendar of the month with what falls due on each day.
import type { VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { card } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { addDays, formatCalendarDate, formatMonth, monthWeeks, today } from "../../i18n/date.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import type { Currency } from "./requests.ts";

interface Due {
  statement: Currency["statementsDue"][number];
  state: "paid" | "owed" | "overdue";
}

const owedOf = (total: Money): Money => ({
  ...total,
  minorUnits: Math.max(0, total.minorUnits),
});

const daysPerWeek = 7;
// Any Monday: the headers only need one week.
const monday = "2024-01-01";
const headers = Array.from({ length: daysPerWeek }, (_, index) => addDays(monday, index));
const ringCount = 11;
const rings = Array.from({ length: ringCount }, (_, index) => `ring-${index}`);

const tiles = {
  paid: "bg-bg-subtle text-text-secondary",
  owed: "bg-bg-subtle text-text-primary",
  overdue: "border border-danger-solid bg-danger-subtle text-danger-solid",
} as const;

function Mark({ due }: { due: Due }): VNode {
  const { statement, state } = due;
  if (state === "owed") {
    return (
      <ItemIcon kind="card" icon={shownIcon(statement.card)} color={shownColor(statement.card)} />
    );
  }
  return (
    <span class={`inline-flex size-7.5 items-center justify-center rounded-md ${tiles[state]}`}>
      <Icon name={state === "paid" ? "check" : "alert"} />
    </span>
  );
}

// What is due on a day, stacked; the number moves to the corner.
function Marks({ due }: { due: readonly Due[] }): VNode {
  const { locale, t } = useI18n();
  const said = due
    .map(({ statement, state }) =>
      t(`month.due_${state}`, {
        name: statement.card.name,
        // A statement below zero has nothing to pay, not less than nothing.
        amount: formatMoney(owedOf(statement.amounts.total), locale),
      }),
    )
    .join("; ");
  return (
    <span role="img" aria-label={said} class="absolute inset-0 flex items-center justify-center">
      {due.map((one, index) => (
        <span
          key={`${one.statement.card.id}:${one.statement.period.closingDate}`}
          aria-hidden="true"
          class={`flex scale-75 ${index > 0 ? "absolute -translate-y-1 translate-x-1" : ""}`}
        >
          <Mark due={one} />
        </span>
      ))}
    </span>
  );
}

function Day({ date, due }: { date: string; due: readonly Due[] }): VNode {
  const { locale } = useI18n();
  const marked = due.length > 0;
  const now = date === today() ? "rounded-md outline-2 outline-accent-graphic" : "";
  return (
    <td
      aria-current={date === today() ? "date" : undefined}
      class={`relative h-12 text-center text-body text-text-primary ${now}`}
    >
      {marked ? <Marks due={due} /> : null}
      <span class={marked ? "absolute right-0.5 bottom-0 text-label" : ""}>
        {formatCalendarDate(date, locale, { day: "numeric" })}
      </span>
    </td>
  );
}

function Weekdays(): VNode {
  const { locale } = useI18n();
  return (
    <thead>
      <tr>
        {headers.map((day) => (
          <th
            key={day}
            scope="col"
            abbr={formatCalendarDate(day, locale, { weekday: "long" })}
            class="h-8 font-medium text-label text-text-secondary"
          >
            {formatCalendarDate(day, locale, { weekday: "short" })}
          </th>
        ))}
      </tr>
    </thead>
  );
}

function DueCalendar({ month, due }: { month: string; due: readonly Due[] }): VNode {
  const { locale, t } = useI18n();
  const named = formatMonth(month, locale);
  return (
    <div class="relative pt-3">
      <div aria-hidden="true" class="absolute inset-x-6 top-0 z-20 flex justify-between">
        {rings.map((ring) => (
          <span key={ring} class="h-5 w-1 rounded-full bg-border-control" />
        ))}
      </div>
      <div class={`${card} relative z-10 flex flex-col gap-2 bg-bg-surface`}>
        <p aria-hidden="true" class="px-2 pt-2 text-title text-text-primary">
          {named}
        </p>
        <table aria-label={t("month.calendar", { month: named })} class="w-full table-fixed">
          <Weekdays />
          <tbody>
            {monthWeeks(month).map((week, index) => (
              <tr key={week.find(Boolean) ?? index}>
                {week.map((date, column) =>
                  date === undefined ? (
                    <td key={headers[column]} />
                  ) : (
                    <Day
                      key={date}
                      date={date}
                      due={due.filter((one) => one.statement.dueDate === date)}
                    />
                  ),
                )}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {/* The months still on the pad. */}
      <div aria-hidden="true" class="mx-2 -mt-2 h-3 rounded-b-lg border border-border-default" />
      <div aria-hidden="true" class="mx-4 -mt-2 h-3 rounded-b-lg border border-border-default" />
    </div>
  );
}

export { DueCalendar };
