import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Button } from "../atoms/button.tsx";
import { Icon } from "../atoms/icon.tsx";
import { focusRing } from "../shared/classes.ts";
import { type NavigationProps, sections } from "../shared/navigation.ts";

const inBar = sections.filter(({ wideOnly }) => wideOnly !== true);

// The navigation below 768px, with Add in reach of the thumb.
function BottomBar({ current, hrefs, onAdd }: NavigationProps): VNode {
  const { t } = useI18n();
  return (
    <div class="flex items-center justify-between gap-2 bg-bg-surface p-2 md:hidden">
      <nav aria-label={t("nav.label")} class="flex flex-1 justify-between">
        {inBar.map(({ key, icon }) => (
          <a
            key={key}
            href={hrefs[key]}
            aria-current={key === current ? "page" : undefined}
            class={`flex min-h-11 flex-col items-center gap-1 rounded-md px-2 py-1 text-label ${key === current ? "text-accent-text" : "text-text-secondary"} ${focusRing}`}
          >
            <Icon name={icon} />
            {t(`nav.${key}`)}
          </a>
        ))}
      </nav>
      <Button onClick={onAdd}>{t("nav.add")}</Button>
    </div>
  );
}

export { BottomBar };
