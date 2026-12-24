// The filters besides the search: one row on a wide screen, the sheet's on a narrow one.
import type { VNode } from "preact";
import { Checkbox } from "../../components/atoms/checkbox.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { Select } from "../../components/molecules/select.tsx";
import { MultiChoice } from "../../components/organisms/multi-choice.tsx";
import type { Option } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { addMonths, formatShortMonth, formatTypedDate, monthOf } from "../../i18n/date.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { recordedMethods } from "../entry/method.ts";
import { currentMonth, type Filters, periodOf, withPeriod } from "./filters.ts";
import type { Names } from "./use-names.ts";

// Side by side from 768px up, sharing what the search leaves: one line at 1440, where a long value is
// cut off rather than wrapped.
const column = "md:min-w-28 md:max-w-72 md:flex-1";
const monthsAhead = 12;
const monthsBack = 24;
const monthPattern = /^\d{4}-\d{2}$/u;

interface Props {
  filters: Filters;
  // Empty until the names have arrived.
  names: Names;
  onChange: (filters: Filters) => void;
}

// Newest first; a month the address asks for outside the range is listed too.
function months(selected: string): string[] {
  const first = `${currentMonth()}-01`;
  const listed = Array.from({ length: monthsAhead + monthsBack + 1 }, (_, index) =>
    monthOf(addMonths(first, monthsAhead - index)),
  );
  const extra = monthPattern.test(selected) && !listed.includes(selected);
  return extra ? [...listed, selected].sort().reverse() : listed;
}

function Period({ filters, onChange }: Props): VNode {
  const { locale, t } = useI18n();
  const selected = periodOf(filters);
  const typed = (date: string | undefined): string =>
    date === undefined ? "…" : formatTypedDate(date, locale);
  const range: Option[] =
    selected === "range"
      ? [{ value: "range", label: `${typed(filters.from)} – ${typed(filters.to)}` }]
      : [];
  const options = [
    ...range,
    { value: "all", label: t("entries.all_time") },
    ...months(selected).map((month) => ({ value: month, label: formatShortMonth(month, locale) })),
  ];
  return (
    <Select
      label={t("entries.period")}
      options={options}
      value={selected}
      onChange={(period): void => onChange(withPeriod(filters, period))}
    />
  );
}

function Accounts({ filters, names, onChange }: Props): VNode {
  const { t } = useI18n();
  return (
    <MultiChoice
      label={t("entry.account")}
      options={names.accounts.map((account) => ({
        value: account.id,
        label: account.name,
        icon: (
          <ItemIcon
            kind="account"
            icon={shownIcon(account)}
            color={shownColor(account)}
            size="cell"
          />
        ),
      }))}
      selected={filters.accountIds}
      summary={{
        none: t("entries.all_accounts"),
        several: (count) => t("entries.accounts_selected", { count }),
      }}
      onChange={(accountIds): void => onChange({ ...filters, accountIds })}
    />
  );
}

function Tags({ filters, names, onChange }: Props): VNode {
  const { t } = useI18n();
  return (
    <MultiChoice
      label={t("entries.tag")}
      options={names.tags.map(({ id, name }) => ({ value: id, label: name }))}
      selected={filters.tagIds}
      summary={{
        none: t("entries.all_tags"),
        several: (count) => t("entries.tags_selected", { count }),
      }}
      onChange={(tagIds): void => onChange({ ...filters, tagIds })}
    />
  );
}

function KindSelect({ filters, onChange }: Props): VNode {
  const { t } = useI18n();
  return (
    <Select
      label={t("entries.kind")}
      options={[
        { value: "all", label: t("entries.all") },
        { value: "expense", label: t("entry.expense") },
        { value: "income", label: t("entry.income") },
      ]}
      value={filters.kind ?? "all"}
      onChange={(value): void =>
        onChange({
          ...filters,
          kind: value === "expense" || value === "income" ? value : undefined,
        })
      }
    />
  );
}

function Methods({ filters, onChange }: Props): VNode {
  const { t } = useI18n();
  const asked = [...recordedMethods, "none" as const];
  return (
    <MultiChoice
      label={t("entries.method")}
      options={asked.map((method) => ({ value: method, label: t(`method.${method}`) }))}
      selected={filters.methods}
      summary={{
        none: t("entries.all_methods"),
        several: (count) => t("entries.methods_selected", { count }),
      }}
      onChange={(chosen): void =>
        onChange({ ...filters, methods: asked.filter((method) => chosen.includes(method)) })
      }
    />
  );
}

function FilterFields(props: Props): VNode {
  const { t } = useI18n();
  const { filters, onChange } = props;
  return (
    <>
      <div class={column}>
        <Period {...props} />
      </div>
      <div class={column}>
        <Accounts {...props} />
      </div>
      {filters.tab === "entries" ? (
        <div class={column}>
          <KindSelect {...props} />
        </div>
      ) : null}
      <div class={column}>
        <Tags {...props} />
      </div>
      {filters.tab === "entries" ? (
        <div class={column}>
          <Methods {...props} />
        </div>
      ) : null}
      <div class="shrink-0 whitespace-nowrap">
        <Checkbox
          label={t("entries.show_voided")}
          checked={filters.voided}
          onChange={(voided): void => onChange({ ...filters, voided })}
        />
      </div>
    </>
  );
}

export { FilterFields };
