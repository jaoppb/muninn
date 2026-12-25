import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import {
  addDays,
  addMonths,
  formatCalendarDate,
  formatMonth,
  monthOf,
  monthWeeks,
  today,
  weekday,
} from "../../i18n/date.ts";
import { IconButton } from "../atoms/icon-button.tsx";
import { focusRing } from "../shared/classes.ts";

const daysPerWeek = 7;
const lastWeekday = daysPerWeek - 1;
const monthsPerYear = 12;
// Any Monday: the headers only need one week.
const monday = "2024-01-01";
const headers = Array.from({ length: daysPerWeek }, (_, index) => addDays(monday, index));

type Move = (date: string, shift: boolean) => string;

// Where a key moves the focused day.
const moves: ReadonlyMap<string, Move> = new Map<string, Move>([
  ["ArrowLeft", (date) => addDays(date, -1)],
  ["ArrowRight", (date) => addDays(date, 1)],
  ["ArrowUp", (date) => addDays(date, -daysPerWeek)],
  ["ArrowDown", (date) => addDays(date, daysPerWeek)],
  ["Home", (date) => addDays(date, -weekday(date))],
  ["End", (date) => addDays(date, lastWeekday - weekday(date))],
  ["PageUp", (date, shift) => addMonths(date, shift ? -monthsPerYear : -1)],
  ["PageDown", (date, shift) => addMonths(date, shift ? monthsPerYear : 1)],
]);

interface Props {
  value: string | undefined;
  onSelect: (date: string) => void;
  // Takes the focus when it appears, as a popup does.
  focusOnOpen?: boolean;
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
            class="h-8 w-10 text-label max-md:w-11 text-text-secondary"
          >
            {formatCalendarDate(day, locale, { weekday: "narrow" })}
          </th>
        ))}
      </tr>
    </thead>
  );
}

function Day({
  date,
  selected,
  focused,
  onSelect,
  onMove,
}: {
  date: string;
  selected: boolean;
  focused: boolean;
  onSelect: (date: string) => void;
  onMove: (date: string) => void;
}): VNode {
  const { locale } = useI18n();
  return (
    <button
      type="button"
      class={`size-10 max-md:size-11 cursor-pointer rounded-sm border text-body aria-[current=date]:border-accent-graphic ${selected ? "" : "border-transparent"} ${selected ? "bg-accent-solid text-accent-on" : "text-text-primary hover:bg-bg-subtle"} ${focusRing}`}
      data-date={date}
      tabIndex={focused ? 0 : -1}
      aria-label={formatCalendarDate(date, locale, { dateStyle: "full" })}
      aria-pressed={selected}
      aria-current={date === today() ? "date" : undefined}
      onClick={(): void => onSelect(date)}
      onKeyDown={(event): void => {
        const move = moves.get(event.key);
        if (move !== undefined) {
          event.preventDefault();
          onMove(move(date, event.shiftKey));
        }
      }}
    >
      {Number(date.slice(-2))}
    </button>
  );
}

function Calendar({ value, onSelect, focusOnOpen = false }: Props): VNode {
  const { locale, t } = useI18n();
  const [focused, setFocused] = useState(() => value ?? today());
  const grid = useRef<HTMLTableElement>(null);
  const moveFocus = useRef(focusOnOpen);
  const month = monthOf(focused);
  useEffect(() => {
    if (moveFocus.current) {
      grid.current?.querySelector<HTMLElement>(`[data-date="${focused}"]`)?.focus();
      moveFocus.current = false;
    }
  }, [focused]);
  return (
    <div class="motion-enter inline-flex flex-col gap-2 rounded-md border border-border-default bg-bg-surface p-3 max-md:self-center max-md:border-0 max-md:p-0">
      <div class="flex items-center justify-between">
        <IconButton
          icon="chevron-left"
          label={t("date.previous_month")}
          onClick={(): void => setFocused(addMonths(focused, -1))}
        />
        <p aria-live="polite" class="text-body-strong text-text-primary">
          {formatMonth(month, locale)}
        </p>
        <IconButton
          icon="chevron-right"
          label={t("date.next_month")}
          onClick={(): void => setFocused(addMonths(focused, 1))}
        />
      </div>
      <table
        ref={grid}
        class="border-separate border-spacing-0.5"
        aria-label={formatMonth(month, locale)}
      >
        <Weekdays />
        <tbody>
          {monthWeeks(month).map((week) => (
            <tr key={week.find((day) => day !== undefined)}>
              {week.map((day, index) => (
                <td key={day ?? headers[index]} class="size-10 p-0 max-md:size-11">
                  {day === undefined ? null : (
                    <Day
                      date={day}
                      selected={day === value}
                      focused={day === focused}
                      onSelect={onSelect}
                      onMove={(next): void => {
                        moveFocus.current = true;
                        setFocused(next);
                      }}
                    />
                  )}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export { Calendar };
