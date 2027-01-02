// The filters besides the search: one row on a wide screen, the sheet's on a narrow one.
import type { VNode } from "preact";
import { Checkbox } from "../../components/atoms/checkbox.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { MonthSwitcher } from "../../components/organisms/month-switcher.tsx";
import { MultiChoice } from "../../components/organisms/multi-choice.tsx";
import { Select } from "../../components/organisms/select.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatTypedDate } from "../../i18n/date.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { recordedMethods } from "../entry/method.ts";
import { type Filters, periodOf, withPeriod } from "./filters.ts";
import type { Names } from "./use-names.ts";

// Side by side from 768px up, sharing what the search leaves: one line at 1440, where a long value is
// cut off rather than wrapped.
const column = "md:min-w-28 md:max-w-72 md:flex-1";
const monthPattern = /^\d{4}-\d{2}$/u;

interface Props {
  filters: Filters;
  // Empty until the names have arrived.
  names: Names;
  onChange: (filters: Filters) => void;
}

// A month, all of time, or a range of dates that the address asked for.
function Period({ filters, onChange }: Props): VNode {
  const { locale, t } = useI18n();
  const selected = periodOf(filters);
  const typed = (date: string | undefined): string =>
    date === undefined ? "…" : formatTypedDate(date, locale);
  const shared = {
    onChange: (month: string): void => onChange(withPeriod(filters, month)),
    onAllTime: (): void => onChange(withPeriod(filters, "all")),
  };
  if (monthPattern.test(selected)) {
    return <MonthSwitcher month={selected} {...shared} />;
  }
  const range = `${typed(filters.from)} – ${typed(filters.to)}`;
  return <MonthSwitcher reads={selected === "all" ? t("entries.all_time") : range} {...shared} />;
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
      <div class="shrink-0">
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
