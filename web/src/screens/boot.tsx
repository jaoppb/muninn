// Before the app knows who is using it. No frame of their own: both reuse approved pieces.
import type { VNode } from "preact";
import { StatePanel } from "../components/organisms/state-panel.tsx";
import { useI18n } from "../i18n/context.ts";

function Loading(): VNode {
  const { t } = useI18n();
  return (
    <main class="flex min-h-dvh items-center justify-center p-4">
      <output class="text-body text-text-secondary">{t("common.loading")}</output>
    </main>
  );
}

function Unreachable({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <main class="flex min-h-dvh items-center justify-center p-4">
      <div class="w-full max-w-100">
        <StatePanel
          kind="error"
          title={t("error.unknown")}
          body={t("error.internal_error")}
          action={{ onSelect: onRetry }}
        />
      </div>
    </main>
  );
}

export { Loading, Unreachable };
