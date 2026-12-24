import type { InputHTMLAttributes, VNode } from "preact";
import { bare, control } from "../shared/classes.ts";
import { FieldShell } from "./field-shell.tsx";

interface InputOptions {
  type?: "text" | "email" | "password";
  name?: string;
  placeholder?: string;
  autocomplete?: "email" | "current-password" | "new-password" | "off";
  disabled?: boolean;
  required?: boolean;
  maxLength?: number;
  inputMode?: "numeric";
  // Where the focus starts in a dialog.
  "data-initial-focus"?: "true";
}

interface Props {
  label: string;
  value: string;
  onChange: (value: string) => void;
  error?: string | undefined;
  help?: string | undefined;
  input?: InputOptions;
}

// Text, email, password and setup token input.
function Field({ label, value, onChange, error, help, input }: Props): VNode {
  return (
    <FieldShell label={label} error={error} help={help}>
      {(described): VNode => (
        <div class={control}>
          <input
            // Preact types inputs by their `type`, which is only known at run time here.
            {...({ type: "text", ...input, ...described } as InputHTMLAttributes)}
            class={bare}
            value={value}
            onInput={(event): void => onChange(event.currentTarget.value)}
          />
        </div>
      )}
    </FieldShell>
  );
}

export { Field };
