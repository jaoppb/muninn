import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { TagChip } from "../atoms/tag-chip.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { bare, frame } from "../shared/classes.ts";
import { OptionList } from "../shared/option-list.tsx";
import { type Choice, type Named, useCombobox } from "../shared/use-combobox.ts";

interface Props {
  // The tags that can be chosen: the active ones.
  options: readonly Named[];
  selected: readonly Named[];
  onChange: (selected: readonly Named[]) => void;
  // The caller creates the tag and adds it to `selected`.
  onCreate: (name: string) => void;
  error?: string | undefined;
  disabled?: boolean;
}

// Multi-choice tags; creates a tag by typing its name.
function TagPicker(props: Props): VNode {
  const { options, selected, onChange, onCreate, error, disabled = false } = props;
  const { t } = useI18n();
  const combobox = useCombobox({
    items: [...options, ...selected.filter((tag) => !options.some(({ id }) => id === tag.id))],
    hidden: selected.map((tag) => tag.id),
    onPick: (choice: Choice): void =>
      choice.create ? onCreate(choice.name) : onChange([...selected, choice.item]),
  });
  const remove = (id: string): void => onChange(selected.filter((tag) => tag.id !== id));
  return (
    <FieldShell label={t("picker.tags")} error={error} dimmed={disabled}>
      {(described): VNode => (
        <div class="relative">
          <div class={`${frame} flex-wrap py-1`}>
            {selected.map((tag) => (
              <TagChip
                key={tag.id}
                name={tag.name}
                icon={tag.icon}
                onRemove={(): void => remove(tag.id)}
                disabled={disabled}
              />
            ))}
            <input
              {...combobox.input}
              {...described}
              class={`${bare} basis-24`}
              placeholder={t("picker.tags_add")}
              value={combobox.query}
              disabled={disabled}
              onInput={(event): void => combobox.setQuery(event.currentTarget.value)}
              onKeyDown={(event): void => {
                const last = selected.at(-1);
                if (event.key === "Backspace" && combobox.query === "" && last !== undefined) {
                  remove(last.id);
                }
                combobox.input.onKeyDown?.(event);
              }}
            />
          </div>
          <OptionList
            combobox={combobox}
            label={t("picker.tags")}
            createLabel={(name) => t("picker.tags_create", { name })}
          />
        </div>
      )}
    </FieldShell>
  );
}

export { TagPicker };
