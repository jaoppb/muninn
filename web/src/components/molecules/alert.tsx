import type { VNode } from "preact";
import { Icon } from "../atoms/icon.tsx";

interface Props {
  kind: "error" | "info";
  message: string;
}

// An inline form or page message.
function Alert({ kind, message }: Props): VNode {
  const error = kind === "error";
  return (
    <div
      role={error ? "alert" : "status"}
      class={`flex items-center gap-3 motion-enter rounded-md p-3 text-body text-text-primary ${error ? "bg-danger-subtle" : "bg-bg-subtle"}`}
    >
      <Icon name={error ? "alert" : "check"} />
      <p class="min-w-0 flex-1">{message}</p>
    </div>
  );
}

export { Alert };
