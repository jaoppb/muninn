// The Figma `Logo mark` and `Logo lockup`. Decorative where the name is written beside it.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";

const raven =
  "M1 60L13 33C16 15 23 5 34 5C40 5 44.5 7.5 47 12C55 13 61 18 63.5 27L56.6 25.77C54.4 25.3 52.11 25.44 49.98 26.17C47.84 26.89 45.95 28.18 44.49 29.9C43.03 31.61 42.06 33.69 41.68 35.91C41.31 38.13 41.54 40.41 42.35 42.51C38.38 51.66 30.14 57 19 57C15.5 57 12 56 9.5 54.5L1 60ZM36.5 13.1C35.86 13.1 35.25 13.35 34.8 13.8C34.35 14.25 34.1 14.86 34.1 15.5C34.1 16.14 34.35 16.75 34.8 17.2C35.25 17.65 35.86 17.9 36.5 17.9C37.14 17.9 37.75 17.65 38.2 17.2C38.65 16.75 38.9 16.14 38.9 15.5C38.9 14.86 38.65 14.25 38.2 13.8C37.75 13.35 37.14 13.1 36.5 13.1Z";

function LogoMark({ class: extra = "size-7" }: { class?: string }): VNode {
  return (
    <svg aria-hidden="true" focusable="false" class={`shrink-0 ${extra}`} viewBox="0 0 64 64">
      <path class="fill-text-primary" fill-rule="evenodd" d={raven} />
      <circle class="fill-accent-graphic" cx="54" cy="38" r="9.5" />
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
