import type { ComponentChildren, VNode } from "preact";
import { useId } from "preact/hooks";
import type { ControlProps } from "../types.ts";

interface Props {
  label: string;
  error?: string | undefined;
  help?: string | undefined;
  // Dims the whole field, label included.
  dimmed?: boolean;
  children: (control: ControlProps) => ComponentChildren;
}

// The anatomy every input shares: label, control, then help or error.
function FieldShell({ label, error, help, dimmed = false, children }: Props): VNode {
  const id = useId();
  const note = error ?? help;
  const noteId = note === undefined ? undefined : `${id}-note`;
  return (
    <div class={`relative flex w-full flex-col gap-1 ${dimmed ? "opacity-50" : ""}`}>
      <label for={id} class="text-label text-text-primary">
        {label}
      </label>
      {children({ id, "aria-invalid": error !== undefined, "aria-describedby": noteId })}
      {note === undefined ? null : (
        <p
          id={noteId}
          class={`text-label ${error === undefined ? "text-text-secondary" : "text-danger-solid"}`}
        >
          {note}
        </p>
      )}
    </div>
  );
}

export { FieldShell };
