import type { ComponentChildren, VNode } from "preact";
import { focusRing } from "../components/shared/classes.ts";
import { useI18n } from "../i18n/context.ts";
import type { Locale } from "../i18n/locale.ts";
import { AccessPanel } from "./access-art.tsx";

interface Props {
  title: string;
  intro?: string | undefined;
  children: ComponentChildren;
}

function Language({ locale, label }: { locale: Locale; label: string }): VNode {
  const i18n = useI18n();
  return (
    <button
      type="button"
      lang={locale}
      aria-pressed={i18n.locale === locale}
      class={`cursor-pointer rounded-sm py-1 ${focusRing}`}
      onClick={(): void => i18n.setLocale(locale)}
    >
      {label}
    </button>
  );
}

// The language switch of the signed-out screens.
function Languages(): VNode {
  const { t } = useI18n();
  return (
    <fieldset class="flex items-center gap-1 text-label text-text-secondary">
      <legend class="sr-only">{t("menu.language")}</legend>
      <Language locale="en" label={t("menu.english")} />
      <span aria-hidden="true">{t("access.separator")}</span>
      <Language locale="pt-BR" label={t("menu.portuguese")} />
    </fieldset>
  );
}

// The brand panel beside the form from 768px up, and above it below.
function AccessLayout({ title, intro, children }: Props): VNode {
  const { t } = useI18n();
  return (
    <main class="flex min-h-dvh flex-col overflow-x-clip md:flex-row">
      <AccessPanel brand={t("brand")} />
      <div class="flex flex-1 flex-col items-center px-6 pt-16 pb-6 md:pt-20 md:pb-10 md:pl-[12vw] xl:pl-6">
        <div class="flex w-full max-w-90 flex-1 flex-col gap-6 md:justify-center">
          <div class="flex flex-col gap-2">
            <h1 class="text-text-primary text-display">{title}</h1>
            {intro === undefined ? null : <p class="text-body text-text-secondary">{intro}</p>}
          </div>
          {children}
        </div>
        <div class="w-full max-w-90 pt-6">
          <Languages />
        </div>
      </div>
    </main>
  );
}

function AccessLink({ href, label }: { href: string; label: string }): VNode {
  return (
    <a href={href} class={`self-start rounded-sm text-accent-text text-body ${focusRing}`}>
      {label}
    </a>
  );
}

export { AccessLayout, AccessLink };
