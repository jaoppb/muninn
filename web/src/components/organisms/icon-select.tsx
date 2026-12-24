// A select whose options draw an icon beside their name, which a native select cannot.
import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { frame, popup } from "../shared/classes.ts";
import { type Listbox, useListbox } from "../shared/use-listbox.ts";
import type { ControlProps, IconOption } from "../types.ts";

interface Props {
  label: string;
  options: readonly IconOption[];
  // The empty string shows the placeholder.
  value: string;
  onChange: (value: string) => void;
  // The heading over the options.
  group?: string | undefined;
  error?: string | undefined;
  disabled?: boolean;
}

interface ListProps extends Pick<Props, "label" | "options" | "value" | "group"> {
  listbox: Listbox;
}

// A dialog scrolls, and would leave the lower options out of sight.
function useInSight(active: number) {
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    list.current?.querySelectorAll("[role=option]")[active]?.scrollIntoView?.({ block: "nearest" });
  }, [active]);
  return list;
}

function List({ label, options, value, group, listbox }: ListProps): VNode {
  const { active, listId, pick } = listbox;
  const list = useInSight(active);
  return (
    <div
      ref={list}
      id={listId}
      role="listbox"
      aria-label={label}
      tabIndex={-1}
      class={`${popup} top-full right-0 left-0 mt-1 max-h-60 overflow-y-auto border-border-default`}
    >
      {group === undefined ? null : (
        <p aria-hidden="true" class="p-2 text-label text-text-secondary">
          {group}
        </p>
      )}
      {options.map((option, index) => (
        <button
          type="button"
          key={option.value}
          id={`${listId}-${index}`}
          role="option"
          tabIndex={-1}
          aria-selected={option.value === value}
          class={`flex w-full cursor-pointer items-center gap-2 rounded-sm p-2 text-left text-body text-text-primary ${index === active ? "bg-accent-subtle outline-2 -outline-offset-2 outline-accent-graphic" : ""}`}
          // Keeps the focus on the button, so the pick happens before it blurs.
          onMouseDown={(event): void => event.preventDefault()}
          onClick={(): void => pick(option.value)}
        >
          {option.icon}
          {option.label}
        </button>
      ))}
    </div>
  );
}

function Control(props: Props & { described: ControlProps }): VNode {
  const { options, value, onChange, disabled = false, described } = props;
  const { t } = useI18n();
  const listbox = useListbox({
    values: options.map((option) => option.value),
    value,
    onPick: onChange,
  });
  const selected = options.find((option) => option.value === value);
  const { open, listId, active } = listbox;
  return (
    <div class="relative">
      <button
        {...described}
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={listId}
        aria-activedescendant={open ? `${listId}-${active}` : undefined}
        value={value}
        disabled={disabled}
        class={`${frame} cursor-pointer text-left focus-visible:outline-2 focus-visible:-outline-offset-1 focus-visible:outline-accent-graphic aria-invalid:outline-2 aria-invalid:-outline-offset-1 aria-invalid:outline-danger-solid disabled:bg-bg-subtle disabled:text-text-secondary`}
        // An empty list has nothing to open.
        onClick={options.length === 0 ? undefined : listbox.toggle}
        onKeyDown={options.length === 0 ? undefined : listbox.onKeyDown}
        onBlur={listbox.close}
      >
        {selected?.icon}
        <span class="min-w-0 flex-1 truncate">{selected?.label ?? t("common.choose")}</span>
        <Icon name="chevron-down" />
      </button>
      {open ? <List {...props} listbox={listbox} /> : null}
    </div>
  );
}

function IconSelect(props: Props): VNode {
  const { label, error } = props;
  return (
    <FieldShell label={label} error={error}>
      {(described): VNode => <Control {...props} described={described} />}
    </FieldShell>
  );
}

export { IconSelect };
