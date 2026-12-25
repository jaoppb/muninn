// The Figma radios with a line under each choice.
import type { VNode } from "preact";
import { useId } from "preact/hooks";

interface Choice<Value extends string> {
  value: Value;
  label: string;
  note: string;
}

interface Props<Value extends string> {
  label: string;
  options: readonly Choice<Value>[];
  value: Value;
  onChange: (value: Value) => void;
  disabled?: boolean | undefined;
}

interface OptionProps<Value extends string> {
  option: Choice<Value>;
  name: string;
  checked: boolean;
  onChange: (value: Value) => void;
}

// The title names the radio; the line under it only describes it.
function Option<Value extends string>({ option, name, checked, onChange }: OptionProps<Value>) {
  const id = useId();
  return (
    <div class="flex items-start gap-2">
      <input
        id={id}
        type="radio"
        class="mt-0.5 size-4 shrink-0 cursor-pointer accent-accent-graphic"
        name={name}
        value={option.value}
        checked={checked}
        aria-describedby={`${id}-note`}
        onChange={(): void => onChange(option.value)}
      />
      <div class="flex min-w-0 flex-col">
        <label for={id} class="cursor-pointer text-body text-text-primary">
          {option.label}
        </label>
        <span id={`${id}-note`} class="text-label text-text-secondary">
          {option.note}
        </span>
      </div>
    </div>
  );
}

// Native radios: one tab stop, arrows move the choice.
function RadioGroup<Value extends string>(props: Props<Value>): VNode {
  const { label, options, value, onChange, disabled = false } = props;
  const name = useId();
  return (
    <fieldset
      class={`flex min-w-0 flex-col gap-3 ${disabled ? "opacity-50" : ""}`}
      disabled={disabled}
    >
      <legend class="mb-2 text-label text-text-primary">{label}</legend>
      {options.map((option) => (
        <Option
          key={option.value}
          option={option}
          name={name}
          checked={option.value === value}
          onChange={onChange}
        />
      ))}
    </fieldset>
  );
}

export { RadioGroup };
