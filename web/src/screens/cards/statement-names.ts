// A statement is named by the month of the card's normal due day, before a weekend or a holiday
// moves it, so that every month names one statement.
import { addMonths, formatCalendarDate, monthOf } from "../../i18n/date.ts";
import type { Locale } from "../../i18n/locale.ts";
import type { Summary } from "./statement-requests.ts";

interface Days {
  closingDay: number;
  dueDay: number;
}

const monthBeside = (month: string, step: 1 | -1): string =>
  monthOf(addMonths(`${month}-01`, step));

// Due after the closing day in the same month, else in the next one. Counted from the month it
// closes in: there is one closing a month, even where a short month cuts the days.
function statementMonth(closingDate: string, { closingDay, dueDay }: Days): string {
  const closing = monthOf(closingDate);
  return dueDay > closingDay ? closing : monthBeside(closing, 1);
}

const monthName = (month: string, locale: Locale): string =>
  formatCalendarDate(`${month}-01`, locale, { month: "long" });

// The closed one owing the longest, else the one open now. `statements` are latest first.
function firstShown(statements: readonly Summary[]): string | undefined {
  const oldest = [...statements].reverse();
  const owing = oldest.find(({ status }) => status === "closed" || status === "partly_paid");
  const current = oldest.find(({ status }) => status === "open");
  return (owing ?? current ?? statements[0])?.closingDate;
}

export { firstShown, monthBeside, monthName, statementMonth };
