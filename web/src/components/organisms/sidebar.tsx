import type { ComponentChildren, VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { Button } from "../atoms/button.tsx";
import { Icon } from "../atoms/icon.tsx";
import { LogoLockup } from "../atoms/logo.tsx";
import { focusRing } from "../shared/classes.ts";
import { type NavigationProps, sections } from "../shared/navigation.ts";

interface Props extends NavigationProps {
  // The user menu button.
  children: ComponentChildren;
}

// The navigation from 768px up.
function Sidebar({ current, hrefs, onAdd, children }: Props): VNode {
  const { t } = useI18n();
  return (
    <div class="hidden h-full w-58 flex-col gap-1 bg-bg-surface px-3 py-4 md:flex">
      <div class="px-2 pt-1 pb-4">
        <LogoLockup />
      </div>
      <Button block={true} onClick={onAdd}>
        {t("nav.add")}
      </Button>
      <nav aria-label={t("nav.label")} class="mt-4 flex flex-col gap-1">
        {sections.map(({ key, icon }) => (
          <a
            key={key}
            href={hrefs[key]}
            aria-current={key === current ? "page" : undefined}
            class={`flex items-center gap-3 rounded-md px-3 py-2 text-body-strong ${key === current ? "bg-accent-subtle text-accent-text" : "text-text-primary hover:bg-bg-subtle"} ${focusRing}`}
          >
            <Icon name={icon} />
            {t(`nav.${key}`)}
          </a>
        ))}
      </nav>
      <div class="mt-auto">{children}</div>
    </div>
  );
}

export { Sidebar };
