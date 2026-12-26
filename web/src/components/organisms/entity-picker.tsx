import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { FieldShell } from "../molecules/field-shell.tsx";
import { bare, control } from "../shared/classes.ts";
import { ListArrow } from "../shared/list-arrow.tsx";
import { OptionList } from "../shared/option-list.tsx";
import { SearchFailed } from "../shared/search-failed.tsx";
import {
  type Choice,
  folded,
  type Named,
  type Search,
  useCombobox,
} from "../shared/use-combobox.ts";

interface Props {
  kind: "bank" | "place" | "source";
  // The ones that can be chosen: the active ones.
  options: readonly Named[];
  selected: Named | undefined;
  onChange: (selected: Named | undefined) => void;
  // The caller creates it and makes it `selected`.
  onCreate: (name: string) => void;
  // The options are searched by the caller; without it they are filtered here.
  search?: Search;
  // Drawn beside each name.
  leading?: (item: Named) => VNode;
  error?: string | undefined;
  disabled?: boolean;
}

// Single choice of a bank, place or source; creates one by typing its name.
function EntityPicker(props: Props): VNode {
  const { kind, options, selected, onChange, onCreate, leading, error, disabled = false } = props;
  const { search } = props;
  const { t } = useI18n();
  const [editing, setEditing] = useState(false);
  const combobox = useCombobox({
    items: options,
    search,
    onPick: (choice: Choice): void => {
      setEditing(false);
      if (choice.create) {
        onCreate(choice.name);
      } else {
        onChange(choice.item);
      }
    },
    // Emptying the field clears the choice and typing a name in full makes it; the rest is dropped.
    onLeave: (query): void => {
      setEditing(false);
      if (!editing) {
        return;
      }
      const named = options.find((option) => folded(option.name) === folded(query));
      if (query === "" || named !== undefined) {
        onChange(named);
      } else if (search !== undefined && !search.settled) {
        search.find(query).then((found) => found !== undefined && onChange(found));
      }
    },
  });
  const label = t(`picker.${kind}`);
  return (
    <FieldShell label={label} error={error}>
      {(described): VNode => (
        <div class="relative">
          <div class={control}>
            {editing || selected === undefined ? null : leading?.(selected)}
            <input
              {...combobox.input}
              {...described}
              class={bare}
              placeholder={t(`picker.${kind}_placeholder`)}
              value={editing ? combobox.query : (selected?.name ?? "")}
              disabled={disabled}
              onInput={(event): void => {
                setEditing(true);
                combobox.setQuery(event.currentTarget.value);
              }}
            />
            <ListArrow combobox={combobox} disabled={disabled} />
          </div>
          <OptionList
            combobox={combobox}
            label={label}
            createLabel={(name) => t(`picker.${kind}_create`, { name })}
            {...(leading === undefined ? {} : { leading })}
          />
          {search === undefined ? null : (
            <SearchFailed combobox={combobox} search={search} label={label} />
          )}
        </div>
      )}
    </FieldShell>
  );
}

export { EntityPicker };
