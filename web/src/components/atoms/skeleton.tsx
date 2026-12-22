import type { ComponentChildren, VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { card } from "../shared/classes.ts";

const bone = "rounded-sm bg-bg-subtle motion-safe:animate-pulse";

function SkeletonRow(): VNode {
  return (
    <div aria-hidden="true" class={`${card} flex items-center gap-4 bg-bg-surface`}>
      <div class="flex flex-1 flex-col gap-2">
        <div class={`${bone} h-3 w-35`} />
        <div class={`${bone} h-2.5 w-22.5`} />
      </div>
      <div class={`${bone} h-3 w-18`} />
    </div>
  );
}

function SkeletonCard(): VNode {
  return (
    <div aria-hidden="true" class={`${card} flex flex-col gap-3 bg-bg-surface`}>
      <div class={`${bone} h-4 w-45`} />
      <div class={`${bone} h-3 w-27.5`} />
      <div class={`${bone} h-9 w-55 max-w-full`} />
    </div>
  );
}

// Holds skeletons and says once that something is loading.
function LoadingRegion({ children }: { children: ComponentChildren }): VNode {
  const { t } = useI18n();
  return (
    <div role="status" class="flex flex-col gap-3">
      <span class="sr-only">{t("common.loading")}</span>
      {children}
    </div>
  );
}

export { LoadingRegion, SkeletonCard, SkeletonRow };
