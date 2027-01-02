// What a person chooses about the app on this device.
import type { VNode } from "preact";
import { PreferenceToggles } from "../../components/molecules/preference-toggles.tsx";
import { Select } from "../../components/organisms/select.tsx";
import { pageFrame, pageTitle } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { isPrefetch, type Prefetch, prefetchChoices } from "../../preferences/prefetch.ts";
import { usePrefetchChoice } from "../../preferences/prefetch-context.ts";

const labels = {
  always: "settings.prefetch_always",
  fast: "settings.prefetch_fast",
  "unless-slow": "settings.prefetch_unless_slow",
  never: "settings.prefetch_never",
} as const satisfies Record<Prefetch, string>;

function PrefetchSelect(): VNode {
  const { t } = useI18n();
  const { prefetch, setPrefetch } = usePrefetchChoice();
  const choose = (value: string): void => {
    if (isPrefetch(value)) {
      setPrefetch(value);
    }
  };
  return (
    <Select
      label={t("settings.prefetch")}
      help={t("settings.prefetch_hint")}
      value={prefetch}
      onChange={choose}
      options={prefetchChoices.map((value) => ({ value, label: t(labels[value]) }))}
    />
  );
}

function SettingsPage(): VNode {
  const { t } = useI18n();
  return (
    <div class={pageFrame}>
      <h1 class={pageTitle} tabIndex={-1}>
        {t("nav.settings")}
      </h1>
      <div class="flex w-full max-w-105 flex-col gap-4">
        <PrefetchSelect />
        <PreferenceToggles />
        <p class="text-label text-text-secondary">{t("settings.device")}</p>
      </div>
    </div>
  );
}

export { SettingsPage };
