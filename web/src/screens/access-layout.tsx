import type { ComponentChildren, VNode } from "preact";
import { focusRing } from "../components/shared/classes.ts";
import { useI18n } from "../i18n/context.ts";
import type { Locale } from "../i18n/locale.ts";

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

// The centered card of sign-in and sign-up.
function AccessLayout({ title, children }: { title: string; children: ComponentChildren }): VNode {
  const { t } = useI18n();
  return (
    <main class="flex min-h-dvh flex-col items-center justify-center gap-4 p-4">
      <div class="flex w-full max-w-100 flex-col gap-4 rounded-lg border border-border-default bg-bg-surface p-6 md:p-8">
        <p class="text-center text-accent-text text-body-strong">{t("brand")}</p>
        <h1 class="text-center text-text-primary text-title">{title}</h1>
        {children}
      </div>
      <Languages />
    </main>
  );
}

function AccessLink({ href, label }: { href: string; label: string }): VNode {
  return (
    <a href={href} class={`rounded-sm text-center text-accent-text text-body ${focusRing}`}>
      {label}
    </a>
  );
}

export { AccessLayout, AccessLink };
