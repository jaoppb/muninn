// The options of the picker: one tab stop, the arrows move without choosing.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { IconOption } from "../molecules/icon-option.tsx";
import { columnsOf, stepFrom } from "../shared/grid-keys.ts";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import type { Section } from "../shared/icon-sections.ts";

interface Props {
  kind: ItemKind;
  sections: readonly Section[];
  value: IconKey | null;
  onPick: (value: IconKey | null) => void;
}

const idOf = (key: IconKey | null): string => key ?? "default";

// The option Tab reaches: where the arrows last went, else the selected one, else the first.
function useTabStop({ sections, value }: Props) {
  const [moved, setMoved] = useState<string | undefined>(undefined);
  const shown = sections.flatMap(({ keys }) => keys.map(idOf));
  const stop = [moved, idOf(value)].find((id) => id !== undefined && shown.includes(id));
  const onKeyDown = (event: KeyboardEvent): void => {
    const list = event.currentTarget as HTMLElement;
    const from = (event.target as HTMLElement).dataset.option ?? "";
    const groups = sections.map(({ keys }) => keys.map(idOf));
    const columns = columnsOf(list.querySelector("[data-grid]"));
    const next = stepFrom({ groups, columns }, from, event.key);
    if (next !== undefined) {
      event.preventDefault();
      setMoved(next);
      list.querySelector<HTMLElement>(`[data-option="${next}"]`)?.focus();
    }
  };
  return { stop: stop ?? shown[0], onKeyDown };
}

function Group({ section, grid }: { section: Section; grid: Props & { stop: string } }): VNode {
  const { t } = useI18n();
  const { kind, value, stop, onPick } = grid;
  const label = section.label === undefined ? undefined : t(section.label);
  const nameOf = (key: IconKey | null): string =>
    key === null ? t("icon.default") : t(`icon.${key}`);
  return (
    <fieldset aria-label={label ?? t("icon.default")} class="m-0 flex min-w-0 flex-col gap-3 p-0">
      {label === undefined ? null : (
        <span aria-hidden="true" class="text-label text-text-secondary">
          {label}
        </span>
      )}
      {/* As many 40px columns as fit, the leftover shared into the gaps between them. */}
      <div
        data-grid={label === undefined ? undefined : "true"}
        class={
          label === undefined
            ? "flex"
            : "grid grid-cols-[repeat(auto-fill,2.5rem)] justify-between gap-x-1 gap-y-2"
        }
      >
        {section.keys.map((key) => (
          <IconOption
            key={idOf(key)}
            kind={kind}
            value={key}
            name={nameOf(key)}
            selected={key === value}
            tabStop={idOf(key) === stop}
            onPick={(): void => onPick(key)}
          />
        ))}
      </div>
    </fieldset>
  );
}

function IconGrid(props: Props): VNode {
  const { t } = useI18n();
  const { stop = "default", onKeyDown } = useTabStop(props);
  return (
    <div
      role="listbox"
      aria-label={t("icon.field")}
      tabIndex={-1}
      class="flex flex-col gap-3"
      onKeyDown={onKeyDown}
    >
      {props.sections.map((section) => (
        <Group key={section.id} section={section} grid={{ ...props, stop }} />
      ))}
    </div>
  );
}

export { IconGrid };
