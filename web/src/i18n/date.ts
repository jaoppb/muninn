// Calendar dates as `YYYY-MM-DD` strings: the same day in every time zone.
import type { Locale } from "./locale.ts";

const isoLength = 10;
const monthLength = 7;
const daysPerWeek = 7;
const mondayShift = 6;

function utc(date: string): Date {
  return new Date(`${date}T00:00:00Z`);
}

function iso(date: Date): string {
  return date.toISOString().slice(0, isoLength);
}

function today(): string {
  const now = new Date();
  return iso(new Date(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())));
}

function addDays(date: string, days: number): string {
  const result = utc(date);
  result.setUTCDate(result.getUTCDate() + days);
  return iso(result);
}

// A day the target month does not have becomes its last day.
function addMonths(date: string, months: number): string {
  const start = utc(date);
  const last = new Date(Date.UTC(start.getUTCFullYear(), start.getUTCMonth() + months + 1, 0));
  last.setUTCDate(Math.min(start.getUTCDate(), last.getUTCDate()));
  return iso(last);
}

// 0 for Monday, 6 for Sunday.
function weekday(date: string): number {
  return (utc(date).getUTCDay() + mondayShift) % daysPerWeek;
}

function monthOf(date: string): string {
  return date.slice(0, monthLength);
}

// The weeks of a `YYYY-MM` month; days outside it are `undefined`.
function monthWeeks(month: string): (string | undefined)[][] {
  const first = `${month}-01`;
  const cells: (string | undefined)[] = Array.from({ length: weekday(first) });
  for (let day = first; monthOf(day) === month; day = addDays(day, 1)) {
    cells.push(day);
  }
  const count = Math.ceil(cells.length / daysPerWeek);
  return Array.from({ length: count }, (_, week) =>
    Array.from({ length: daysPerWeek }, (__, day) => cells[week * daysPerWeek + day]),
  );
}

function format(date: string, locale: Locale, options: Intl.DateTimeFormatOptions): string {
  return new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" }).format(utc(date));
}

function monthAndYear(month: string, locale: Locale, width: "long" | "short"): string {
  const text = format(`${month}-01`, locale, { month: width, year: "numeric" });
  return text.charAt(0).toLocaleUpperCase(locale) + text.slice(1);
}

// `December 2026`, `Dezembro de 2026`.
function formatMonth(month: string, locale: Locale): string {
  return monthAndYear(month, locale, "long");
}

// `Dec` or `dez`: a month of a grid, under its year.
function formatMonthName(month: string, locale: Locale): string {
  return format(`${month}-01`, locale, { month: "short" }).replace(".", "");
}

// `12/22` or `22/12`.
function formatDayMonth(date: string, locale: Locale): string {
  return format(date, locale, { day: "2-digit", month: "2-digit" });
}

// What a date field shows and accepts: `12/22/2026` or `22/12/2026`.
function formatTypedDate(date: string, locale: Locale): string {
  return format(date, locale, { day: "2-digit", month: "2-digit", year: "numeric" });
}

const typed = /^(?<first>\d{1,2})\/(?<second>\d{1,2})\/(?<year>\d{4})$/u;

// `undefined` when the text is not a real date in the locale's order.
function parseTypedDate(text: string, locale: Locale): string | undefined {
  const { first, second, year } = typed.exec(text.trim())?.groups ?? {};
  if (first === undefined || second === undefined || year === undefined) {
    return;
  }
  const [month, day] = locale === "en" ? [first, second] : [second, first];
  const date = `${year}-${month.padStart(2, "0")}-${day.padStart(2, "0")}`;
  const parsed = utc(date);
  return !Number.isNaN(parsed.getTime()) && iso(parsed) === date ? date : undefined;
}

export {
  addDays,
  addMonths,
  format as formatCalendarDate,
  formatDayMonth,
  formatMonth,
  formatMonthName,
  formatTypedDate,
  monthOf,
  monthWeeks,
  parseTypedDate,
  today,
  weekday,
};
