import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { bare, control } from "../shared/classes.ts";
import type { Option } from "../types.ts";
import { FieldShell } from "./field-shell.tsx";

interface Props {
  label: string;
  options: readonly Option[];
  // The empty string shows the placeholder.
  value: string;
  onChange: (value: string) => void;
  error?: string | undefined;
  disabled?: boolean;
}

// The native select: its keyboard and screen reader behaviour come with it.
function Select({ label, options, value, onChange, error, disabled = false }: Props): VNode {
  const { t } = useI18n();
  return (
    <FieldShell label={label} error={error}>
      {(described): VNode => (
        <div class={`${control} relative`}>
          <select
            {...described}
            class={`${bare} appearance-none self-stretch pr-7`}
            value={value}
            disabled={disabled}
            onChange={(event): void => onChange(event.currentTarget.value)}
          >
            <option value="" disabled={true}>
              {t("common.choose")}
            </option>
            {options.map((option) => (
              <option key={option.value} value={option.value} class="bg-bg-surface">
                {option.label}
              </option>
            ))}
          </select>
          <Icon name="chevron-down" class="pointer-events-none absolute right-3" />
        </div>
      )}
    </FieldShell>
  );
}

export { Select };
