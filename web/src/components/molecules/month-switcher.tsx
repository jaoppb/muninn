import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { addMonths, formatMonth, monthOf } from "../../i18n/date.ts";
import { IconButton } from "../atoms/icon-button.tsx";

interface Props {
  // `YYYY-MM`.
  month: string;
  onChange: (month: string) => void;
}

function MonthSwitcher({ month, onChange }: Props): VNode {
  const { locale, t } = useI18n();
  const move = (months: number): void => onChange(monthOf(addMonths(`${month}-01`, months)));
  return (
    <div class="flex items-center gap-3">
      <IconButton icon="chevron-left" label={t("date.previous_month")} onClick={() => move(-1)} />
      <p aria-live="polite" class="text-title text-text-primary">
        {formatMonth(month, locale)}
      </p>
      <IconButton icon="chevron-right" label={t("date.next_month")} onClick={() => move(1)} />
    </div>
  );
}

export { MonthSwitcher };
