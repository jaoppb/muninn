// Where the message of the signed-in screens shows.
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
        <Toast
          key={toast.count}
          kind={typeof toast.message === "string" ? "success" : "error"}
          message={typeof toast.message === "string" ? t(toast.message) : toast.message.failure}
          onDismiss={dismiss}
        />
      )}
    </ToastRegion>
  );
}

export { Toasts };
