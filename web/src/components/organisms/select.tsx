// The one select of the app: a button that opens Muninn's list, by the keyboard as a native select.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { frame } from "../shared/classes.ts";
import { useNarrow } from "../shared/use-narrow.ts";
import { useSelect } from "../shared/use-select.ts";
import type { ControlProps, Option } from "../types.ts";
import { SelectList } from "./select-list.tsx";

interface Props {
  label: string;
  options: readonly Option[];
  // The empty string shows the placeholder.
  value: string;
  onChange: (value: string) => void;
  // The heading over the options.
  group?: string | undefined;
  error?: string | undefined;
  help?: string | undefined;
  disabled?: boolean;
}

const look = `${frame} cursor-pointer text-left focus-visible:outline-2 focus-visible:-outline-offset-1 focus-visible:outline-accent-graphic aria-invalid:outline-2 aria-invalid:-outline-offset-1 aria-invalid:outline-danger-solid disabled:cursor-default disabled:bg-bg-subtle disabled:text-text-secondary`;

function Control(props: Props & { described: ControlProps }): VNode {
  const { label, options, value, onChange, group, disabled = false, described } = props;
  const { t } = useI18n();
  const narrow = useNarrow();
  const select = useSelect({ options, value, onPick: onChange });
  const selected = options.find((option) => option.value === value);
  const { open, listId, active, shown } = select;
  // An empty list has nothing to open.
  const empty = options.length === 0;
  return (
    <div ref={select.root} class="relative">
      <button
        {...described}
        ref={select.button}
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listId}
        aria-activedescendant={open && shown.length > 0 ? `${listId}-${active}` : undefined}
        value={value}
        disabled={disabled}
        class={look}
        // A click the keyboard made has no count, and shows the highlight.
        onClick={empty ? undefined : (event): void => select.toggle(event.detail === 0)}
        onKeyDown={empty ? undefined : (event): void => select.onKeyDown(event, "button")}
      >
        {selected?.icon}
        <span class="min-w-0 flex-1 truncate">
          {selected?.code ?? selected?.label ?? t("common.choose")}
        </span>
        <Icon name="chevron-down" />
      </button>
      {open ? (
        <SelectList label={label} value={value} group={group} select={select} narrow={narrow} />
      ) : null}
    </div>
  );
}

function Select(props: Props): VNode {
  const { label, error, help } = props;
  return (
    <FieldShell label={label} error={error} help={help}>
      {(described): VNode => <Control {...props} described={described} />}
    </FieldShell>
  );
}

export { Select };
