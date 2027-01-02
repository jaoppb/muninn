// The months of a year, to jump to any of them. The years have no limit.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { formatMonth, formatMonthName, monthOf, today } from "../../i18n/date.ts";
import { Button } from "../atoms/button.tsx";
import { IconButton } from "../atoms/icon-button.tsx";
import { focusRing } from "../shared/classes.ts";

interface Props {
  // `YYYY-MM`; absent when the period is not one month.
  month?: string | undefined;
  onPick: (month: string) => void;
  // Offered where every month can be read at once.
  onAllTime?: (() => void) | undefined;
}

const columns = 3;
// The `YYYY` of `YYYY-MM`.
const yearDigits = 4;
const inYear = Array.from({ length: 12 }, (_, index) => String(index + 1).padStart(2, "0"));

const steps: ReadonlyMap<string, number> = new Map([
  ["ArrowLeft", -1],
  ["ArrowRight", 1],
  ["ArrowUp", -columns],
  ["ArrowDown", columns],
]);

// The arrows walk the grid from the month that has the focus.
function move(event: KeyboardEvent & { currentTarget: HTMLButtonElement }): void {
  const step = steps.get(event.key);
  const cells = [...(event.currentTarget.parentElement?.querySelectorAll("button") ?? [])];
  if (step !== undefined) {
    event.preventDefault();
    cells[cells.indexOf(event.currentTarget) + step]?.focus();
  }
}

function Year({ year, onChange }: { year: number; onChange: (year: number) => void }): VNode {
  const { t } = useI18n();
  return (
    <div class="flex items-center justify-between">
      <IconButton
        icon="chevron-left"
        label={t("date.previous_year")}
        onClick={() => onChange(year - 1)}
      />
      <p aria-live="polite" class="text-body-strong">
        {year}
      </p>
      <IconButton
        icon="chevron-right"
        label={t("date.next_year")}
        onClick={() => onChange(year + 1)}
      />
    </div>
  );
}

function Months({ year, month, onPick }: Props & { year: number }): VNode {
  const { locale } = useI18n();
  const grid = useRef<HTMLDivElement>(null);
  const months = inYear.map((index) => `${year}-${index}`);
  // The month that has the focus when the panel opens.
  const first = useRef(month ?? monthOf(today()));
  const start = months.includes(first.current) ? first.current : months[0];
  // After the popup is shown: a hidden button takes no focus.
  useEffect(() => {
    grid.current?.querySelector<HTMLElement>("[data-initial-focus]")?.focus();
  }, []);
  return (
    <div ref={grid} class="grid grid-cols-3 gap-1">
      {months.map((each) => (
        <button
          type="button"
          key={each}
          aria-label={formatMonth(each, locale)}
          aria-pressed={each === month}
          data-initial-focus={each === start ? true : undefined}
          class={`h-11 cursor-pointer rounded-md text-body ${each === month ? "bg-accent-solid text-accent-on" : "text-text-primary hover:bg-bg-subtle"} ${focusRing}`}
          onClick={(): void => onPick(each)}
          onKeyDown={move}
        >
          {formatMonthName(each, locale)}
        </button>
      ))}
    </div>
  );
}

function MonthPanel(props: Props): VNode {
  const { t } = useI18n();
  const { month, onAllTime } = props;
  const [year, setYear] = useState(() => Number((month ?? today()).slice(0, yearDigits)));
  return (
    <div class="flex flex-col gap-2">
      <Year year={year} onChange={setYear} />
      <Months {...props} year={year} />
      {onAllTime === undefined ? null : (
        <Button variant="secondary" block={true} onClick={onAllTime}>
          {t("entries.all_time")}
        </Button>
      )}
    </div>
  );
}

export { MonthPanel };
