import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { bare, control } from "../shared/classes.ts";
import { OptionList } from "../shared/option-list.tsx";
import { type Choice, folded, type Named, useCombobox } from "../shared/use-combobox.ts";

interface Props {
  kind: "bank" | "place" | "source";
  // The ones that can be chosen: the active ones.
  options: readonly Named[];
  selected: Named | undefined;
  onChange: (selected: Named | undefined) => void;
  // The caller creates it and makes it `selected`.
  onCreate: (name: string) => void;
  // Drawn beside each name.
  leading?: (item: Named) => VNode;
  error?: string | undefined;
  disabled?: boolean;
}

// Single choice of a bank, place or source; creates one by typing its name.
function EntityPicker(props: Props): VNode {
  const { kind, options, selected, onChange, onCreate, leading, error, disabled = false } = props;
  const { t } = useI18n();
  const [editing, setEditing] = useState(false);
  const combobox = useCombobox({
    items: options,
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
      const named = options.find((option) => folded(option.name) === folded(query));
      if (editing && (query === "" || named !== undefined)) {
        onChange(named);
      }
      setEditing(false);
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
            <Icon name="chevron-down" />
          </div>
          <OptionList
            combobox={combobox}
            label={label}
            createLabel={(name) => t(`picker.${kind}_create`, { name })}
            {...(leading === undefined ? {} : { leading })}
          />
        </div>
      )}
    </FieldShell>
  );
}

export { EntityPicker };
