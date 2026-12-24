import type { VNode } from "preact";
import { focusRing } from "../shared/classes.ts";
import { Icon } from "./icon.tsx";

interface Props {
  label: string;
  // Drawn between the box and the label.
  icon?: VNode | undefined;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
}

function Checkbox({ label, icon, checked, onChange, disabled = false }: Props): VNode {
  return (
    <label class="flex h-10 cursor-pointer items-center gap-2 text-body text-text-primary has-[:disabled]:opacity-45">
      <span class="relative inline-flex size-5">
        <input
          type="checkbox"
          class={`peer size-5 appearance-none rounded-sm border border-border-control bg-bg-surface checked:border-accent-graphic checked:bg-accent-solid ${focusRing}`}
          checked={checked}
          disabled={disabled}
          onChange={(event): void => onChange(event.currentTarget.checked)}
        />
        <Icon
          name="check"
          class="pointer-events-none absolute inset-0 hidden text-accent-on peer-checked:block"
        />
      </span>
      {icon}
      {label}
    </label>
  );
}

export { Checkbox };
