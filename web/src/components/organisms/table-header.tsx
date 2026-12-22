import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";

// The column names of the wide entry list. Each row reads on its own, so it is visual only.
function TableHeader(): VNode {
  const { t } = useI18n();
  return (
    <div
      aria-hidden="true"
      class="hidden gap-3 bg-bg-subtle px-4 py-2 text-label text-text-secondary md:flex"
    >
      <span class="w-14">{t("entry.date")}</span>
      <span class="min-w-0 flex-1">{t("entry.what")}</span>
      <span class="w-45">{t("entry.account")}</span>
      <span class="w-35 text-right">{t("entry.amount")}</span>
      <span class="w-8" />
    </div>
  );
}

export { TableHeader };
