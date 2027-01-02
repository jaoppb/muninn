// The Figma `Stepper field`: a whole number between a minus and a plus button.
import type { VNode } from "preact";
import { Icon } from "../atoms/icon.tsx";
import type { IconName } from "../atoms/icon-paths.ts";
import { countIn, type Range, stepped } from "../shared/count.ts";
import type { ControlProps } from "../types.ts";
import { FieldShell } from "./field-shell.tsx";

interface Props {
  label: string;
  // The last valid number, and what was typed since, valid or not.
  last: number;
  typed: string | undefined;
  range: Range;
  // Shown after the number.
  unit: string;
  // The accessible names of the buttons.
  names: { readonly less: string; readonly more: string };
  onChange: (last: number, typed: string | undefined) => void;
  // The focus left the whole control.
  onLeave: () => void;
  error?: string | undefined;
  disabled?: boolean;
}

interface StepProps {
  icon: IconName;
  name: string;
  // At a limit the button keeps the focus, so it is only marked as disabled.
  spent: boolean;
  disabled: boolean;
  onPress: () => void;
}

function StepButton({ icon, name, spent, disabled, onPress }: StepProps): VNode {
  return (
    <button
      type="button"
      aria-label={name}
      aria-disabled={spent}
      disabled={disabled}
      // The focus stays where it is, so that pressing is not leaving the field.
      onMouseDown={(event): void => event.preventDefault()}
      onClick={(): void => {
        if (!spent) {
          onPress();
        }
      }}
      class="inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-sm bg-bg-subtle focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent-graphic disabled:cursor-default disabled:opacity-45 aria-disabled:cursor-default aria-disabled:opacity-45"
    >
      <Icon name={icon} />
    </button>
  );
}

// ↑ and ↓ step by one; Home and End go to the limits.
function keyed(key: string, props: Props, text: string): number | undefined {
  const { last, range } = props;
  switch (key) {
    case "ArrowUp":
      return stepped({ text, last, by: 1 }, range);
    case "ArrowDown":
      return stepped({ text, last, by: -1 }, range);
    case "Home":
      return range.min;
    case "End":
      return range.max;
    default:
      return;
  }
}

// The number stays in the middle of the control, with its unit right after it.
function Typed(props: Props & { control: ControlProps }): VNode {
  const { control, last, typed, range, unit, onChange, disabled = false } = props;
  const text = typed ?? String(last);
  const count = countIn(text, range);
  return (
    <span class="relative flex flex-1 text-amount tabular-nums">
      <input
        {...control}
        role="spinbutton"
        aria-valuemin={range.min}
        aria-valuemax={range.max}
        aria-valuenow={count}
        inputMode="numeric"
        autocomplete="off"
        class="w-full min-w-0 bg-transparent pr-[1ch] text-center outline-none disabled:text-text-secondary"
        value={text}
        disabled={disabled}
        onInput={(event): void => {
          const { value } = event.currentTarget;
          onChange(countIn(value, range) ?? last, value);
        }}
        onKeyDown={(event): void => {
          const next = keyed(event.key, props, text);
          if (next !== undefined) {
            event.preventDefault();
            onChange(next, undefined);
          }
        }}
      />
      {/* An unseen copy of the number puts the unit where the number ends. */}
      <span
        aria-hidden="true"
        class={`pointer-events-none absolute inset-0 flex items-center justify-center whitespace-pre ${disabled ? "text-text-secondary" : ""}`}
      >
        <span class="invisible">{text}</span>
        {unit}
      </span>
    </span>
  );
}

function Control(props: Props & { control: ControlProps }): VNode {
  const { last, typed, range, names, onChange, onLeave, disabled = false } = props;
  const text = typed ?? String(last);
  const count = countIn(text, range);
  const step = (by: 1 | -1) => (): void => onChange(stepped({ text, last, by }, range), undefined);
  return (
    <div
      class="flex h-11.5 w-full items-stretch rounded-md border border-border-control bg-bg-surface text-text-primary focus-within:outline-2 focus-within:-outline-offset-1 focus-within:outline-accent-graphic has-[[aria-invalid=true]]:outline-2 has-[[aria-invalid=true]]:-outline-offset-1 has-[[aria-invalid=true]]:outline-danger-solid"
      onFocusOut={(event): void => {
        const to = event.relatedTarget;
        if (!(to instanceof Node && event.currentTarget.contains(to))) {
          onLeave();
        }
      }}
    >
      <StepButton
        icon="minus"
        name={names.less}
        spent={count === range.min}
        disabled={disabled}
        onPress={step(-1)}
      />
      <Typed {...props} />
      <StepButton
        icon="plus"
        name={names.more}
        spent={count === range.max}
        disabled={disabled}
        onPress={step(1)}
      />
    </div>
  );
}

function StepperField(props: Props): VNode {
  return (
    <FieldShell label={props.label} error={props.error}>
      {(control): VNode => <Control {...props} control={control} />}
    </FieldShell>
  );
}

export { StepperField };
