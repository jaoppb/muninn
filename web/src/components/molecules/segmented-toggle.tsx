import type { VNode } from "preact";
import { useId } from "preact/hooks";
import type { Segment } from "../types.ts";

interface Props<Value extends string> {
  label: string;
  // Keeps the label for screen readers only.
  hideLabel?: boolean;
  // The smaller segments of the user menu.
  compact?: boolean;
  options: readonly Segment<Value>[];
  value: Value;
  onChange: (value: Value) => void;
}

// Native radios: one tab stop, arrows move the choice.
function SegmentedToggle<Value extends string>(props: Props<Value>): VNode {
  const { label, hideLabel = false, compact = false, options, value, onChange } = props;
  const size = compact ? "px-2 py-1 text-label" : "px-4 py-2 text-body-strong";
  const name = useId();
  return (
    <fieldset class="flex min-w-0 flex-col gap-1">
      <legend class={hideLabel ? "sr-only" : "mb-1 text-label text-text-primary"}>{label}</legend>
      <div class="flex gap-1 rounded-md bg-bg-subtle p-1">
        {options.map((option) => (
          <label
            key={option.value}
            class={`flex flex-1 cursor-pointer justify-center rounded-sm border ${size} has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-accent-graphic ${option.value === value ? "border-border-control bg-bg-surface text-text-primary" : "border-transparent text-text-secondary"}`}
          >
            <input
              type="radio"
              class="sr-only"
              name={name}
              value={option.value}
              checked={option.value === value}
              onChange={(): void => onChange(option.value)}
            />
            {option.label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

export { SegmentedToggle };
