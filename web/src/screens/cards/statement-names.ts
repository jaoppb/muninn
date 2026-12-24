// A statement is named by the month it is due.
import { addMonths, formatCalendarDate } from "../../i18n/date.ts";
import type { Locale } from "../../i18n/locale.ts";
import type { Summary } from "./statement-requests.ts";

const monthName = (summary: Summary | undefined, locale: Locale): string =>
  summary === undefined ? "" : formatCalendarDate(summary.dueDate, locale, { month: "long" });

// The closed one owing the longest, else the one open now. `statements` are latest first.
function firstShown(statements: readonly Summary[]): string | undefined {
  const oldest = [...statements].reverse();
  const owing = oldest.find(({ status }) => status === "closed" || status === "partly_paid");
  const current = oldest.find(({ status }) => status === "open");
  return (owing ?? current ?? statements[0])?.closingDate;
}

// The month of the statement beside `of`, `step` places later, listed or not.
function monthBeside(of: Summary, step: 1 | -1, locale: Locale): string {
  const dueDate = addMonths(of.dueDate, step);
  return monthName({ ...of, dueDate }, locale);
}

export { firstShown, monthBeside, monthName };
