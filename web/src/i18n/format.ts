// Numbers and dates in the person's locale.
import type { Locale } from "./locale.ts";

function formatNumber(value: number, locale: Locale): string {
  return new Intl.NumberFormat(locale).format(value);
}

// `date` is a calendar date, `YYYY-MM-DD`: it is the same day in every time zone.
function formatDate(date: string, locale: Locale): string {
  const format = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeZone: "UTC" });
  return format.format(new Date(`${date}T00:00:00Z`));
}

// `instant` is RFC 3339; it shows in the browser's time zone.
function formatInstant(instant: string, locale: Locale): string {
  const format = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" });
  return format.format(new Date(instant));
}

export { formatDate, formatInstant, formatNumber };
