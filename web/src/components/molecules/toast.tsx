import type { ComponentChildren, VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { focusRing } from "../shared/classes.ts";

// How long a success stays, unless the pointer or the focus is on it.
const lifetimeMs = 5000;

interface Props {
  kind: "success" | "error";
  message: string;
  onDismiss: () => void;
}

// Success leaves by itself; an error stays until the person dismisses it.
function Toast({ kind, message, onDismiss }: Props): VNode {
  const { t } = useI18n();
  const [held, setHeld] = useState(false);
  const error = kind === "error";
  // The timer must not restart when the caller passes a new function.
  const dismiss = useRef(onDismiss);
  dismiss.current = onDismiss;
  useEffect(() => {
    if (error || held) {
      return;
    }
    const timer = setTimeout(() => dismiss.current(), lifetimeMs);
    return (): void => clearTimeout(timer);
  }, [error, held]);
  return (
    <div
      role={error ? "alert" : undefined}
      class="motion-enter pointer-events-auto flex items-center gap-3 rounded-md bg-bg-inverse px-4 py-3 text-body text-text-inverse"
      onPointerEnter={(): void => setHeld(true)}
      onPointerLeave={(): void => setHeld(false)}
      onFocusIn={(): void => setHeld(true)}
      onFocusOut={(): void => setHeld(false)}
    >
      <Icon name={error ? "alert" : "check"} />
      <p>{message}</p>
      <button
        type="button"
        class={`inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-sm ${error ? "" : "sr-only focus-visible:not-sr-only"} ${focusRing}`}
        aria-label={t("common.close")}
        onClick={onDismiss}
      >
        <Icon name="close" />
      </button>
    </div>
  );
}

// Where toasts appear. It stays on the page so that screen readers hear what enters it.
// Inside a modal the page's region cannot be seen or heard: there it is no landmark of its own.
function ToastRegion(props: { inDialog?: boolean; children?: ComponentChildren }): VNode {
  const { t } = useI18n();
  const Region = props.inDialog === true ? "div" : "section";
  // Over a sheet the bottom edge holds its actions.
  const edge = props.inDialog === true ? "top-4 md:top-auto" : "bottom-20";
  return (
    <Region
      {...(props.inDialog === true ? {} : { "aria-label": t("common.notifications") })}
      aria-live="polite"
      class={`pointer-events-none fixed inset-x-4 ${edge} z-20 flex flex-col items-center gap-2 md:right-8 md:bottom-8 md:items-end`}
    >
      {props.children}
    </Region>
  );
}

export { Toast, ToastRegion };
