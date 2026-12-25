// A select whose options draw an icon beside their name, which a native select cannot.
import type { VNode } from "preact";
import { useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { FieldShell } from "../molecules/field-shell.tsx";
import { frame, optionState, popup } from "../shared/classes.ts";
import { listPlacement } from "../shared/place.ts";
import { useInSight } from "../shared/use-in-sight.ts";
import { type Listbox, useListbox } from "../shared/use-listbox.ts";
import { useNarrow } from "../shared/use-narrow.ts";
import { usePopover } from "../shared/use-popover.ts";
import type { ControlProps, IconOption } from "../types.ts";
import { Popup } from "./popup.tsx";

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

// The list draws its own box from 768px up.
const sheetOnly = { class: "", align: "start", fit: "shrink" } as const;

interface ListProps extends Pick<Props, "label" | "options" | "value" | "group"> {
  listbox: Listbox;
}

function Options({ options, value, group, listbox }: Omit<ListProps, "label">): VNode {
  const { active, listId, pick } = listbox;
  return (
    <>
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
          class={`flex w-full cursor-pointer items-center gap-2 rounded-sm p-2 text-left text-body text-text-primary max-md:min-h-11 ${optionState(index === active)}`}
          // Keeps the focus where it is, so the pick happens before it blurs.
          onMouseDown={(event): void => event.preventDefault()}
          onClick={(): void => pick(option.value)}
        >
          {option.icon}
          {option.label}
          {option.value === value ? (
            <span data-check="true" class="ml-auto inline-flex">
              <Icon name="check" />
            </span>
          ) : null}
        </button>
      ))}
    </>
  );
}

// From 768px up: the focus stays on the button.
function FloatingList(props: ListProps): VNode {
  const { active, listId, close } = props.listbox;
  const list = useRef<HTMLDivElement>(null);
  // A dialog scrolls, and would leave the lower options out of sight.
  useInSight(list, active, true);
  usePopover(list, { ...listPlacement, open: true, onHidden: close });
  return (
    <div
      ref={list}
      popover="manual"
      id={listId}
      role="listbox"
      aria-label={props.label}
      tabIndex={-1}
      class={`${popup} w-(--popup-width) border-border-default`}
      onMouseDown={(event): void => event.preventDefault()}
    >
      <Options {...props} />
    </div>
  );
}

// In a sheet the button is out of reach: the list takes the focus and the keys.
function SheetList(props: ListProps): VNode {
  const { active, listId, onKeyDown } = props.listbox;
  const list = useRef<HTMLDivElement>(null);
  useInSight(list, active, true);
  return (
    <div
      ref={list}
      id={listId}
      role="listbox"
      aria-label={props.label}
      aria-activedescendant={`${listId}-${active}`}
      tabIndex={0}
      data-initial-focus={true}
      class="flex flex-col rounded-sm"
      onKeyDown={onKeyDown}
    >
      <Options {...props} />
    </div>
  );
}

function List(props: ListProps & { narrow: boolean }): VNode {
  const { label, listbox, narrow } = props;
  return narrow ? (
    <Popup title={label} onClose={listbox.close} box={sheetOnly}>
      <SheetList {...props} />
    </Popup>
  ) : (
    <FloatingList {...props} />
  );
}

function Control(props: Props & { described: ControlProps }): VNode {
  const { options, value, onChange, disabled = false, described } = props;
  const { t } = useI18n();
  const narrow = useNarrow();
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
        // A sheet takes the focus from the button, and closes by itself.
        onBlur={narrow ? undefined : listbox.close}
      >
        {selected?.icon}
        <span class="min-w-0 flex-1 truncate">{selected?.label ?? t("common.choose")}</span>
        <Icon name="chevron-down" />
      </button>
      {open ? <List {...props} listbox={listbox} narrow={narrow} /> : null}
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
