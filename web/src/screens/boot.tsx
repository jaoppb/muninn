// Before the app knows who is using it, or when it cannot find out.
import type { VNode } from "preact";
import { LogoMark } from "../components/atoms/logo.tsx";
import { coin, raven } from "../components/atoms/raven-art.ts";
import { RavenLoader } from "../components/atoms/raven-loader.tsx";
import { StatePanel } from "../components/organisms/state-panel.tsx";
import { useI18n } from "../i18n/context.ts";

// The faint raven in the corner of the screen.
function Backdrop(): VNode {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      class="-right-39.25 -bottom-36.5 md:-right-63 md:-bottom-58.5 pointer-events-none absolute size-140 fill-text-primary opacity-5 md:size-225"
      viewBox="0 0 922 922"
    >
      <g transform="translate(145 0)">
        <path fill-rule="evenodd" d={raven} />
        <circle {...coin} />
      </g>
    </svg>
  );
}

// The Figma `App loading` frames: the raven fetching its coin over the backdrop.
function Loading(): VNode {
  const { t } = useI18n();
  return (
    <main class="relative flex min-h-dvh flex-col items-center justify-center gap-8 overflow-hidden p-4">
      <Backdrop />
      <RavenLoader />
      <output class="relative text-text-secondary text-title">{t("common.loading")}</output>
    </main>
  );
}

interface FailureProps {
  title: string;
  body: string;
  onRetry: () => void;
}

function Failure({ title, body, onRetry }: FailureProps): VNode {
  return (
    <main class="relative flex min-h-dvh flex-col items-center justify-center gap-8 overflow-hidden p-4">
      <Backdrop />
      <LogoMark class="relative size-24 md:size-32" />
      <div class="relative w-full max-w-100">
        <StatePanel kind="error" title={title} body={body} action={{ onSelect: onRetry }} />
      </div>
    </main>
  );
}

function Unreachable({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return <Failure title={t("error.unknown")} body={t("error.internal_error")} onRetry={onRetry} />;
}

// A screen that could not be fetched.
function LoadFailed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return <Failure title={t("load.page_title")} body={t("load.body")} onRetry={onRetry} />;
}

export { LoadFailed, Loading, Unreachable };
