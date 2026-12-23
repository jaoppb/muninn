// The Figma `Logo mark` and `Logo lockup`. Decorative where the name is written beside it.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { markCoin, markRaven } from "./raven-art.ts";

function LogoMark({ class: extra = "size-7" }: { class?: string }): VNode {
  return (
    <svg aria-hidden="true" focusable="false" class={`shrink-0 ${extra}`} viewBox="0 0 64 64">
      <path class="fill-text-primary" fill-rule="evenodd" d={markRaven} />
      <circle class="fill-accent-graphic" {...markCoin} />
    </svg>
  );
}

function LogoLockup(): VNode {
  const { t } = useI18n();
  return (
    <p class="flex items-center gap-1 text-text-primary text-title">
      <LogoMark />
      {t("brand")}
    </p>
  );
}

export { LogoLockup, LogoMark };
