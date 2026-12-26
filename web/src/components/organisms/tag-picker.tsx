import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Glyph } from "../atoms/item-icon.tsx";
import { TagChip } from "../atoms/tag-chip.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { bare, frame } from "../shared/classes.ts";
import { ListArrow } from "../shared/list-arrow.tsx";
import { OptionList } from "../shared/option-list.tsx";
import { SearchFailed } from "../shared/search-failed.tsx";
import { type Choice, type Named, type Search, useCombobox } from "../shared/use-combobox.ts";

interface Props {
  // The tags that can be chosen: the active ones.
  options: readonly Named[];
  selected: readonly Named[];
  onChange: (selected: readonly Named[]) => void;
  // The caller creates the tag and adds it to `selected`.
  onCreate: (name: string) => void;
  // The options are searched by the caller; without it they are filtered here.
  search?: Search;
  error?: string | undefined;
  disabled?: boolean;
}

function optionGlyph(tag: Named): VNode {
  return <Glyph kind="tag" icon={tag.look?.icon} color={tag.look?.color} class="size-4" />;
}

// Multi-choice tags; creates a tag by typing its name.
function TagPicker(props: Props): VNode {
  const { options, selected, onChange, onCreate, search, error, disabled = false } = props;
  const { t } = useI18n();
  const combobox = useCombobox({
    items: [...options, ...selected.filter((tag) => !options.some(({ id }) => id === tag.id))],
    hidden: selected.map((tag) => tag.id),
    search,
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
                icon={tag.look?.icon}
                color={tag.look?.color}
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
            <ListArrow combobox={combobox} disabled={disabled} />
          </div>
          <OptionList
            combobox={combobox}
            label={t("picker.tags")}
            createLabel={(name) => t("picker.tags_create", { name })}
            leading={optionGlyph}
          />
          {search === undefined ? null : (
            <SearchFailed combobox={combobox} search={search} label={t("picker.tags")} />
          )}
        </div>
      )}
    </FieldShell>
  );
}

export { TagPicker };
