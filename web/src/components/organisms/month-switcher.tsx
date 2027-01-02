// A month at a time by the arrows, or any month from the panel its name opens.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { addMonths, formatMonth, monthOf } from "../../i18n/date.ts";
import { Icon } from "../atoms/icon.tsx";
import { IconButton } from "../atoms/icon-button.tsx";
import { floating, focusRing } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import { MonthPanel } from "./month-panel.tsx";
import { Popup } from "./popup.tsx";

type Props = {
  onChange: (month: string) => void;
  onAllTime?: () => void;
} & (
  | // `YYYY-MM`.
  { month: string; reads?: undefined }
  // What the period reads when it is not one month; the arrows then have nowhere to go.
  | { month?: undefined; reads: string }
);

const box = {
  class: `${floating} w-70 rounded-md border border-border-default bg-bg-surface p-3`,
  align: "start",
  fit: "move",
  dialog: true,
} as const;

function Period({ month, reads, onChange, onAllTime }: Props): VNode {
  const { locale, t } = useI18n();
  const panel = useDisclosure();
  const text = month === undefined ? reads : formatMonth(month, locale);
  const picked = (choose: () => void): void => {
    panel.close();
    choose();
  };
  return (
    <div ref={panel.root}>
      <button
        type="button"
        aria-haspopup="dialog"
        aria-expanded={panel.open}
        aria-label={`${t("date.period")}: ${text}`}
        class={`flex min-h-11 cursor-pointer items-center gap-2 rounded-md px-2 text-title text-text-primary hover:bg-bg-subtle md:min-h-10 ${focusRing}`}
        onClick={panel.toggle}
      >
        <span aria-live="polite">{text}</span>
        <Icon name="chevron-down" />
      </button>
      {panel.open ? (
        <Popup title={t("date.period")} onClose={panel.close} box={box}>
          <MonthPanel
            month={month}
            onPick={(chosen): void => picked(() => onChange(chosen))}
            onAllTime={onAllTime === undefined ? undefined : (): void => picked(onAllTime)}
          />
        </Popup>
      ) : null}
    </div>
  );
}

function MonthSwitcher(props: Props): VNode {
  const { t } = useI18n();
  const { month, onChange } = props;
  const move = (months: number): void => {
    if (month !== undefined) {
      onChange(monthOf(addMonths(`${month}-01`, months)));
    }
  };
  return (
    <div class="flex items-center gap-1">
      <IconButton
        icon="chevron-left"
        label={t("date.previous_month")}
        disabled={month === undefined}
        onClick={() => move(-1)}
      />
      <Period {...props} />
      <IconButton
        icon="chevron-right"
        label={t("date.next_month")}
        disabled={month === undefined}
        onClick={() => move(1)}
      />
    </div>
  );
}

export { MonthSwitcher };
