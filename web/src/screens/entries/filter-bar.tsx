// The search and the filters. Below 768px the filters are in a sheet, applied together.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { Dialog } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { FilterFields } from "./filter-fields.tsx";
import { cleared, type Filters, longestSearch } from "./filters.ts";
import type { Names } from "./use-names.ts";

// How long typing rests before the search is sent.
const restMs = 300;

interface Props {
  filters: Filters;
  names: Names;
  onChange: (filters: Filters) => void;
}

// The text is the person's while they type; the address follows once they rest.
function useSearchText({ filters, onChange }: Props) {
  const [text, setText] = useState(filters.search);
  const sent = useRef(filters.search);
  const latest = useRef({ filters, onChange });
  latest.current = { filters, onChange };
  useEffect(() => {
    if (filters.search !== sent.current) {
      sent.current = filters.search;
      setText(filters.search);
    }
  }, [filters.search]);
  useEffect(() => {
    if (text === sent.current) {
      return;
    }
    const timer = setTimeout(() => {
      sent.current = text;
      latest.current.onChange({ ...latest.current.filters, search: text });
    }, restMs);
    return (): void => clearTimeout(timer);
  }, [text]);
  return [text, setText] as const;
}

function Sheet({ filters, names, onChange, onClose }: Props & { onClose: () => void }): VNode {
  const { t } = useI18n();
  const [draft, setDraft] = useState(filters);
  const apply = (chosen: Filters): void => {
    onChange({ ...chosen, search: filters.search });
    onClose();
  };
  return (
    <Dialog title={t("entries.filters")} onClose={onClose}>
      <div class="flex flex-col gap-3">
        <FilterFields filters={draft} names={names} onChange={setDraft} />
        <Button onClick={(): void => apply(draft)}>{t("entries.apply")}</Button>
        <Button variant="secondary" onClick={(): void => apply({ ...cleared, tab: filters.tab })}>
          {t("entries.clear_filters")}
        </Button>
      </div>
    </Dialog>
  );
}

function FilterBar(props: Props): VNode {
  const { t } = useI18n();
  const [text, setText] = useSearchText(props);
  const [sheet, setSheet] = useState(false);
  return (
    <div class="flex flex-wrap items-end gap-3">
      <div class="min-w-0 flex-1 md:w-48 md:flex-none">
        <Field
          label={t("entries.search")}
          value={text}
          onChange={setText}
          input={{
            type: "text",
            name: "search",
            autocomplete: "off",
            placeholder: t(
              props.filters.tab === "transfers"
                ? "transfers.search_placeholder"
                : "entries.search_placeholder",
            ),
            maxLength: longestSearch,
          }}
        />
      </div>
      <div class="md:hidden">
        <Button variant="secondary" aria-haspopup="dialog" onClick={(): void => setSheet(true)}>
          {t("entries.filters")}
        </Button>
      </div>
      <div class="hidden md:contents">
        <FilterFields {...props} />
      </div>
      {sheet ? <Sheet {...props} onClose={(): void => setSheet(false)} /> : null}
    </div>
  );
}

export { FilterBar };
