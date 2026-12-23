// Where the success message of the signed-in screens shows.
import type { VNode } from "preact";
import { Toast, ToastRegion } from "../components/molecules/toast.tsx";
import { useI18n } from "../i18n/context.ts";
import type { useToasts } from "./use-toasts.ts";

function Toasts(props: ReturnType<typeof useToasts> & { inDialog?: boolean }): VNode {
  const { t } = useI18n();
  const { toast, dismiss, inDialog = false } = props;
  return (
    <ToastRegion inDialog={inDialog}>
      {toast === undefined ? null : (
        <Toast key={toast.count} kind="success" message={t(toast.message)} onDismiss={dismiss} />
      )}
    </ToastRegion>
  );
}

export { Toasts };
