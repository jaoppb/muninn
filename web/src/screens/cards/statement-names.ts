// The server answers the month each statement is named by (`YYYY-MM`).
import { formatCalendarDate } from "../../i18n/date.ts";
import type { Locale } from "../../i18n/locale.ts";
import type { Summary } from "./statement-requests.ts";

const monthName = (month: string, locale: Locale): string =>
  formatCalendarDate(`${month}-01`, locale, { month: "long" });

// Later statements are open too: the one open now is the earliest of them.
function openNow(statements: readonly Summary[]): Summary | undefined {
  return statements.findLast(({ status }) => status === "open");
}

// The closed one owing the longest, else the one open now. `statements` are latest first.
function firstShown(statements: readonly Summary[]): string | undefined {
  const oldest = [...statements].reverse();
  const owing = oldest.find(({ status }) => status === "closed" || status === "partly_paid");
  return (owing ?? openNow(statements) ?? statements[0])?.period.closingDate;
}

export { firstShown, monthName, openNow };
