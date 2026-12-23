import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Button } from "../atoms/button.tsx";
import { Icon } from "../atoms/icon.tsx";
import { LogoMark } from "../atoms/logo.tsx";

interface Props {
  kind: "empty" | "error";
  title: string;
  body: string;
  // An error offers "Try again" unless a label is given.
  action?: { label?: string; onSelect: () => void };
  // Without the card, inside a dialog that already is one.
  plain?: boolean;
}

// The empty and error states of lists and views.
function StatePanel({ kind, title, body, action, plain = false }: Props): VNode {
  const { t } = useI18n();
  const error = kind === "error";
  return (
    <div
      role={error ? "alert" : undefined}
      class={`flex flex-col items-center gap-3 px-6 py-12 text-center ${plain ? "" : "rounded-lg border border-border-default bg-bg-surface"}`}
    >
      {error ? <Icon name="alert" class="text-danger-solid" /> : <LogoMark class="size-14" />}
      <h2 class="text-title text-text-primary">{title}</h2>
      <p class="text-body text-text-secondary">{body}</p>
      {action === undefined ? null : (
        <Button variant={error ? "primary" : "secondary"} onClick={action.onSelect}>
          {action.label ?? t("common.retry")}
        </Button>
      )}
    </div>
  );
}

export { StatePanel };
