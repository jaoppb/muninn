import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Button } from "../atoms/button.tsx";
import { Icon } from "../atoms/icon.tsx";

interface Props {
  kind: "empty" | "error";
  title: string;
  body: string;
  // An error offers "Try again" unless a label is given.
  action?: { label?: string; onSelect: () => void };
}

// The empty and error states of lists and views.
function StatePanel({ kind, title, body, action }: Props): VNode {
  const { t } = useI18n();
  const error = kind === "error";
  return (
    <div
      role={error ? "alert" : undefined}
      class="flex flex-col items-center gap-3 rounded-lg border border-border-default bg-bg-surface px-6 py-12 text-center"
    >
      <Icon
        name={error ? "alert" : "list"}
        class={error ? "text-danger-solid" : "text-text-primary"}
      />
      <h2 class="text-title text-text-primary">{title}</h2>
      <p class="text-body text-text-secondary">{body}</p>
      {action === undefined ? null : (
        <Button variant="secondary" onClick={action.onSelect}>
          {action.label ?? t("common.retry")}
        </Button>
      )}
    </div>
  );
}

export { StatePanel };
