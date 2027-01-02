// The language and theme choices, in the user menu and on the settings screen.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { useTheme } from "../../theme/context.ts";
import { themes } from "../../theme/theme.ts";
import { SegmentedToggle } from "./segmented-toggle.tsx";

function PreferenceToggles({ compact = false }: { compact?: boolean }): VNode {
  const { locale, setLocale, t } = useI18n();
  const { theme, setTheme } = useTheme();
  return (
    <>
      <SegmentedToggle
        label={t("menu.language")}
        compact={compact}
        touch={!compact}
        value={locale}
        onChange={setLocale}
        options={[
          { value: "en", label: t("menu.english") },
          { value: "pt-BR", label: t("menu.portuguese") },
        ]}
      />
      <SegmentedToggle
        label={t("menu.theme")}
        compact={compact}
        touch={!compact}
        value={theme}
        onChange={setTheme}
        options={themes.map((value) => ({ value, label: t(`menu.${value}`) }))}
      />
    </>
  );
}

export { PreferenceToggles };
