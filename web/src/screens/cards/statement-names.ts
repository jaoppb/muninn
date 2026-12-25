// The server answers the month each statement is named by (`YYYY-MM`).
import { formatCalendarDate } from "../../i18n/date.ts";
import type { Locale } from "../../i18n/locale.ts";
import type { Summary } from "./statement-requests.ts";

const monthName = (month: string, locale: Locale): string =>
  formatCalendarDate(`${month}-01`, locale, { month: "long" });

// The closed one owing the longest, else the one open now. `statements` are latest first.
function firstShown(statements: readonly Summary[]): string | undefined {
  const oldest = [...statements].reverse();
  const owing = oldest.find(({ status }) => status === "closed" || status === "partly_paid");
  const current = oldest.find(({ status }) => status === "open");
  return (owing ?? current ?? statements[0])?.period.closingDate;
}

export { firstShown, monthName };
