// Which statement a purchase goes into, worked out here for the preview, as the server does it
// with the card's current days. Banks do not settle on weekends and national holidays.
import { addDays, addMonths, monthOf, weekday } from "../../i18n/date.ts";

const saturday = 5;
const fixed = new Set([
  "01-01",
  "04-21",
  "05-01",
  "09-07",
  "10-12",
  "11-02",
  "11-15",
  "11-20",
  "12-25",
]);
// Carnival Monday and Tuesday, Good Friday and Corpus Christi.
const fromEaster = [-48, -47, -2, 60] as const;

// The Gregorian computus, in the anonymous form.
function easter(year: number): string {
  const golden = year % 19;
  const century = Math.floor(year / 100);
  const rest = year % 100;
  const drift = Math.floor((century - Math.floor((century + 8) / 25) + 1) / 3);
  const epact = (19 * golden + century - Math.floor(century / 4) - drift + 15) % 30;
  const leaps = 2 * (century % 4) + 2 * Math.floor(rest / 4);
  const toSunday = (32 + leaps - epact - (rest % 4)) % 7;
  const late = Math.floor((golden + 11 * epact + 22 * toSunday) / 451);
  const day = epact + toSunday - 7 * late + 114;
  const month = String(Math.floor(day / 31)).padStart(2, "0");
  return `${year}-${month}-${String((day % 31) + 1).padStart(2, "0")}`;
}

function isBusinessDay(date: string): boolean {
  const sunday = easter(Number(date.slice(0, 4)));
  const moving = fromEaster.some((days) => addDays(sunday, days) === date);
  return weekday(date) < saturday && !fixed.has(date.slice(5)) && !moving;
}

// The first day `day` of a month after `date`; a month too short ends on its last day.
function nextDay(day: number, date: string): string {
  const within = (of: string): string => {
    const last = addDays(addMonths(`${of}-01`, 1), -1);
    const asked = `${of}-${String(day).padStart(2, "0")}`;
    return asked < last ? asked : last;
  };
  const month = monthOf(date);
  const here = within(month);
  return here > date ? here : within(monthOf(addMonths(`${month}-01`, 1)));
}

function dueOf(closing: string, dueDay: number): string {
  let due = nextDay(dueDay, closing);
  while (!isBusinessDay(due)) {
    due = addDays(due, 1);
  }
  return due;
}

interface Days {
  closingDay: number;
  dueDay: number;
}

interface Dates {
  closing: string;
  due: string;
  // `YYYY-MM`, of the normal due day, as the server names it.
  month: string;
}

// Due after the closing day in the month it closes in, else in the next one.
function monthOfDue(closing: string, { closingDay, dueDay }: Days): string {
  const month = monthOf(closing);
  return dueDay > closingDay ? month : monthOf(addMonths(`${month}-01`, 1));
}

// The statements a purchase of `date` in `count` installments is on.
function statementDates(date: string, days: Days, count: number): Dates[] {
  const found: Dates[] = [];
  let closing = date;
  for (let index = 0; index < count; index += 1) {
    closing = nextDay(days.closingDay, closing);
    const due = dueOf(closing, days.dueDay);
    found.push({ closing, due, month: monthOfDue(closing, days) });
  }
  return found;
}

export { statementDates };
